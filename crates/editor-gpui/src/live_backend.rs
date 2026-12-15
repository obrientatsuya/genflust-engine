//! Boundary between the GPUI Live View and the running project (implemented
//! by `app`; keeps editor-gpui free of simulation/render specifics). ≤5
//! methods: tick, frame, input, restart, drain_actions.
use live::agent::AgentAction;

#[derive(Debug, Clone, PartialEq)]
pub struct LiveOverlay {
    pub key: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone)]
pub struct LiveFrame {
    pub tick: u64,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub colors: Vec<u32>,
    pub overlays: Vec<LiveOverlay>,
}

impl Default for LiveFrame {
    fn default() -> Self {
        Self {
            tick: 0,
            width: 320,
            height: 180,
            pixels: vec![0; 320 * 180],
            colors: vec![0; 32],
            overlays: Vec::new(),
        }
    }
}

/// One Live View backend. The view owns pause/step; the backend only runs one
/// deterministic project tick per call, presents the indexed frame and
/// drains agent/feed actions.
pub trait LiveBackend {
    fn tick(&mut self, dt_ms: u32);
    fn frame(&self) -> LiveFrame;
    fn queue_input(&mut self, key: &str, down: bool);
    fn restart(&mut self);
    fn drain_actions(&mut self) -> Vec<AgentAction>;
}

/// Entry point implemented in `editor-gpui` (GPUI feature) and called by app.
#[cfg(feature = "gpui")]
pub fn run_live_window(
    backend: Box<dyn LiveBackend>,
    root: &std::path::Path,
    project_name: &str,
    calm: bool,
) -> Result<(), api::EngineError> {
    crate::live_open::run_window(backend, root, project_name, calm)
}
