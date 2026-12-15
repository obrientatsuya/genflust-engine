//! Preview 1x e ampliado do canvas (ENG-07-02-S03): mesma paleta e índices,
//! vizinho mais próximo, sem grid/suavização no resultado.

use api::EngineError;

use crate::document::SpriteDocument;

#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    pub width: u32,
    pub height: u32,
    /// Índices da paleta, na mesma ordem do documento; nunca mistura grid.
    pub pixels: Vec<u8>,
}

/// Preview de jogo em escala real (1x), sem grid e sem suavização.
pub fn preview_1x(document: &SpriteDocument) -> Preview {
    Preview {
        width: document.width,
        height: document.height,
        pixels: document.pixels.clone(),
    }
}

/// Preview ampliado por vizinho mais próximo; cada índice da paleta é repetido
/// `zoom×zoom`; grid nunca entra no resultado.
pub fn preview_scaled(document: &SpriteDocument, zoom: u32) -> Result<Preview, EngineError> {
    let zoom = zoom.clamp(1, 64);
    let width = document.width.saturating_mul(zoom);
    let height = document.height.saturating_mul(zoom);
    if u64::from(width) * u64::from(height) > 16_000_000 {
        return Err(EngineError::new(
            "E152",
            "preview ampliado excede o limite do editor",
            "reduza o zoom ou use o preview 1x",
        ));
    }
    let mut pixels = vec![0u8; (width * height) as usize];
    for y in 0..document.height {
        for x in 0..document.width {
            let index = document
                .pixels
                .get((y * document.width + x) as usize)
                .copied()
                .unwrap_or(0);
            for dy in 0..zoom {
                let dst_y = y * zoom + dy;
                for dx in 0..zoom {
                    let dst = (dst_y * width + x * zoom + dx) as usize;
                    pixels[dst] = index;
                }
            }
        }
    }
    Ok(Preview {
        width,
        height,
        pixels,
    })
}
