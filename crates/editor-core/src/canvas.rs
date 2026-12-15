//! Canvas pixel-perfect (ENG-07-02): zoom/pan com âncora no cursor, grid
//! separado dos pixels, recorte lógico e preview 1x/ampliado sem suavização.
//! Toda a matemática é pura e testável sem abrir janela.

pub const MIN_ZOOM: u32 = 1;
pub const MAX_ZOOM: u32 = 64;
pub const PAN_STEP: f64 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CanvasAction {
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ZoomFit,
    ToggleGrid,
    PanLeft,
    PanRight,
    PanUp,
    PanDown,
}

impl CanvasAction {
    pub fn all() -> [CanvasAction; 9] {
        [
            CanvasAction::ZoomIn,
            CanvasAction::ZoomOut,
            CanvasAction::ZoomReset,
            CanvasAction::ZoomFit,
            CanvasAction::ToggleGrid,
            CanvasAction::PanLeft,
            CanvasAction::PanRight,
            CanvasAction::PanUp,
            CanvasAction::PanDown,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            CanvasAction::ZoomIn => "Zoom +",
            CanvasAction::ZoomOut => "Zoom -",
            CanvasAction::ZoomReset => "100%",
            CanvasAction::ZoomFit => "Fit",
            CanvasAction::ToggleGrid => "Grid",
            CanvasAction::PanLeft => "←",
            CanvasAction::PanRight => "→",
            CanvasAction::PanUp => "↑",
            CanvasAction::PanDown => "↓",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CanvasState {
    pub zoom: u32,
    pub pan_x: f64,
    pub pan_y: f64,
    pub grid: bool,
    pub cursor: Option<(u32, u32)>,
    pub sprite_w: u32,
    pub sprite_h: u32,
    pub viewport_w: u32,
    pub viewport_h: u32,
}

impl CanvasState {
    /// Estado inicial centralizado com zoom inteiro adequado ao sprite.
    pub fn new(sprite_w: u32, sprite_h: u32) -> Self {
        Self::with_viewport(sprite_w, sprite_h, 640, 480)
    }

    pub fn with_viewport(sprite_w: u32, sprite_h: u32, viewport_w: u32, viewport_h: u32) -> Self {
        let mut state = Self {
            zoom: 1,
            pan_x: 0.0,
            pan_y: 0.0,
            grid: false,
            cursor: None,
            sprite_w: sprite_w.max(1),
            sprite_h: sprite_h.max(1),
            viewport_w: viewport_w.max(1),
            viewport_h: viewport_h.max(1),
        };
        state.fit();
        state
    }

    pub fn set_viewport(&mut self, width: u32, height: u32) {
        self.viewport_w = width.max(1);
        self.viewport_h = height.max(1);
    }

    pub fn center(&mut self) {
        self.pan_x =
            (f64::from(self.viewport_w) - f64::from(self.sprite_w) * f64::from(self.zoom)) / 2.0;
        self.pan_y =
            (f64::from(self.viewport_h) - f64::from(self.sprite_h) * f64::from(self.zoom)) / 2.0;
    }

    /// Maior zoom inteiro que cabe na viewport, com margem de 8 px.
    pub fn fit(&mut self) {
        let available_w = self.viewport_w.saturating_sub(16).max(1);
        let available_h = self.viewport_h.saturating_sub(16).max(1);
        let zx = available_w / self.sprite_w.max(1);
        let zy = available_h / self.sprite_h.max(1);
        self.zoom = zx.min(zy).clamp(MIN_ZOOM, MAX_ZOOM);
        self.center();
    }

    pub fn reset(&mut self) {
        self.zoom = 1;
        self.center();
    }

    /// Ampliação ancorada: o pixel sob `(anchor_x, anchor_y)` continua ali.
    pub fn zoom_at(&mut self, new_zoom: u32, anchor_x: f64, anchor_y: f64) {
        let old = f64::from(self.zoom);
        let logical_x = (anchor_x - self.pan_x) / old;
        let logical_y = (anchor_y - self.pan_y) / old;
        self.zoom = new_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        let zoom = f64::from(self.zoom);
        self.pan_x = anchor_x - logical_x * zoom;
        self.pan_y = anchor_y - logical_y * zoom;
        self.cursor = self.pixel_at(anchor_x, anchor_y);
    }

    pub fn zoom_in(&mut self) {
        let anchor = self.viewport_center();
        self.zoom_at(self.zoom.saturating_mul(2), anchor.0, anchor.1);
    }

    pub fn zoom_out(&mut self) {
        let anchor = self.viewport_center();
        self.zoom_at(self.zoom.div_ceil(2).max(MIN_ZOOM), anchor.0, anchor.1);
    }

    pub fn pan(&mut self, dx: f64, dy: f64) {
        self.pan_x += dx;
        self.pan_y += dy;
    }

    /// Ponto de tela do canvas → pixel lógico (recortado ao sprite/viewport).
    pub fn pixel_at(&self, canvas_x: f64, canvas_y: f64) -> Option<(u32, u32)> {
        if self.zoom == 0 || !canvas_x.is_finite() || !canvas_y.is_finite() {
            return None;
        }
        if canvas_x < 0.0
            || canvas_y < 0.0
            || canvas_x >= f64::from(self.viewport_w)
            || canvas_y >= f64::from(self.viewport_h)
        {
            return None;
        }
        let x = (canvas_x - self.pan_x) / f64::from(self.zoom);
        let y = (canvas_y - self.pan_y) / f64::from(self.zoom);
        if x < 0.0 || y < 0.0 || x >= f64::from(self.sprite_w) || y >= f64::from(self.sprite_h) {
            return None;
        }
        Some((x.floor() as u32, y.floor() as u32))
    }

    pub fn set_cursor(&mut self, canvas_x: f64, canvas_y: f64) {
        self.cursor = self.pixel_at(canvas_x, canvas_y);
    }

    /// Limites visíveis em pixels lógicos (x0,y0,x1,y1; x1/y1 exclusivos).
    pub fn visible_bounds(&self) -> Option<(u32, u32, u32, u32)> {
        if self.zoom == 0 {
            return None;
        }
        let z = f64::from(self.zoom);
        let x0 = ((-self.pan_x) / z).floor().max(0.0) as u32;
        let y0 = ((-self.pan_y) / z).floor().max(0.0) as u32;
        let x1 = ((f64::from(self.viewport_w) - self.pan_x) / z)
            .ceil()
            .min(f64::from(self.sprite_w)) as u32;
        let y1 = ((f64::from(self.viewport_h) - self.pan_y) / z)
            .ceil()
            .min(f64::from(self.sprite_h)) as u32;
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    }

    pub fn apply(&mut self, action: CanvasAction) {
        match action {
            CanvasAction::ZoomIn => self.zoom_in(),
            CanvasAction::ZoomOut => self.zoom_out(),
            CanvasAction::ZoomReset => self.reset(),
            CanvasAction::ZoomFit => self.fit(),
            CanvasAction::ToggleGrid => self.grid = !self.grid,
            CanvasAction::PanLeft => self.pan(PAN_STEP, 0.0),
            CanvasAction::PanRight => self.pan(-PAN_STEP, 0.0),
            CanvasAction::PanUp => self.pan(0.0, PAN_STEP),
            CanvasAction::PanDown => self.pan(0.0, -PAN_STEP),
        }
    }

    pub fn status_label(&self) -> String {
        let cursor = self
            .cursor
            .map(|(x, y)| format!("{x},{y}"))
            .unwrap_or_else(|| "off".into());
        format!(
            "zoom {}x · grid {} · pixel {cursor} · pan {:.0},{:.0}",
            self.zoom,
            if self.grid { "on" } else { "off" },
            self.pan_x,
            self.pan_y
        )
    }

    fn viewport_center(&self) -> (f64, f64) {
        (
            f64::from(self.viewport_w) / 2.0,
            f64::from(self.viewport_h) / 2.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_open_fits_integer_zoom_around_sprite() {
        let canvas = CanvasState::with_viewport(320, 180, 860, 400);
        assert_eq!(canvas.zoom, 2);
        assert_eq!(canvas.pan_x, (860.0 - 640.0) / 2.0);
        assert_eq!(canvas.pan_y, (400.0 - 360.0) / 2.0);
    }
}
