//! Janela pixel-perfect (ENGINE_VISION2 §2.3/§3.1): escala inteira,
//! letterbox e presentação do framebuffer indexado. A rasterização continua na
//! CPU; este crate só calcula a geometria, o buffer RGBA e o input de janela.
//!
//! O backend OS (softbuffer/miniquad) é a camada S01; a lógica abaixo é
//! determinística e testável headless.

use api::EngineError;
use gfx::Palette;
use input::InputState;

mod pacing;
pub use pacing::{FrameStats, Pacer, StatsSummary, TICK, WindowOptions};

#[cfg(feature = "desktop")]
mod keys;

#[cfg(feature = "desktop")]
pub mod desktop;
#[cfg(feature = "desktop")]
mod desktop_size;

/// Erro de backend de janela (E105), com correção.
#[cfg(feature = "desktop")]
pub(crate) fn backend(context: &str, error: impl std::fmt::Display) -> EngineError {
    EngineError::new(
        "E105",
        format!("janela: {context}: {error}"),
        "verifique o backend de janela e as libs do sistema (feature desktop)",
    )
}

/// Fonte de frames para o backend de janela: o `app` implementa sobre o
/// `Project`; a janela só chama tick/present/input (R9).
pub trait FrameSource {
    fn tick(&mut self) -> Result<(), EngineError>;
    fn present(&self, window_w: u32, window_h: u32) -> Result<Vec<u32>, EngineError>;
    fn input(&self) -> std::sync::Arc<std::sync::Mutex<InputState>>;
    /// Framebuffer dimensions; default keeps the historical 320x180 contract.
    fn frame_size(&self) -> (u32, u32) {
        (api::WIDTH as u32, api::HEIGHT as u32)
    }
    /// Encerramento opcional (ex.: finalizar captura de replay).
    fn finish(&mut self) -> Result<(), EngineError> {
        Ok(())
    }
}

/// Área do framebuffer na janela, com escala inteira e centralização.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    pub x: u32,
    pub y: u32,
    pub scale: u32,
    /// Dimensões lógicas do framebuffer.
    pub width: u32,
    pub height: u32,
}

impl Viewport {
    /// Escala inteira que cabe na janela; janela menor que o framebuffer usa
    /// escala 1 e recorta nas bordas.
    pub fn fit(window_w: u32, window_h: u32, fb_w: u32, fb_h: u32) -> Self {
        let scale = (window_w / fb_w.max(1)).min(window_h / fb_h.max(1)).max(1);
        let scaled_w = fb_w.saturating_mul(scale);
        let scaled_h = fb_h.saturating_mul(scale);
        Self {
            x: window_w.saturating_sub(scaled_w) / 2,
            y: window_h.saturating_sub(scaled_h) / 2,
            scale,
            width: fb_w,
            height: fb_h,
        }
    }

    pub fn scaled_width(&self) -> u32 {
        self.width.saturating_mul(self.scale)
    }

    pub fn scaled_height(&self) -> u32 {
        self.height.saturating_mul(self.scale)
    }

    /// Converte coordenadas da janela para o framebuffer; fora da área = None.
    pub fn map_mouse(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if x < 0 || y < 0 {
            return None;
        }
        let x = x as u32;
        let y = y as u32;
        if x < self.x || y < self.y {
            return None;
        }
        let fx = (x - self.x) / self.scale;
        let fy = (y - self.y) / self.scale;
        (fx < self.width && fy < self.height).then_some((fx as i32, fy as i32))
    }
}

/// Expande o framebuffer indexado para RGBA `0x00RRGGBB` no tamanho da janela,
/// com nearest e barras pretas de letterbox.
pub fn render_scaled(
    pixels: &[u8],
    fb_w: u32,
    fb_h: u32,
    palette: &Palette,
    window_w: u32,
    window_h: u32,
    viewport: Viewport,
) -> Result<Vec<u32>, EngineError> {
    if pixels.len() != (fb_w as usize) * (fb_h as usize) {
        return Err(EngineError::new(
            "E104",
            "framebuffer indexado com tamanho inválido",
            "passe exatamente fb_w * fb_h índices de paleta",
        ));
    }

    let mut out = vec![0u32; (window_w as usize) * (window_h as usize)];
    for fy in 0..fb_h {
        for fx in 0..fb_w {
            let index = pixels[(fy * fb_w + fx) as usize];
            let color = palette.rgba(index);
            let rgb = (u32::from(color.r) << 16) | (u32::from(color.g) << 8) | u32::from(color.b);
            let x0 = viewport.x + fx * viewport.scale;
            let y0 = viewport.y + fy * viewport.scale;
            for dy in 0..viewport.scale {
                for dx in 0..viewport.scale {
                    let x = x0 + dx;
                    let y = y0 + dy;
                    if x < window_w && y < window_h {
                        out[(y * window_w + x) as usize] = rgb;
                    }
                }
            }
        }
    }
    Ok(out)
}

/// Eventos de janela traduzidos para o input por tick. Foco perdido limpa
/// teclas/transições/fila; eventos enquanto sem foco são ignorados (S04).
#[derive(Debug, Clone)]
pub struct WindowInput {
    viewport: Viewport,
    focused: bool,
    mouse: Option<(i32, i32)>,
}

impl WindowInput {
    pub fn new(viewport: Viewport) -> Self {
        Self {
            viewport,
            focused: true,
            mouse: None,
        }
    }

    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    pub fn set_viewport(&mut self, viewport: Viewport) {
        self.viewport = viewport;
    }

    pub fn focused(&self) -> bool {
        self.focused
    }

    pub fn on_focus(&mut self, focused: bool, input: &mut InputState) {
        self.focused = focused;
        if !focused {
            input.release_all();
            self.mouse = None;
        }
    }

    pub fn on_key(&mut self, key: &str, down: bool, input: &mut InputState) {
        if self.focused {
            input.queue(key, down);
        }
    }

    pub fn on_mouse_move(&mut self, x: i32, y: i32) {
        if self.focused {
            self.mouse = Some((x, y));
        }
    }

    /// Mouse no espaço lógico do framebuffer, ou None se estiver na moldura.
    pub fn mouse(&self) -> Option<(i32, i32)> {
        self.mouse.and_then(|(x, y)| self.viewport.map_mouse(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::{Viewport, WindowInput, render_scaled};
    use api::InputSource;
    use gfx::Palette;
    use input::InputState;

    #[test]
    fn fit_uses_integer_scale_and_centers_letterbox() {
        let v = Viewport::fit(1000, 700, 320, 180);
        assert_eq!((v.scale, v.x, v.y), (3, 20, 80));
        assert_eq!((v.scaled_width(), v.scaled_height()), (960, 540));

        let v = Viewport::fit(1280, 720, 320, 180);
        assert_eq!((v.scale, v.x, v.y), (4, 0, 0));

        let v = Viewport::fit(200, 100, 320, 180);
        assert_eq!((v.scale, v.x, v.y), (1, 0, 0));
    }

    #[test]
    fn mouse_maps_only_inside_the_scaled_area() {
        let v = Viewport::fit(1000, 700, 320, 180);
        assert_eq!(v.map_mouse(20, 80), Some((0, 0)));
        assert_eq!(v.map_mouse(979, 619), Some((319, 179)));
        assert_eq!(v.map_mouse(19, 80), None, "barra esquerda");
        assert_eq!(v.map_mouse(980, 80), None, "à direita da área");
        assert_eq!(v.map_mouse(20, 619), Some((0, 179)));
        assert_eq!(v.map_mouse(-1, 80), None);
    }

    #[test]
    fn render_scales_nearest_and_letterboxes() {
        let palette = Palette::default();
        let viewport = Viewport::fit(4, 4, 2, 2);
        let out = render_scaled(&[1, 2, 3, 4], 2, 2, &palette, 4, 4, viewport).unwrap();
        assert_eq!(out.len(), 16);
        let c1 = palette.rgba(1);
        let rgb1 = (u32::from(c1.r) << 16) | (u32::from(c1.g) << 8) | u32::from(c1.b);
        assert_eq!(out[0], rgb1);
        assert_eq!(out[1], rgb1);
        assert_eq!(out[4], rgb1);
        assert_eq!(out[5], rgb1);
    }

    #[test]
    fn render_letterboxes_with_black_bars() {
        let palette = Palette::default();
        let viewport = Viewport::fit(4, 6, 2, 2);
        assert_eq!((viewport.scale, viewport.x, viewport.y), (2, 0, 1));
        let out = render_scaled(&[1, 2, 3, 4], 2, 2, &palette, 4, 6, viewport).unwrap();
        assert_eq!(out[0], 0, "barra superior preta");
        assert_eq!(out[3], 0, "último pixel da barra superior");
        let c1 = palette.rgba(1);
        let rgb1 = (u32::from(c1.r) << 16) | (u32::from(c1.g) << 8) | u32::from(c1.b);
        assert_eq!(out[4], rgb1, "conteúdo começa em y=1");
        assert_eq!(out[5], rgb1);
    }

    #[test]
    fn focus_loss_releases_input_and_ignores_events() {
        let mut input = InputState::new();
        input.begin_frame();
        input.queue("right", true);
        input.begin_frame();
        assert!(input.down("right"));

        let mut window = WindowInput::new(Viewport::fit(320, 180, 320, 180));
        window.on_focus(false, &mut input);
        input.begin_frame();
        assert!(!input.down("right"), "foco perdido solta as teclas");
        assert!(input.released("right"));

        window.on_key("right", true, &mut input);
        assert!(!input.down("right"), "evento sem foco é ignorado");

        window.on_focus(true, &mut input);
        window.on_key("right", true, &mut input);
        input.begin_frame();
        assert!(input.down("right"));
    }

    #[test]
    fn window_mouse_uses_the_viewport() {
        let mut window = WindowInput::new(Viewport::fit(1000, 700, 320, 180));
        window.on_mouse_move(20, 80);
        assert_eq!(window.mouse(), Some((0, 0)));
        window.on_mouse_move(19, 80);
        assert_eq!(window.mouse(), None);
        window.on_mouse_move(-5, 80);
        assert_eq!(window.mouse(), None);
    }
}
