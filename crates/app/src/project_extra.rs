//! Métodos de fase 4 do `Project` (hot reload, eval, identidade, plugins):
//! separados para manter `project.rs` <=300 linhas (R1).

use std::path::{Path, PathBuf};
use std::rc::Rc;

use api::{EngineError, Value};
use script::ScriptHost;

use super::Project;

/// Caminho de arquivo do projeto: relativo, sem escapar da raiz (ENG-01-05-S02).
/// Absolutos e `..` são rejeitados com diagnóstico.
pub fn project_path(root: &Path, rel: &str) -> Result<PathBuf, EngineError> {
    core::path::contained_join(root, rel).map_err(|e| e.at("engine.toml", 0))
}

impl Project {
    /// Hot reload seguro: recompila `main.luau` em VM nova preservando mundo,
    /// RNG, props, tick e filas; falha mantém a VM anterior intacta (§4.4).
    pub fn hot_reload(&mut self) -> Result<(), EngineError> {
        let new_host = self.host.reload()?;
        let assets_dir = self.root_path().join("assets");
        if assets_dir.is_dir() {
            let registry = self.registry.clone();
            let mut registry = registry.lock().expect("poisoned");
            registry.reload_metadata(&assets_dir)?;
        }
        self.host = Rc::new(new_host);
        self.tick = crate::project_mount::wire_tick(
            &self.host,
            &self.commands,
            &self.input,
            &self.world,
            &self.bus,
        );
        self.sync_controllers()?;
        let (code_hash, assets_hash) = crate::fingerprint::project_hashes(self.root_path());
        self.code_hash = code_hash;
        self.assets_hash = assets_hash;
        self.events.publish(
            "reload",
            "engine",
            Value::map(vec![("ok".into(), Value::Bool(true))]),
        );
        Ok(())
    }

    /// `engine eval`: executa Luau controlado entre ticks; em erro restaura o
    /// snapshot anterior (nunca deixa mutação parcial).
    pub fn eval(&mut self, code: &str) -> Result<Value, EngineError> {
        if !self.loaded {
            self.run_frames(0)?;
        }
        let backup = self.snapshot()?;
        // `pending_scene` não entra no snapshot: guardar/limpar à mão para um
        // `scene.load` do código que falha não trocar a cena no próximo tick.
        let pending_before = self.host.take_pending_scene();
        let restore_scene = |host: &ScriptHost, name: Option<String>| {
            host.take_pending_scene();
            if let Some(name) = name {
                host.set_pending_scene(name);
            }
        };
        match self.host.eval(code) {
            Ok(value) => {
                // Mantém o pedido feito pelo eval; sem pedido novo, devolve o anterior.
                let pending_after = self.host.take_pending_scene();
                if let Some(name) = pending_after.or(pending_before) {
                    self.host.set_pending_scene(name);
                }
                self.world.lock().expect("poisoned").barrier();
                self.sync_controllers()?;
                Ok(value)
            }
            Err(err) => {
                restore_scene(&self.host, pending_before);
                match self.restore(&backup) {
                    Ok(()) => Err(err),
                    Err(rollback) => Err(EngineError::new(
                        err.code,
                        format!("{} (rollback também falhou: {})", err.msg, rollback.msg),
                        err.fix,
                    )),
                }
            }
        }
    }

    /// Identidade atual do código (hex) para diagnóstico/snapshot.
    pub fn code_hash(&self) -> &str {
        &self.code_hash
    }

    /// Raiz do projeto carregado (diagnóstico read-only).
    pub fn root_path(&self) -> &Path {
        &self.root
    }

    /// Diagnostics for packaged runtime: entry load stats (lazy evidence).
    pub fn pak_stats(&self) -> Option<pak::LoadStats> {
        self.pak.as_ref().map(|p| p.stats())
    }

    pub fn pak_loaded_names(&self) -> Vec<String> {
        self.pak
            .as_ref()
            .map(|p| p.loaded_names())
            .unwrap_or_default()
    }

    pub fn pak_backing(&self) -> Option<&'static str> {
        self.pak.as_ref().map(|p| p.backing().label())
    }

    /// Hash canônico do estado completo (snapshot TOML determinístico):
    /// independente de SO/ordem de hash map; base para invariantes/rewind.
    pub fn state_hash(&self) -> Result<u64, EngineError> {
        let snapshot = self.snapshot()?;
        Ok(crate::fingerprint::fnv1a(snapshot.to_toml().as_bytes()))
    }

    /// Sons reproduzidos pelo Mixer (vazio sem `features = ["audio"]`).
    pub fn played_sounds(&self) -> Vec<(String, f32)> {
        self.audio
            .as_ref()
            .map(|audio| {
                audio
                    .lock()
                    .expect("poisoned")
                    .played()
                    .iter()
                    .map(|played| (played.name.clone(), played.volume))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Plugins Luau carregados com sucesso nesta sessão.
    pub fn loaded_plugins(&self) -> &[String] {
        &self.plugins.loaded
    }

    /// Plugins nativos ativos (ordem de ativação topológica).
    pub fn active_native_plugins(&self) -> Vec<String> {
        self.plugins.native.active_names()
    }

    /// L0 apenas dos plugins nativos ativos.
    pub fn active_native_l0(&self) -> Vec<(String, String)> {
        self.plugins.native.active_l0()
    }

    /// Plugins opcionais desativados por falha (nome, diagnóstico).
    pub fn disabled_plugins(&self) -> &[(String, String)] {
        &self.plugins.disabled
    }

    /// Internal project resolution (framebuffer width, height).
    pub fn resolution(&self) -> (u32, u32) {
        (
            self.framebuffer.width as u32,
            self.framebuffer.height as u32,
        )
    }

    /// Named live entities for Live View selection overlays (read-only).
    pub fn live_boxes(&self) -> Vec<(String, f32, f32, f32, f32)> {
        let world = self.world.lock().expect("poisoned");
        let mut out = Vec::new();
        for id in world.active() {
            let Ok(Some(name)) = world.name(id) else {
                continue;
            };
            let Ok((x, y)) = world.pos(id) else {
                continue;
            };
            let (w, h) = world
                .collider(id)
                .map(|c| (c.w.to_f64() as f32, c.h.to_f64() as f32))
                .unwrap_or((14.0, 14.0));
            out.push((name.to_string(), x.to_f64() as f32, y.to_f64() as f32, w, h));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_path_blocks_windows_root_and_drive_escapes() {
        let root = std::env::temp_dir();
        // No Windows `\x` e `C:x` nao sao `is_absolute()`; a regra canonica
        // (core::path) recusa componentes RootDir/Prefix.
        #[cfg(windows)]
        {
            assert_eq!(
                project_path(&root, "\\Windows\\win.ini").unwrap_err().code,
                "E023"
            );
            assert_eq!(project_path(&root, "C:foo").unwrap_err().code, "E023");
        }
        assert_eq!(
            project_path(&root, "../escape.toml").unwrap_err().code,
            "E023"
        );
        assert!(project_path(&root, "scenes/a.toml").is_ok());
    }
}
