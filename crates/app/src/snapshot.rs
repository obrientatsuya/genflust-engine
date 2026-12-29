//! Snapshot de projeto para rollback (§3.9/ENG-04-05): mundo, RNG, tick,
//! cena, sessão, filas em voo, input e identidade de código/assets. Arquivo
//! versionado com checksum e escrita atômica (sem arquivo parcial válido).

use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;
use core::{BusSnapshot, GameBus, Rng};
use input::InputSnapshot;
use serde::{Deserialize, Serialize};

use crate::Project;

#[path = "snapshot_validate.rs"]
mod validate;

pub const SNAPSHOT_VERSION: u32 = 2;
pub const SNAPSHOT_MIN_VERSION: u32 = 1;
pub const SNAPSHOT_FORMAT: &str = "genflust-snapshot";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectSnapshot {
    #[serde(default = "default_version")]
    pub version: u32,
    pub seed: u64,
    pub frame: u64,
    #[serde(default)]
    pub frame_hash: u64,
    #[serde(default)]
    pub scene: String,
    #[serde(default)]
    pub world: ecs::Snapshot,
    #[serde(default)]
    pub bus: BusSnapshot,
    pub rng: [u64; 4],
    /// Teclas pressionadas + contador no instante do snapshot (input completo).
    #[serde(default)]
    pub input_keys: Vec<String>,
    #[serde(default)]
    pub input_frame: u64,
    /// Snapshot completo por jogador (schema 2); ausente em snapshots v1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_snapshot: Option<InputSnapshot>,
    /// Identidade do projeto: divergência impede restauração silenciosa.
    #[serde(default)]
    pub code_hash: String,
    #[serde(default)]
    pub assets_hash: String,
    /// Estado de juice opcional (shake/partículas/tweens); vazio sem a feature.
    #[serde(default, skip_serializing_if = "juice::JuiceSnapshot::is_empty")]
    pub juice: juice::JuiceSnapshot,
    /// Estado `self` dos controladores Luau, codificado canonicamente e
    /// indexado por key de cena (`#ordem` para entidades sem nome).
    /// Backend matemático que produziu o snapshot (`q16_16`/`q32_32`).
    #[serde(default)]
    pub math_backend: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub controller_states: BTreeMap<String, String>,
}

const fn default_version() -> u32 {
    SNAPSHOT_VERSION
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SnapshotFile {
    format: String,
    schema: u32,
    checksum: String,
    snapshot: ProjectSnapshot,
}

impl Project {
    /// Salva o estado completo em memória (não altera a simulação).
    pub fn snapshot(&self) -> Result<ProjectSnapshot, EngineError> {
        let controller_states = self.host.snapshot_controllers()?;
        let world = self.world.lock().expect("poisoned");
        let bus = self.bus.lock().expect("poisoned").snapshot(&world)?;
        let rng = self.rng.lock().expect("poisoned").state();
        let (input_keys, input_frame) = self.input.lock().expect("poisoned").snapshot_state();
        let input_snapshot = Some(self.input.lock().expect("poisoned").full_snapshot());
        Ok(ProjectSnapshot {
            version: SNAPSHOT_VERSION,
            seed: self.seed,
            frame: self.clock.frame,
            frame_hash: self.frame_hash,
            scene: self.scene.clone(),
            world: world.snapshot(),
            bus,
            rng,
            input_keys,
            input_frame,
            input_snapshot,
            code_hash: self.code_hash.clone(),
            assets_hash: self.assets_hash.clone(),
            juice: self
                .juice
                .as_ref()
                .map(|j| j.lock().expect("poisoned").snapshot())
                .unwrap_or_default(),
            controller_states,
            math_backend: core::math::BACKEND_ID.to_string(),
        })
    }

    /// Restaura um snapshot; valida tudo antes de trocar o estado em execução.
    pub fn restore(&mut self, snapshot: &ProjectSnapshot) -> Result<(), EngineError> {
        if !(SNAPSHOT_MIN_VERSION..=SNAPSHOT_VERSION).contains(&snapshot.version) {
            return Err(EngineError::new(
                "E042",
                format!("snapshot schema {} não suportado", snapshot.version),
                format!("use um snapshot schema {SNAPSHOT_VERSION} (v1 ainda aceito)"),
            ));
        }
        if !snapshot.code_hash.is_empty() && snapshot.code_hash != self.code_hash {
            return Err(EngineError::new(
                "E046",
                format!(
                    "snapshot de código diferente ({} ≠ {})",
                    snapshot.code_hash, self.code_hash
                ),
                "reverta o código ou regenere o snapshot com a versão atual",
            ));
        }
        if !snapshot.math_backend.is_empty() && snapshot.math_backend != core::math::BACKEND_ID {
            return Err(EngineError::new(
                "E047",
                format!(
                    "snapshot de backend matemático {} (engine atual {})",
                    snapshot.math_backend,
                    core::math::BACKEND_ID
                ),
                "use o mesmo build/feature math ou regenere o snapshot no backend atual",
            ));
        }
        if !snapshot.assets_hash.is_empty() && snapshot.assets_hash != self.assets_hash {
            return Err(EngineError::new(
                "E046",
                format!("snapshot de assets diferente ({})", snapshot.assets_hash),
                "regenere o snapshot após mudar assets ou reverta os assets",
            ));
        }
        let world = ecs::Snapshot::restore(&snapshot.world).map_err(|e| {
            EngineError::new(
                "E043",
                format!("snapshot inconsistente: {e}"),
                "confira keys e relações",
            )
        })?;
        if snapshot.version >= 2 {
            validate::controller_states(&world, &snapshot.controller_states)?;
        }
        let bus = GameBus::restore(&world, &snapshot.bus)?;
        *self.world.lock().expect("poisoned") = world;
        *self.bus.lock().expect("poisoned") = bus;
        *self.rng.lock().expect("poisoned") = Rng::from_state(snapshot.rng);
        {
            let mut input = self.input.lock().expect("poisoned");
            if let Some(full) = &snapshot.input_snapshot {
                input.restore_full(full);
            } else {
                input.restore_state(&snapshot.input_keys, snapshot.input_frame);
            }
        }
        self.clock.frame = snapshot.frame;
        self.frame_hash = snapshot.frame_hash;
        self.seed = snapshot.seed;
        self.scene = snapshot.scene.clone();
        if let Some(juice) = self.juice.as_ref() {
            juice.lock().expect("poisoned").restore(&snapshot.juice);
        }
        self.loaded = true;
        self.last_entities.clear();
        self.trace.clear();
        let configs = self.world.lock().expect("poisoned").controllers();
        if snapshot.version >= 2 {
            // Restore não executa `new`/`load`/`unload`: só reinstala dados.
            self.host
                .restore_controllers(&configs, &snapshot.controller_states)?;
        } else {
            // Migração v1: não havia estado de controlador; recria como antes.
            self.host.clear_controllers();
            self.sync_controllers()?;
        }
        Ok(())
    }

    /// Serializa o snapshot em envelope versionado com checksum determinístico.
    pub fn save_snapshot(&self, out: &Path) -> Result<(), EngineError> {
        let snapshot = self.snapshot()?;
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    "E042",
                    format!("não consegui criar {}: {e}", parent.display()),
                    "verifique permissões de escrita",
                )
            })?;
        }
        let payload = snapshot.to_toml();
        let checksum = format!("{:016x}", crate::fingerprint::fnv1a(payload.as_bytes()));
        let file = SnapshotFile {
            format: SNAPSHOT_FORMAT.into(),
            schema: SNAPSHOT_VERSION,
            checksum,
            snapshot,
        };
        let text = toml::to_string(&file).map_err(|e| {
            EngineError::new(
                "E042",
                format!("não consegui serializar snapshot: {e}"),
                "erro interno de serialização",
            )
        })?;
        write_atomic(out, &text)
    }

    /// Carrega e restaura um snapshot de arquivo (valida checksum/versão).
    pub fn restore_file(&mut self, path: &Path) -> Result<(), EngineError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            EngineError::new(
                "E042",
                format!("não consegui ler {}: {e}", path.display()),
                "confira o caminho do snapshot",
            )
        })?;
        let snapshot = parse_file(&text).map_err(|e| e.at(path.display().to_string(), 0))?;
        self.restore(&snapshot)
    }
}

fn parse_file(text: &str) -> Result<ProjectSnapshot, EngineError> {
    // Tenta envelope com checksum; arquivos schema 1 antigos (TOML direto)
    // continuam aceitos para compatibilidade (R16).
    if let Ok(file) = toml::from_str::<SnapshotFile>(text) {
        if file.format != SNAPSHOT_FORMAT {
            return Err(EngineError::new(
                "E042",
                format!("formato de snapshot desconhecido: {}", file.format),
                "use um arquivo gerado por engine snapshot save",
            ));
        }
        if !(SNAPSHOT_MIN_VERSION..=SNAPSHOT_VERSION).contains(&file.schema) {
            return Err(EngineError::new(
                "E042",
                format!("snapshot schema {} não suportado", file.schema),
                format!("use um snapshot schema {SNAPSHOT_VERSION} (v1 ainda aceito)"),
            ));
        }
        let payload = file.snapshot.to_toml();
        let actual = format!("{:016x}", crate::fingerprint::fnv1a(payload.as_bytes()));
        if actual != file.checksum {
            return Err(EngineError::new(
                "E045",
                "checksum do snapshot não confere (arquivo corrompido ou editado)",
                "regenere o arquivo com engine snapshot save",
            ));
        }
        return Ok(file.snapshot);
    }
    toml::from_str::<ProjectSnapshot>(text).map_err(|e| {
        EngineError::new(
            "E042",
            format!("snapshot inválido: {e}"),
            "use um arquivo gerado por engine snapshot save",
        )
    })
}

fn write_atomic(out: &Path, text: &str) -> Result<(), EngineError> {
    let tmp = out.with_extension(format!("tmp-{}", std::process::id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&tmp)?;
        std::io::Write::write_all(&mut file, text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, out)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result.map_err(|e| {
        EngineError::new(
            "E042",
            format!("não consegui gravar {}: {e}", out.display()),
            "verifique o caminho e permissões",
        )
    })
}

impl ProjectSnapshot {
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_else(|_| String::new())
    }
}
