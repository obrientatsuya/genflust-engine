//! Renderer por software (ENGINE_VISION2 §3.1/§3.6-D): framebuffer indexado
//! 320×180, paleta → RGBA só na saída, raster determinístico sem GPU.

mod export;
mod font;
mod framebuffer;
mod palette;
mod raster;
mod renderer;
mod simd;

pub use export::{
    encode_indexed_rgba_png, frame_hash, read_rgb, write_indexed_png, write_indexed_rgba_png,
    write_png, write_rgb_png,
};
pub use font::draw_text;
pub use framebuffer::Framebuffer;
pub use palette::{MAX_PALETTE_COLORS, PALETTE_PICO8, Palette, Rgba};
pub use raster::Raster;
pub use renderer::SoftwareRenderer;
pub use simd::{indexed_rgba_bytes, simd_variant};

/// Nome histórico do dado de sprite; a definição única vive em `api`.
pub use api::Sprite as IndexedSprite;
