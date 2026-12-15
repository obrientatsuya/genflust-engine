//! Scrub determinístico do Live View (ENG-08-06-S02): grava checkpoints +
//! inputs por frame e, ao selecionar um frame, restaura o snapshot mais próximo
//! e replica os inputs até o alvo — recusando versões incompatíveis (E166).
use std::collections::BTreeMap;
use std::path::Path;

use api::EngineError;

use crate::{Project, ProjectSnapshot};

pub const MAX_SCRUB_CHECKPOINTS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrubReport {
    pub tick: u64,
    pub hash: u64,
    pub expected_hash: u64,
    pub matched: bool,
    pub replayed_frames: u64,
    pub snapshot_tick: u64,
}

pub struct Scrubber {
    pub seed: u64,
    pub frames: u64,
    pub code_hash: String,
    pub assets_hash: String,
    pub snapshots: BTreeMap<u64, ProjectSnapshot>,
    pub hashes: BTreeMap<u64, u64>,
    pub inputs: Vec<(u64, String, bool)>,
}

impl Scrubber {
    /// Executa o projeto uma vez capturando hash por frame, checkpoints e
    /// inputs aplicados (sem alterar a política de inputs do chamador).
    pub fn record(
        root: &Path,
        seed: u64,
        frames: u64,
        inputs: &[(u64, String, bool)],
        interval: u64,
        max_checkpoints: usize,
    ) -> Result<Self, EngineError> {
        let (code_hash, assets_hash) = crate::fingerprint::project_hashes(root);
        let mut project = Project::build(root, seed)?;
        project.run_frames(0)?;
        let mut scrub = Self {
            seed,
            frames,
            code_hash,
            assets_hash,
            snapshots: BTreeMap::new(),
            hashes: BTreeMap::new(),
            inputs: inputs.to_vec(),
        };
        scrub.snapshots.insert(0, project.snapshot()?);
        scrub.hashes.insert(0, project.frame_hash);
        let interval = interval.max(1);
        let max = max_checkpoints.max(1);
        for tick in 0..frames {
            for (frame, key, down) in inputs.iter().filter(|(f, _, _)| *f == tick) {
                let _ = frame;
                project.queue_input(key, *down);
            }
            project.run_frames(1)?;
            let now = project.clock.frame;
            scrub.hashes.insert(now, project.frame_hash);
            if now % interval == 0 {
                scrub.snapshots.insert(now, project.snapshot()?);
                while scrub.snapshots.len() > max {
                    // Preserva o checkpoint inicial e os mais recentes.
                    let Some(&key) = scrub.snapshots.keys().find(|t| **t != 0 && **t < now) else {
                        break;
                    };
                    scrub.snapshots.remove(&key);
                }
            }
        }
        Ok(scrub)
    }

    /// Restaura snapshot compatível + replica inputs até `target`; devolve o
    /// hash comparado com o gravado no replay original.
    pub fn scrub_to(&self, root: &Path, target: u64) -> Result<ScrubReport, EngineError> {
        if target > self.frames {
            return Err(EngineError::new(
                "E166",
                format!(
                    "frame {target} fora do intervalo gravado 0..={}",
                    self.frames
                ),
                "selecione um frame da timeline dentro da sessão",
            ));
        }
        let (code_hash, assets_hash) = crate::fingerprint::project_hashes(root);
        if code_hash != self.code_hash || assets_hash != self.assets_hash {
            return Err(EngineError::new(
                "E166",
                format!(
                    "scrub misturaria versões: código/assets atuais ({} / {}) diferem da gravação ({} / {})",
                    code_hash, assets_hash, self.code_hash, self.assets_hash
                ),
                "regenere a timeline/scrub após alterar código/assets ou reverta a versão",
            ));
        }
        let Some((&snap_tick, snapshot)) = self.snapshots.range(..=target).next_back() else {
            return Err(EngineError::new(
                "E166",
                format!("sem checkpoint para o frame {target}"),
                "aumente max_checkpoints ou regenere a timeline",
            ));
        };
        let mut project = Project::build(root, self.seed)?;
        project.restore(snapshot)?;
        while project.clock.frame < target {
            let current = project.clock.frame;
            for (frame, key, down) in self.inputs.iter().filter(|(f, _, _)| *f == current) {
                let _ = frame;
                project.queue_input(key, *down);
            }
            project.run_frames(1)?;
        }
        let expected = self.hashes.get(&target).copied().unwrap_or(0);
        let hash = project.frame_hash;
        Ok(ScrubReport {
            tick: target,
            hash,
            expected_hash: expected,
            matched: hash == expected,
            replayed_frames: target.saturating_sub(snap_tick),
            snapshot_tick: snap_tick,
        })
    }
}
