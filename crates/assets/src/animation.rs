//! Avaliador de animação compartilhado entre editor (timeline/preview) e
//! runtime (ENG-07-07-S04): mesma metadata, mesmo tick, mesmo frame.
use api::EngineError;

use crate::meta::{AssetMeta, LoopMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameSample {
    pub frame: u32,
    pub sequence_index: usize,
    pub local_tick: u64,
}

/// Duração em ticks (60Hz) de um frame: `frame_durations` explícito ou fps.
pub fn frame_ticks(meta: &AssetMeta, fps: u32, frame: u32) -> u32 {
    if let Some(&ticks) = meta.frame_durations.get(frame as usize) {
        return ticks.max(1);
    }
    let fps = fps.max(1);
    ((60 + fps / 2) / fps).max(1)
}

/// Sequência de frames de uma animação (ou do asset inteiro sem nome).
pub fn frame_sequence(
    meta: &AssetMeta,
    animation: Option<&str>,
) -> Result<(Vec<u32>, u32, LoopMode), EngineError> {
    let frames = meta.frames.max(1);
    let (from, to, fps, mode) =
        match animation {
            None => (0, frames - 1, meta.fps.max(1), LoopMode::Forward),
            Some(name) => {
                let anim = meta.animations.iter().find(|a| a.name == name).ok_or_else(|| {
                EngineError::new(
                    "E156",
                    format!("animação não encontrada: {name}"),
                    "use uma animação de [[animation]] ou omita o nome para o asset inteiro",
                )
            })?;
                (anim.from, anim.to, anim.fps.max(1), anim.mode)
            }
        };
    if to < from || to >= frames {
        return Err(EngineError::new(
            "E156",
            format!("animação fora dos {frames} frame(s): {from}..={to}"),
            "ajuste from/to em [[animation]] ou adicione frames",
        ));
    }
    let mut seq: Vec<u32> = (from..=to).collect();
    if mode == LoopMode::PingPong && to > from + 1 {
        for f in (from + 1..to).rev() {
            seq.push(f);
        }
    }
    Ok((seq, fps, mode))
}

/// Frame exibido no tick global `tick` (60Hz) para a animação pedida.
pub fn sample_animation(
    meta: &AssetMeta,
    animation: Option<&str>,
    tick: u64,
) -> Result<FrameSample, EngineError> {
    let (seq, fps, mode) = frame_sequence(meta, animation)?;
    let durations: Vec<u32> = seq.iter().map(|&f| frame_ticks(meta, fps, f)).collect();
    let total: u64 = durations.iter().map(|&d| u64::from(d)).sum();
    if total == 0 {
        return Err(EngineError::new(
            "E156",
            "animação sem duração",
            "defina frame_durations > 0 ou fps > 0",
        ));
    }
    let pos = match mode {
        LoopMode::Once => tick.min(total - 1),
        LoopMode::Forward | LoopMode::PingPong => tick % total,
    };
    let mut acc = 0u64;
    for (index, &dur) in durations.iter().enumerate() {
        let end = acc + u64::from(dur);
        if pos < end {
            return Ok(FrameSample {
                frame: seq[index],
                sequence_index: index,
                local_tick: pos - acc,
            });
        }
        acc = end;
    }
    unreachable!("pos < total garante retorno dentro da sequência")
}
