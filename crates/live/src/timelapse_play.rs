//! Reprodução temporal do pacote de sessão (ENG-08-07-S03/S04):
//! ordem real preservada, velocidade configurável e lacunas explícitas.
use api::EngineError;

use crate::timelapse::{Revision, SessionPackage};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackFrame {
    pub tick: u64,
    pub label: String,
    pub hold_ms: u32,
    pub revision: Revision,
    pub pixels: Option<Vec<u8>>,
    pub unavailable_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackPlan {
    pub speed: f32,
    pub frames: Vec<PlaybackFrame>,
    pub total_ms: u32,
    pub gaps: Vec<String>,
}

/// Gera sequência temporal preservando ordem real e lacunas explícitas.
/// `speed` > 0 acelera (>1) ou desacelera (<1); inválido = E163.
pub fn playback_plan(
    package: &SessionPackage,
    speed: f32,
    base_hold_ms: u32,
    exists: impl Fn(&str) -> bool,
) -> Result<PlaybackPlan, EngineError> {
    if !speed.is_finite() || speed <= 0.0 || speed > 32.0 {
        return Err(pkg_err("time-lapse speed must be in 0..=32 (>0)"));
    }
    let gaps = package.gaps(&exists);
    // Momentos = capturas + snapshots sem captura no mesmo tick, em ordem real.
    let mut moments: Vec<(
        u64,
        Option<&crate::timelapse::CapturedFrame>,
        Option<&crate::timelapse::SnapshotRef>,
    )> = package
        .frames()
        .into_iter()
        .map(|capture| (capture.tick, Some(capture), None))
        .collect();
    for snapshot in &package.snapshots {
        if let Some(slot) = moments
            .iter_mut()
            .find(|(tick, _, _)| *tick == snapshot.tick)
        {
            if slot.2.is_none() {
                slot.2 = Some(snapshot);
            }
        } else {
            moments.push((snapshot.tick, None, Some(snapshot)));
        }
    }
    moments.sort_by_key(|(tick, _, _)| *tick);
    let mut frames = Vec::new();
    for (_, capture, snapshot) in moments {
        if let Some(capture) = capture {
            let complete = capture.pixels.len() == (capture.width * capture.height) as usize;
            frames.push(PlaybackFrame {
                tick: capture.tick,
                label: capture.label.clone(),
                hold_ms: scale_ms(base_hold_ms.max(1), speed),
                revision: capture.revision.clone(),
                pixels: complete.then(|| capture.pixels.clone()),
                unavailable_reason: (!complete)
                    .then(|| "capture incomplete; segment unavailable".to_string()),
            });
        } else if let Some(snapshot) = snapshot {
            let available = exists(&snapshot.path);
            frames.push(PlaybackFrame {
                tick: snapshot.tick,
                label: format!("snapshot {}", snapshot.tick),
                hold_ms: scale_ms(base_hold_ms.max(1), speed),
                revision: package.revision.clone(),
                pixels: None,
                unavailable_reason: (!available)
                    .then(|| format!("snapshot {} missing; segment unavailable", snapshot.path)),
            });
        }
    }
    if frames.is_empty() {
        frames.push(PlaybackFrame {
            tick: 0,
            label: "no data".into(),
            hold_ms: scale_ms(base_hold_ms.max(1), speed),
            revision: package.revision.clone(),
            pixels: None,
            unavailable_reason: Some(
                "package has no captures/snapshots; segment unavailable".into(),
            ),
        });
    }
    let total_ms = frames.iter().map(|f| f.hold_ms).sum();
    Ok(PlaybackPlan {
        speed,
        frames,
        total_ms,
        gaps,
    })
}

fn scale_ms(ms: u32, speed: f32) -> u32 {
    ((ms as f32) / speed).round().max(1.0) as u32
}

fn pkg_err(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E163",
        format!("invalid package/time-lapse: {}", msg.into()),
        "generate the package with engine live or adjust speed and referenced artifacts",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_retention_is_marked_not_invented_and_speed_scales() {
        let rev = Revision::new("c1", "a1");
        let mut pkg = SessionPackage::new("s", 7, rev.clone());
        pkg.add_capture(5, "antes", 1, 1, 1, vec![1], &rev);
        pkg.add_snapshot(10, "out/missing.toml", "h");
        let plan = playback_plan(&pkg, 2.0, 1000, |p| p != "out/missing.toml").unwrap();
        assert_eq!(plan.total_ms, 1000, "2x acelera 2 momentos de 1000ms");
        assert!(plan.frames[0].pixels.is_some());
        assert!(plan.gaps.iter().any(|g| g.contains("snapshot missing")));
        let plan = playback_plan(&pkg, 0.0, 1000, |_| true).unwrap_err();
        assert_eq!(plan.code, "E163");
    }
}
