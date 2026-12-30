//! VFX exposure header strip: duration, particles, emitters, domain, deps.
use editor_core::VfxSession;
use gpui::{IntoElement, ParentElement};

use super::design::{self, Tone};
use crate::design_copy as copy;
pub(super) fn cost_kpis(session: &VfxSession) -> impl IntoElement {
    let cost = session.preview_cost();
    let deps = session.dependencies();
    let domain = session
        .screen_domain()
        .map(|d| d.label().to_string())
        .unwrap_or_else(|| "presentation".into());
    let domain_tone = if session.affects_simulation() {
        Tone::Warn
    } else {
        Tone::Neutral
    };
    design::metric_strip()
        .child(design::metric_cell(
            "Duration",
            format!("{:.2}", session.preview_duration()),
            "s",
            Tone::Neutral,
        ))
        .child(design::metric_cell(
            "Particles",
            format!("{}", cost.particles),
            &format!("/ {}", cost.particle_capacity),
            if cost.saturated() {
                Tone::Warn
            } else {
                Tone::Ok
            },
        ))
        .child(design::metric_cell(
            "Emitters",
            format!("{}", session.doc.emitters.len()),
            "/ 4",
            Tone::Neutral,
        ))
        .child(design::metric_cell("Domain", domain, "", domain_tone))
        .child(design::metric_cell(
            "Deps",
            format!("{}", deps.sounds.len()),
            &format!("{} | {} {}", copy::SOUNDS, deps.textures.len(), copy::TEX),
            Tone::Neutral,
        ))
}
