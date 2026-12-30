//! 32-index headless Live View palette: SCRIPTORIUM, strictly black and
//! white (every entry has R == G == B). Index roles stay fixed so themes,
//! plugins and tests keep the semantic contract: white vellum ground, black
//! ink, grey hairlines and grey tints for state backgrounds.
//! Table source: contracts/ui-contracts.md section 3.
use gfx::{Palette, Rgba};

pub const LIVE_PALETTE: [Rgba; 32] = [
    Rgba::rgb(0xFF, 0xFF, 0xFF), // 0 bg
    Rgba::rgb(0xFF, 0xFF, 0xFF), // 1 surface
    Rgba::rgb(0xF2, 0xF2, 0xF2), // 2 surface alt
    Rgba::rgb(0xE6, 0xE6, 0xE6), // 3 elevated
    Rgba::rgb(0xBD, 0xBD, 0xBD), // 4 border
    Rgba::rgb(0x00, 0x00, 0x00), // 5 text
    Rgba::rgb(0x3D, 0x3D, 0x3D), // 6 muted
    Rgba::rgb(0x59, 0x59, 0x59), // 7 faint
    Rgba::rgb(0x00, 0x00, 0x00), // 8 error foreground
    Rgba::rgb(0x4D, 0x4D, 0x4D), // 9 change foreground
    Rgba::rgb(0x00, 0x00, 0x00), // 10 body
    Rgba::rgb(0x00, 0x00, 0x00), // 11 ok foreground
    Rgba::rgb(0x3D, 0x3D, 0x3D), // 12 new/info foreground
    Rgba::rgb(0x1F, 0x1F, 0x1F), // 13 body alt
    Rgba::rgb(0x00, 0x00, 0x00), // 14 frame
    Rgba::rgb(0x00, 0x00, 0x00), // 15 deep ink
    Rgba::rgb(0xE6, 0xE6, 0xE6), // 16 high contrast surface
    Rgba::rgb(0xF2, 0xF2, 0xF2), // 17 surface alt 2
    Rgba::rgb(0xE6, 0xE6, 0xE6), // 18 surface alt 3
    Rgba::rgb(0xE6, 0xE6, 0xE6), // 19 ok background
    Rgba::rgb(0xD6, 0xD6, 0xD6), // 20 error background
    Rgba::rgb(0xD9, 0xD9, 0xD9), // 21 change background
    Rgba::rgb(0x4D, 0x4D, 0x4D), // 22 info background
    Rgba::rgb(0xC4, 0xC4, 0xC4), // 23 muted on ink
    Rgba::rgb(0xE6, 0xE6, 0xE6), // 24 surface alt 4
    Rgba::rgb(0x4D, 0x4D, 0x4D), // 25 border strong
    Rgba::rgb(0x00, 0x00, 0x00), // 26 ok foreground
    Rgba::rgb(0x4D, 0x4D, 0x4D), // 27 change foreground
    Rgba::rgb(0x00, 0x00, 0x00), // 28 accent
    Rgba::rgb(0x3D, 0x3D, 0x3D), // 29 muted alt
    Rgba::rgb(0x00, 0x00, 0x00), // 30 error foreground
    Rgba::rgb(0x3D, 0x3D, 0x3D), // 31 info foreground
];

pub fn live_palette() -> Palette {
    Palette {
        colors: LIVE_PALETTE.to_vec(),
    }
}
