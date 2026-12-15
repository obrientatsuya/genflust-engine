//! Seleção, mover, cancelar/confirmar e cópia entre frames (ENG-07-05).
use api::{EngineError, TRANSPARENT};

use crate::selection::{Clipboard, Selection};
use crate::session::{EditSession, PendingGesture, Tool};

impl EditSession {
    pub(crate) fn begin_selection_tool(&mut self, x: i32, y: i32) {
        match self.tool {
            Tool::Select => {
                let before = self.snapshot();
                let base_pixels = self.active_pixels().to_vec();
                self.pending = Some(PendingGesture {
                    label: "selection".into(),
                    before,
                    tool: Tool::Select,
                    start: (x, y),
                    last: (x, y),
                    base_pixels,
                    base_selection: self.selection,
                });
            }
            Tool::Move => {
                let Some(sel) = self.selection else {
                    return;
                };
                if !sel.contains(x.max(0) as u32, y.max(0) as u32) {
                    return;
                }
                let before = self.snapshot();
                let base_pixels = self.active_pixels().to_vec();
                self.pending = Some(PendingGesture {
                    label: "mover".into(),
                    before,
                    tool: Tool::Move,
                    start: (x, y),
                    last: (x, y),
                    base_pixels,
                    base_selection: Some(sel),
                });
            }
            _ => {}
        }
    }

    pub(crate) fn move_selection_pointer(&mut self, pending: &mut PendingGesture, x: i32, y: i32) {
        match pending.tool {
            Tool::Select => {
                let sel = Selection::from_drag(
                    pending.start.0,
                    pending.start.1,
                    x,
                    y,
                    self.width(),
                    self.height(),
                );
                self.selection = Some(sel);
                pending.last = (x, y);
            }
            Tool::Move => {
                let Some(sel) = pending.base_selection else {
                    return;
                };
                let width = self.width() as i32;
                let height = self.height() as i32;
                // Regra de borda explícita: o deslocamento é limitado para a
                // seleção inteira permanecer no canvas (nunca perde pixel em
                // silêncio); a origem recebe `move_fill` (padrão transparente).
                let mut dx = x - pending.start.0;
                let mut dy = y - pending.start.1;
                let min_dx = -(sel.x as i32);
                let max_dx = width - sel.x as i32 - sel.w as i32;
                let min_dy = -(sel.y as i32);
                let max_dy = height - sel.y as i32 - sel.h as i32;
                dx = dx.clamp(min_dx, max_dx);
                dy = dy.clamp(min_dy, max_dy);
                let w = self.width() as usize;
                let mut next = pending.base_pixels.clone();
                let fill = self.move_fill;
                for sy in 0..sel.h {
                    for sx in 0..sel.w {
                        let ox = sel.x + sx;
                        let oy = sel.y + sy;
                        let src_i = oy as usize * w + ox as usize;
                        let value = pending.base_pixels[src_i];
                        next[src_i] = fill;
                        let tx = ox as i32 + dx;
                        let ty = oy as i32 + dy;
                        if tx >= 0 && ty >= 0 && tx < width && ty < height {
                            let dst_i = ty as usize * w + tx as usize;
                            next[dst_i] = value;
                        }
                    }
                }
                self.frames[self.active_frame][self.active_layer] = next;
                let moved = Selection {
                    x: (sel.x as i32 + dx) as u32,
                    y: (sel.y as i32 + dy) as u32,
                    w: sel.w,
                    h: sel.h,
                };
                self.selection = Some(moved);
                pending.last = (x, y);
            }
            _ => {}
        }
    }

    /// Copia a região selecionada do frame/camada ativa para o clipboard.
    pub fn copy_selection(&mut self) -> Result<(), EngineError> {
        let sel = self.selection.ok_or_else(|| {
            EngineError::new(
                "E153",
                "nothing selected to copy",
                "use the select tool to mark a region first",
            )
        })?;
        let w = self.width();
        let pixels_active = self.active_pixels();
        let mut pixels = Vec::with_capacity((sel.w * sel.h) as usize);
        for y in sel.y..sel.y + sel.h {
            for x in sel.x..sel.x + sel.w {
                let value = pixels_active[y as usize * w as usize + x as usize];
                if value != TRANSPARENT && value as usize >= self.doc.palette.len() {
                    return Err(EngineError::new(
                        "E153",
                        format!("invalid palette index in copy: {value}"),
                        "fix palette/indices before copying",
                    ));
                }
                pixels.push(value);
            }
        }
        self.clipboard = Some(Clipboard {
            width: sel.w,
            height: sel.h,
            pixels,
            palette_hash: Clipboard::palette_hash(&self.doc.palette),
        });
        Ok(())
    }

    /// Cola o clipboard no frame alvo como um único comando de histórico.
    /// Pixels transparentes do clipboard são ignorados; respecta a seleção
    /// como clip quando existir.
    pub fn paste_to_frame(&mut self, frame: usize, x: i32, y: i32) -> Result<(), EngineError> {
        if frame >= self.frames.len() {
            return Err(EngineError::new(
                "E153",
                format!("frame {frame} does not exist"),
                "add the frame before pasting",
            ));
        }
        let clip = self.clipboard.clone().ok_or_else(|| {
            EngineError::new(
                "E153",
                "clipboard is empty",
                "select a region and use copy_selection before pasting",
            )
        })?;
        if clip.palette_hash != Clipboard::palette_hash(&self.doc.palette) {
            return Err(EngineError::new(
                "E153",
                "palette changed since copy; paste cancelled",
                "copy the region again with the current palette",
            ));
        }
        let width = self.width() as i32;
        let height = self.height() as i32;
        self.edit("paste", move |session| {
            let layer = session.active_layer;
            let w = session.width() as usize;
            for cy in 0..clip.height {
                for cx in 0..clip.width {
                    let value = clip.pixels[(cy * clip.width + cx) as usize];
                    if value == TRANSPARENT {
                        continue;
                    }
                    let dx = x + cx as i32;
                    let dy = y + cy as i32;
                    if dx < 0 || dy < 0 || dx >= width || dy >= height {
                        continue;
                    }
                    let (ux, uy) = (dx as u32, dy as u32);
                    session.frames[frame][layer][uy as usize * w + ux as usize] = value;
                }
            }
            Ok(())
        })
    }

    pub fn paste_to_active_frame(&mut self, x: i32, y: i32) -> Result<(), EngineError> {
        let frame = self.active_frame;
        self.paste_to_frame(frame, x, y)
    }
}
