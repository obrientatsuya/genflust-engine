//! VFX exposure header strip: duration, particles, emitters, domain, deps.
use editor_core::VfxSession;
use gpui::{IntoElement, ParentElement};

use super::design;
pub(super) fn cost_kpis(session: &VfxSession) -> impl IntoElement {
    let cost = session.preview_cost();
    let deps = session.dependencies();
    let domain = session
        .screen_domain()
        .map(|d| d.label().to_string())
        .unwrap_or_else(|| "presentation".into());
    let domain_color = if session.affects_simulation() {
        design::WARN
    } else {
        design::TEXT
    };
    design::metric_strip()
        .child(design::metric_cell(
            "Duration",
            format!("{:.2}", session.preview_duration()),
            "s",
            design::TEXT,
        ))
        .child(design::metric_cell(
            "Particles",
            format!("{}", cost.particles),
            &format!("/ {}", cost.particle_capacity),
            if cost.saturated() {
                design::WARN
            } else {
                design::OK
            },
        ))
        .child(design::metric_cell(
            "Emitters",
            format!("{}", session.doc.emitters.len()),
            "/ 4",
            design::TEXT,
        ))
        .child(design::metric_cell("Domain", domain, "", domain_color))
        .child(design::metric_cell(
            "Deps",
            format!("{}", deps.sounds.len()),
            &format!("sounds | {} tex", deps.textures.len()),
            design::TEXT,
        ))
}
