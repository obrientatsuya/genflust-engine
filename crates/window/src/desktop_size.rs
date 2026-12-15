//! Viewport helpers for the desktop backend (kept small for R1).
use crate::Viewport;

pub(crate) fn fit_viewport(width: u32, height: u32, frame_size: (u32, u32)) -> Viewport {
    Viewport::fit(width, height, frame_size.0, frame_size.1)
}

pub(crate) fn initial_window_size(frame_size: (u32, u32)) -> (f64, f64) {
    (
        f64::from((frame_size.0 * 2).clamp(320, 1280)),
        f64::from((frame_size.1 * 2).clamp(180, 720)),
    )
}
