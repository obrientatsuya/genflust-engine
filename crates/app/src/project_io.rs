//! Adaptadores de saida do `Project` (janela) separados do loop.

use api::EngineError;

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
