//! ASCII do framebuffer (ENG-02-08): grade fixa 64x18, luminância média por
//! célula, caracteres estáveis. Barato em tokens e sem dependência de imagem.

use std::path::Path;

use api::EngineError;
use gfx::{Framebuffer, Palette};

use crate::Project;

const CHARS: &[u8] = b" .:-=+*#%@";
const COLS: usize = 64;

pub fn run(
    root: &Path,
    seed: u64,
    frame: Option<u64>,
    frames: u64,
    overlay: bool,
    select: Option<u64>,
) -> Result<i32, EngineError> {
    let ticks = match frame {
        Some(frame) => frame.saturating_add(1),
        None => frames.max(1),
    };
    let mut project = Project::build(root, seed)?;
    if overlay {
        project.set_overlay(select);
    }
    project.run_frames(ticks)?;
    print!("{}", render(project.framebuffer(), project.palette()));
    Ok(0)
}

/// Converte o framebuffer indexado em texto; mesmo framebuffer = mesmo texto.
pub fn render(fb: &Framebuffer, palette: &Palette) -> String {
    let rows = (COLS * fb.height / fb.width.max(1) / 2).max(1);
    let mut out = String::with_capacity((COLS + 1) * rows);
    for row in 0..rows {
        for col in 0..COLS {
            let x0 = col * fb.width / COLS;
            let x1 = ((col + 1) * fb.width / COLS).max(x0 + 1);
            let y0 = row * fb.height / rows;
            let y1 = ((row + 1) * fb.height / rows).max(y0 + 1);
            let mut sum = 0u64;
            let mut count = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    let c = palette.rgba(fb.get(x as i32, y as i32));
                    sum += (299 * c.r as u64 + 587 * c.g as u64 + 114 * c.b as u64) / 1000;
                    count += 1;
                }
            }
            let avg = sum / count.max(1);
            let index = (avg * (CHARS.len() - 1) as u64 / 255) as usize;
            out.push(CHARS[index] as char);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::render;
    use gfx::{Framebuffer, Palette};

    #[test]
    fn ascii_is_deterministic_and_sized() {
        let mut fb = Framebuffer::new();
        fb.clear(0);
        for y in 0..fb.height as i32 {
            fb.set(0, y, 7);
        }
        let palette = Palette::default();
        let text = render(&fb, &palette);
        assert_eq!(text, render(&fb, &palette));
        assert_eq!(text.lines().count(), 18);
        assert!(text.lines().all(|line| line.chars().count() == 64));
    }
}
