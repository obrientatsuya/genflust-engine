//! Rewind por snapshots + inputs (§4.13/ENG-04-06): checkpoints periódicos,
//! replay determinístico até o frame alvo, ramificação invalida o futuro.

use std::collections::{BTreeMap, VecDeque};

use api::EngineError;

use crate::Project;
use crate::snapshot::ProjectSnapshot;

#[derive(Debug)]
pub struct RewindState {
    pub interval: u64,
    pub max_checkpoints: usize,
    pub checkpoints: VecDeque<(u64, ProjectSnapshot)>,
    /// Tick (frame inicial 0-based) → transições de input aplicadas nele.
    pub inputs: BTreeMap<u64, Vec<(String, bool)>>,
    pub playing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RewindReport {
    pub from: u64,
    pub to: u64,
    pub hash: u64,
    pub checkpoints: usize,
}

impl Project {
    /// Liga o buffer de rewind (inputs + checkpoints); sem chamada, custo zero.
    pub fn start_rewind(
        &mut self,
        interval: u64,
        max_checkpoints: usize,
    ) -> Result<(), EngineError> {
        if interval == 0 || max_checkpoints == 0 {
            return Err(EngineError::new(
                "E131",
                "rewind exige interval e max_checkpoints >= 1",
                "use engine rewind com checkpoint a cada N frames (N >= 1)",
            ));
        }
        self.input.lock().expect("poisoned").start_recording();
        let mut state = RewindState {
            interval,
            max_checkpoints,
            checkpoints: VecDeque::new(),
            inputs: BTreeMap::new(),
            playing: false,
        };
        if self.loaded {
            state
                .checkpoints
                .push_back((self.clock.frame, self.snapshot()?));
        }
        self.rewind = Some(state);
        Ok(())
    }

    /// Grava checkpoint inicial após `load()` antes do primeiro tick.
    pub(crate) fn rewind_on_loaded(&mut self) -> Result<(), EngineError> {
        let need = self
            .rewind
            .as_ref()
            .is_some_and(|state| state.checkpoints.is_empty());
        if need {
            let snap = self.snapshot()?;
            if let Some(state) = self.rewind.as_mut() {
                state.checkpoints.push_back((snap.frame, snap));
            }
        }
        Ok(())
    }

    /// Após cada tick concluído: registra inputs do tick e checkpoint periódico.
    pub(crate) fn rewind_after_tick(&mut self) -> Result<(), EngineError> {
        let events: Vec<(String, bool)> = self
            .input
            .lock()
            .expect("poisoned")
            .drain_recorded()
            .into_iter()
            .map(|e| (e.key, e.down))
            .collect();
        let Some(state) = self.rewind.as_ref() else {
            return Ok(());
        };
        let interval = state.interval;
        let frame = self.clock.frame;
        let tick_index = frame.saturating_sub(1);
        if let Some(state) = self.rewind.as_mut()
            && (state.playing || !state.inputs.contains_key(&tick_index))
        {
            state.inputs.insert(tick_index, events);
        }
        if interval > 0 && frame.is_multiple_of(interval) {
            let snap = self.snapshot()?;
            let max = self.rewind.as_ref().map(|s| s.max_checkpoints).unwrap_or(1);
            if let Some(state) = self.rewind.as_mut() {
                state.checkpoints.push_back((frame, snap));
                while state.checkpoints.len() > max {
                    state.checkpoints.pop_front();
                }
                let oldest = state.checkpoints.front().map(|(f, _)| *f).unwrap_or(0);
                state.inputs.retain(|tick, _| *tick >= oldest);
            }
        }
        Ok(())
    }

    pub fn rewind_enabled(&self) -> bool {
        self.rewind.is_some()
    }

    pub fn rewind_checkpoints(&self) -> usize {
        self.rewind
            .as_ref()
            .map(|state| state.checkpoints.len())
            .unwrap_or(0)
    }

    /// Volta `back` frames a partir do frame atual e reproduz até o alvo.
    pub fn rewind_back(&mut self, back: u64) -> Result<RewindReport, EngineError> {
        let current = self.clock.frame;
        if back == 0 {
            return Err(EngineError::new(
                "E131",
                "rewind exige voltar ao menos 1 frame",
                "use engine rewind 5 (frames a voltar)",
            ));
        }
        if back > current {
            return Err(EngineError::new(
                "E131",
                format!("rewind de {back} frames excede o histórico (frame atual {current})"),
                format!("use um valor entre 1 e {current}"),
            ));
        }
        let target = current - back;
        let Some(state) = self.rewind.as_ref() else {
            return Err(EngineError::new(
                "E131",
                "rewind não está ativo",
                "chame start_rewind antes de rodar/voltar (engine rewind ativa o buffer)",
            ));
        };
        let Some((cp_frame, checkpoint)) = state
            .checkpoints
            .iter()
            .rev()
            .find(|(frame, _)| *frame <= target)
            .cloned()
        else {
            let oldest = state
                .checkpoints
                .front()
                .map(|(f, _)| *f)
                .unwrap_or(current);
            return Err(EngineError::new(
                "E131",
                format!(
                    "destino frame {target} fora da retenção (checkpoint mais antigo {oldest})"
                ),
                format!(
                    "volte no máximo {} frames ou aumente [rewind] max_checkpoints/every",
                    current.saturating_sub(oldest)
                ),
            ));
        };
        // Guarda os inputs do trecho a reproduzir e invalida o futuro.
        let replay: BTreeMap<u64, Vec<(String, bool)>> = state
            .inputs
            .range(cp_frame..target)
            .map(|(tick, events)| (*tick, events.clone()))
            .collect();
        if let Some(state) = self.rewind.as_mut() {
            state.checkpoints.retain(|(frame, _)| *frame <= cp_frame);
            state.inputs.retain(|tick, _| *tick < cp_frame);
            state.playing = true;
        }
        self.restore(&checkpoint)?;
        for tick in cp_frame..target {
            let events = replay.get(&tick).cloned().unwrap_or_default();
            for (key, down) in events {
                self.queue_input(&key, down);
            }
            self.run_frames(1)?;
        }
        let hash = self.frame_hash;
        let mut total_checkpoints = 0usize;
        if let Some(state) = self.rewind.as_mut() {
            state.playing = false;
            state.checkpoints.retain(|(frame, _)| *frame <= target);
            state.inputs.retain(|tick, _| *tick < target);
            total_checkpoints = state.checkpoints.len();
        }
        Ok(RewindReport {
            from: current,
            to: target,
            hash,
            checkpoints: total_checkpoints,
        })
    }
}
