//! Ferramentas de pintura e formas (ENG-07-03/04): um gesto = um comando de
//! histórico; preview ao vivo é revertido por cancelamento sem deixar rastro.
use api::{EngineError, TRANSPARENT};

use crate::pixels::{ellipse_points, flood_fill, line_points, rect_points};
use crate::session::{EditSession, PendingGesture, Tool};

impl EditSession {
    /// Stamping atômico com simetria, recorte de bordas e clipping da seleção.
    pub fn stamp(&mut self, x: i32, y: i32, color: u8) {
        let width = self.width();
        let height = self.height();
        let symmetry = self.symmetry.clone();
        let selection = self.selection;
        let points = symmetry.expand(x, y, width, height);
        for (px, py) in points {
            if let Some(sel) = selection
                && !sel.contains(px, py)
            {
                continue;
            }
            let idx = py as usize * width as usize + px as usize;
            self.frames[self.active_frame][self.active_layer][idx] = color;
        }
    }

    pub fn pointer_down(&mut self, x: i32, y: i32) -> Result<(), EngineError> {
        self.cancel_gesture();
        match self.tool {
            Tool::Eyedropper => {
                self.pick_color(x, y);
                Ok(())
            }
            Tool::Bucket => self.fill_bucket(x, y),
            Tool::Select | Tool::Move => {
                self.begin_selection_tool(x, y);
                Ok(())
            }
            tool => {
                let before = self.snapshot();
                let base_pixels = self.active_pixels().to_vec();
                let base_selection = self.selection;
                let label = tool.label().to_string();
                self.pending = Some(PendingGesture {
                    label,
                    before,
                    tool,
                    start: (x, y),
                    last: (x, y),
                    base_pixels,
                    base_selection,
                });
                match tool {
                    Tool::Pencil => self.stamp(x, y, self.color),
                    Tool::Eraser => self.stamp(x, y, TRANSPARENT),
                    other if other.is_shape() => self.paint_shape(other, (x, y), (x, y)),
                    _ => {}
                }
                Ok(())
            }
        }
    }

    pub fn pointer_move(&mut self, x: i32, y: i32) -> Result<(), EngineError> {
        let Some(mut pending) = self.pending.take() else {
            return Ok(());
        };
        match pending.tool {
            Tool::Pencil | Tool::Eraser => {
                let color = if pending.tool == Tool::Pencil {
                    self.color
                } else {
                    TRANSPARENT
                };
                for (px, py) in line_points(pending.last.0, pending.last.1, x, y) {
                    self.stamp(px, py, color);
                }
                pending.last = (x, y);
                self.pending = Some(pending);
            }
            tool if tool.is_shape() => {
                self.frames[self.active_frame][self.active_layer] = pending.base_pixels.clone();
                pending.last = (x, y);
                self.paint_shape(tool, pending.start, (x, y));
                self.pending = Some(pending);
            }
            Tool::Select | Tool::Move => {
                self.move_selection_pointer(&mut pending, x, y);
                self.pending = Some(pending);
            }
            _ => self.pending = Some(pending),
        }
        Ok(())
    }

    pub fn pointer_up(&mut self) -> Result<(), EngineError> {
        let Some(pending) = self.pending.take() else {
            return Ok(());
        };
        if matches!(pending.tool, Tool::Select) {
            self.sync_document();
            return Ok(());
        }
        self.commit_gesture(pending)
    }

    pub(crate) fn commit_gesture(&mut self, pending: PendingGesture) -> Result<(), EngineError> {
        let after = self.snapshot();
        if pending.before != after
            && let Err(err) = self.history.record(&pending.label, &pending.before, &after)
        {
            self.restore(pending.before);
            return Err(err);
        }
        self.sync_document();
        Ok(())
    }

    fn paint_shape(&mut self, tool: Tool, start: (i32, i32), end: (i32, i32)) {
        let (sx, sy) = start;
        let (ex, ey) = end;
        let color = self.color;
        let points = match tool {
            Tool::Line => line_points(sx, sy, ex, ey),
            Tool::Rect => rect_points(sx, sy, ex, ey, false),
            Tool::RectFilled => rect_points(sx, sy, ex, ey, true),
            Tool::Ellipse => ellipse_points(sx, sy, ex, ey, false),
            Tool::EllipseFilled => ellipse_points(sx, sy, ex, ey, true),
            _ => Vec::new(),
        };
        for (px, py) in points {
            self.stamp(px, py, color);
        }
    }

    fn pick_color(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 || x >= self.width() as i32 || y >= self.height() as i32 {
            return;
        }
        let idx = y as usize * self.width() as usize + x as usize;
        let sampled = self.composite_active()[idx];
        if sampled < 32 {
            self.color = sampled;
        }
    }

    fn fill_bucket(&mut self, x: i32, y: i32) -> Result<(), EngineError> {
        let width = self.width();
        let height = self.height();
        let color = self.color;
        let selection = self.selection;
        let starts = self.symmetry.expand(x, y, width, height);
        self.edit("balde", move |session| {
            let pixels = session.active_pixels_mut();
            for (px, py) in starts {
                let _ = flood_fill(pixels, width, height, (px, py), color, selection)?;
            }
            Ok(())
        })
    }
}
