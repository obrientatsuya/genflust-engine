//! Adaptadores de saida do `Project` (janela) separados do loop.

use std::sync::{Arc, Mutex};

use api::EngineError;
use input::InputState;

use crate::Project;

impl Project {
    /// Expande o frame atual para o buffer RGBA `0x00RRGGBB` da janela
    /// (escala inteira + letterbox). O backend só apresenta; a rasterização
    /// continua neste framebuffer indexado (R9).
    pub fn window_buffer(&self, window_w: u32, window_h: u32) -> Result<Vec<u32>, EngineError> {
        let fb = self.framebuffer();
        let palette = self.palette();
        let viewport = window::Viewport::fit(window_w, window_h, fb.width as u32, fb.height as u32);
        window::render_scaled(
            fb.pixels(),
            fb.width as u32,
            fb.height as u32,
            palette,
            window_w,
            window_h,
            viewport,
        )
    }
}

impl window::FrameSource for Project {
    fn tick(&mut self) -> Result<(), EngineError> {
        self.run_frames(1)
    }

    fn frame_size(&self) -> (u32, u32) {
        self.resolution()
    }

    fn present(&self, window_w: u32, window_h: u32) -> Result<Vec<u32>, EngineError> {
        self.window_buffer(window_w, window_h)
    }

    fn input(&self) -> Arc<Mutex<InputState>> {
        self.input.clone()
    }

    fn finish(&mut self) -> Result<(), EngineError> {
        self.finish_recording()
    }
}
