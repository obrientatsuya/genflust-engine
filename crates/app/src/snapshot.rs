//! Snapshot de projeto para rollback (§3.9/ENG-04-05): mundo, RNG, tick,
//! cena, sessão e filas em voo. Entidades são referenciadas por key.

use std::path::Path;

use api::EngineError;
use core::{BusSnapshot, GameBus, Rng};
use serde::{Deserialize, Serialize};

use crate::Project;

pub const SNAPSHOT_VERSION: u32 = 1;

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
}

const fn default_version() -> u32 {
    SNAPSHOT_VERSION
}

impl Project {
    /// Salva o estado completo em memória (não altera a simulação).
    pub fn snapshot(&self) -> Result<ProjectSnapshot, EngineError> {
        let world = self.world.lock().expect("poisoned");
        let bus = self.bus.lock().expect("poisoned").snapshot(&world)?;
        let rng = self.rng.lock().expect("poisoned").state();
        Ok(ProjectSnapshot {
            version: SNAPSHOT_VERSION,
            seed: self.seed,
            frame: self.clock.frame,
            frame_hash: self.frame_hash,
            scene: self.scene.clone(),
            world: world.snapshot(),
            bus,
            rng,
        })
    }

    /// Restaura um snapshot; valida tudo antes de trocar o estado em execução.
    pub fn restore(&mut self, snapshot: &ProjectSnapshot) -> Result<(), EngineError> {
        if snapshot.version != SNAPSHOT_VERSION {
            return Err(EngineError::new(
                "E042",
                format!("snapshot schema {} não suportado", snapshot.version),
                format!("use um snapshot schema {SNAPSHOT_VERSION}"),
            ));
        }
        let world = ecs::Snapshot::restore(&snapshot.world).map_err(|e| {
            EngineError::new(
                "E043",
                format!("snapshot inconsistente: {e}"),
                "confira keys e relações",
            )
        })?;
        let bus = GameBus::restore(&world, &snapshot.bus)?;
        *self.world.lock().expect("poisoned") = world;
        *self.bus.lock().expect("poisoned") = bus;
        *self.rng.lock().expect("poisoned") = Rng::from_state(snapshot.rng);
        self.clock.frame = snapshot.frame;
        self.frame_hash = snapshot.frame_hash;
        self.seed = snapshot.seed;
        self.scene = snapshot.scene.clone();
        self.loaded = true;
        self.last_entities.clear();
        self.trace.clear();
        self.host.clear_controllers();
        self.sync_controllers()
    }

    /// Serializa o snapshot em TOML determinístico (ordem canônica).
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
        std::fs::write(out, snapshot.to_toml()).map_err(|e| {
            EngineError::new(
                "E042",
                format!("não consegui gravar {}: {e}", out.display()),
                "verifique o caminho e permissões",
            )
        })
    }

    /// Carrega e restaura um snapshot de arquivo.
    pub fn restore_file(&mut self, path: &Path) -> Result<(), EngineError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            EngineError::new(
                "E042",
                format!("não consegui ler {}: {e}", path.display()),
                "confira o caminho do snapshot",
            )
        })?;
        let snapshot: ProjectSnapshot = toml::from_str(&text).map_err(|e| {
            EngineError::new(
                "E042",
                format!("snapshot inválido: {e}"),
                "use um arquivo gerado por engine snapshot save",
            )
        })?;
        self.restore(&snapshot)
    }
}

impl ProjectSnapshot {
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_else(|_| String::new())
    }
}
