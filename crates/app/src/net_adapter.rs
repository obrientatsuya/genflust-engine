//! Adapter do `Project` ao rollback da rede (ENG-12-07/11, feature `net`).
//! Substitui o `SimWorld` incompleto do Pixm: o snapshot é o `ProjectSnapshot`
//! v2 completo (mundo, controladores Luau, filas, input, RNG, cena, juice).

use std::path::{Path, PathBuf};

use input::FrameKeys;
use net::{PlayerFrame, RollbackState};

use crate::Project;
use crate::snapshot::ProjectSnapshot;
use api::EngineError;

const MAGIC: &[u8; 4] = b"GNP1";

/// `Project` encapsulado com identidade de raiz para reconstruir em `restore`.
pub struct ProjectSim {
    project: Project,
    root: PathBuf,
}

impl ProjectSim {
    pub fn new(project: Project) -> Self {
        let root = project.root_path().to_path_buf();
        Self { project, root }
    }

    /// Garante `load()` e controladores instanciados antes do primeiro snapshot
    /// de rollback (sem isso um snapshot tick 0 não teria estado de controlador).
    pub fn try_new(mut project: Project) -> Result<Self, EngineError> {
        project.run_frames(0)?;
        Ok(Self::new(project))
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn project_mut(&mut self) -> &mut Project {
        &mut self.project
    }

    pub fn into_project(self) -> Project {
        self.project
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Captura o frame local do próximo tick a partir da fila de input.
    pub fn take_local_frame(&mut self, player: u8) -> PlayerFrame {
        let keys = self
            .project
            .input
            .lock()
            .expect("poisoned")
            .take_next_frame(player);
        PlayerFrame {
            held: keys.held,
            pressed: keys.pressed,
            released: keys.released,
        }
    }

    pub fn queue_input_for(&mut self, player: u8, key: &str, down: bool) {
        self.project.queue_input_for(player, key, down);
    }

    pub fn state_hash(&self) -> Result<u64, EngineError> {
        self.project.state_hash()
    }

    fn encode_snapshot(&self) -> Result<Vec<u8>, String> {
        let snapshot = self.project.snapshot().map_err(|e| e.msg)?;
        let payload = snapshot.to_toml();
        let root = self.root.to_string_lossy();
        let bytes = root.as_bytes();
        if bytes.len() > u32::MAX as usize {
            return Err("root path muito longo".into());
        }
        let mut out = Vec::with_capacity(8 + bytes.len() + payload.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(bytes);
        out.extend_from_slice(payload.as_bytes());
        Ok(out)
    }

    fn decode_snapshot(bytes: &[u8]) -> Result<(PathBuf, ProjectSnapshot), String> {
        if bytes.len() < 8 || &bytes[..4] != MAGIC {
            return Err("snapshot de projeto inválido (magic)".into());
        }
        let root_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        if bytes.len() < 8 + root_len {
            return Err("snapshot de projeto truncado".into());
        }
        let root_text = std::str::from_utf8(&bytes[8..8 + root_len])
            .map_err(|_| "root path inválido no snapshot".to_string())?;
        let payload = std::str::from_utf8(&bytes[8 + root_len..])
            .map_err(|_| "payload inválido no snapshot".to_string())?;
        let snapshot: ProjectSnapshot =
            toml::from_str(payload).map_err(|e| format!("snapshot do projeto inválido: {e}"))?;
        Ok((PathBuf::from(root_text), snapshot))
    }
}

impl RollbackState for ProjectSim {
    type Input = PlayerFrame;

    fn snapshot(&self) -> Vec<u8> {
        self.encode_snapshot().unwrap_or_default()
    }

    fn restore(bytes: &[u8]) -> Result<Self, String> {
        let (root, snapshot) = Self::decode_snapshot(bytes)?;
        let mut project =
            Project::build(&root, snapshot.seed).map_err(|e| format!("{}: {}", e.code, e.msg))?;
        project
            .restore(&snapshot)
            .map_err(|e| format!("{}: {}", e.code, e.msg))?;
        Ok(Self { project, root })
    }

    fn step(&mut self, inputs: &[(u8, Self::Input)]) -> Result<(), String> {
        {
            let mut input = self.project.input.lock().expect("poisoned");
            for (player, frame) in inputs {
                input.stage_frame(
                    *player,
                    FrameKeys {
                        held: frame.held.clone(),
                        pressed: frame.pressed.clone(),
                        released: frame.released.clone(),
                    },
                );
            }
        }
        self.project
            .run_frames(1)
            .map_err(|e| format!("{}: {}", e.code, e.msg))
    }

    fn checksum(&self) -> u64 {
        self.project.state_hash().unwrap_or(0)
    }

    fn predict(previous: Option<&PlayerFrame>) -> PlayerFrame {
        PlayerFrame::predict(previous)
    }
}
