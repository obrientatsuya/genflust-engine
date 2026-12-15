//! Time-lapse com versões corretas (ENG-08-07): pacote de sessão explícito
//! (revisões de código/assets, inputs, snapshots e capturas), lacunas de
//! retenção e sequência temporal com velocidade configurável. Nunca inventa
//! reconstituição quando a fonte/versão falta.
use std::path::Path;

use api::EngineError;
use serde::{Deserialize, Serialize};

pub const TL_SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Revision {
    pub code_hash: String,
    pub assets_hash: String,
}

impl Revision {
    pub fn new(code_hash: impl Into<String>, assets_hash: impl Into<String>) -> Self {
        Self {
            code_hash: code_hash.into(),
            assets_hash: assets_hash.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PkgEvent {
    pub sequence: u64,
    pub tick: u64,
    pub kind: String,
    pub origin: String,
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputRecord {
    pub frame: u64,
    pub key: String,
    pub down: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotRef {
    pub tick: u64,
    pub path: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedFrame {
    pub tick: u64,
    pub label: String,
    pub frame_hash: u64,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub pixels: Vec<u8>,
    pub revision: Revision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionPackage {
    pub schema: u32,
    pub name: String,
    pub seed: u64,
    pub revision: Revision,
    pub events: Vec<PkgEvent>,
    pub inputs: Vec<InputRecord>,
    pub snapshots: Vec<SnapshotRef>,
    pub captures: Vec<CapturedFrame>,
}

impl Default for SessionPackage {
    fn default() -> Self {
        Self {
            schema: TL_SCHEMA,
            name: String::new(),
            seed: 0,
            revision: Revision::default(),
            events: Vec::new(),
            inputs: Vec::new(),
            snapshots: Vec::new(),
            captures: Vec::new(),
        }
    }
}

impl SessionPackage {
    pub fn new(name: &str, seed: u64, revision: Revision) -> Self {
        Self {
            schema: TL_SCHEMA,
            name: name.to_string(),
            seed,
            revision,
            ..Self::default()
        }
    }

    pub fn add_event(&mut self, event: &api::ObservationEvent) {
        self.events.push(PkgEvent {
            sequence: event.sequence,
            tick: event.tick,
            kind: event.kind.clone(),
            origin: event.origin.clone(),
            payload: format!("{:?}", event.payload),
        });
    }

    pub fn add_input(&mut self, frame: u64, key: &str, down: bool) {
        self.inputs.push(InputRecord {
            frame,
            key: key.to_string(),
            down,
        });
    }

    pub fn add_snapshot(&mut self, tick: u64, path: &str, hash: &str) {
        self.snapshots.push(SnapshotRef {
            tick,
            path: path.to_string(),
            hash: hash.to_string(),
        });
    }

    /// Captura confirmada ligada a uma revisão exata do projeto.
    #[allow(clippy::too_many_arguments)]
    pub fn add_capture(
        &mut self,
        tick: u64,
        label: &str,
        frame_hash: u64,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        revision: &Revision,
    ) {
        self.captures.push(CapturedFrame {
            tick,
            label: label.to_string(),
            frame_hash,
            width,
            height,
            pixels,
            revision: revision.clone(),
        });
    }

    /// Captura existente para a revisão pedida (nunca reutiliza pixels de uma
    /// revisão futura/diferente após reload de asset).
    pub fn capture_for_revision(&self, tick: u64, revision: &Revision) -> Option<&CapturedFrame> {
        self.captures
            .iter()
            .find(|c| c.tick == tick && &c.revision == revision)
    }

    /// Lacunas de reconstrução: snapshots ausentes no disco ou capturas vazias.
    pub fn gaps(&self, exists: impl Fn(&str) -> bool) -> Vec<String> {
        let mut gaps = Vec::new();
        for snapshot in &self.snapshots {
            if !exists(&snapshot.path) {
                gaps.push(format!(
                    "tick {}: snapshot ausente ({}); trecho indisponível",
                    snapshot.tick, snapshot.path
                ));
            }
        }
        for capture in &self.captures {
            if capture.pixels.len() != (capture.width * capture.height) as usize {
                gaps.push(format!(
                    "tick {}: captura '{}' incompleta (pixels ausentes)",
                    capture.tick, capture.label
                ));
            }
        }
        if self.captures.is_empty() && self.snapshots.is_empty() {
            gaps.push("pacote sem capturas nem snapshots: nada a reconstruir".into());
        }
        gaps
    }

    pub fn write(&self, path: &Path) -> Result<(), EngineError> {
        if self.schema != TL_SCHEMA {
            return Err(pkg_err(format!(
                "schema {} incompatível (atual {TL_SCHEMA})",
                self.schema
            )));
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| pkg_err(format!("falha ao serializar pacote: {e}")))?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| pkg_err(format!("não consegui criar {}: {e}", parent.display())))?;
        }
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, text.as_bytes())
            .map_err(|e| pkg_err(format!("não consegui escrever {}: {e}", temp.display())))?;
        if let Err(e) = std::fs::rename(&temp, path) {
            let _ = std::fs::remove_file(&temp);
            return Err(pkg_err(format!(
                "não consegui publicar {}: {e}",
                path.display()
            )));
        }
        Ok(())
    }

    pub fn read(path: &Path) -> Result<Self, EngineError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| pkg_err(format!("não consegui ler {}: {e}", path.display())))?;
        let package: Self =
            serde_json::from_str(&text).map_err(|e| pkg_err(format!("pacote inválido: {e}")))?;
        if package.schema != TL_SCHEMA {
            return Err(pkg_err(format!(
                "schema de pacote {} incompatível (atual {TL_SCHEMA})",
                package.schema
            )));
        }
        Ok(package)
    }

    /// Momentos relevantes em ordem real (tick, depois sequência de captura).
    pub fn frames(&self) -> Vec<&CapturedFrame> {
        let mut frames: Vec<&CapturedFrame> = self.captures.iter().collect();
        frames.sort_by_key(|f| f.tick);
        frames
    }

    pub fn event_at(&self, tick: u64) -> Vec<&PkgEvent> {
        self.events.iter().filter(|e| e.tick == tick).collect()
    }
}

fn pkg_err(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E163",
        format!("pacote/time-lapse inválido: {}", msg.into()),
        "gere o pacote com engine live ou ajuste speed e os artefatos referenciados",
    )
}

#[path = "timelapse_play.rs"]
mod playback;
pub use playback::{PlaybackFrame, PlaybackPlan, playback_plan};
