//! Exposure-sheet 32-colour palette for the headless Live View HUD.
//! Index roles stay fixed so themes, plugins and tests keep the semantic
//! contract: cool cel-paper ground, ink-blue frame, signal-orange accent and
//! cool semantic tones instead of the earlier warm monochrome paper.
use gfx::{Palette, Rgba};

pub const LIVE_PALETTE: [Rgba; 32] = [
    Rgba::rgb(0xED, 0xF2, 0xF5), // 0 bg / cel paper
    Rgba::rgb(0xFF, 0xFF, 0xFF), // 1 surface / white film cell
    Rgba::rgb(0xF4, 0xF8, 0xFA), // 2 surface alt
    Rgba::rgb(0xE3, 0xEB, 0xF0), // 3 elevated
    Rgba::rgb(0xCF, 0xDB, 0xE3), // 4 hairline border
    Rgba::rgb(0x10, 0x21, 0x33), // 5 ink text
    Rgba::rgb(0x45, 0x5C, 0x70), // 6 muted text
    Rgba::rgb(0x52, 0x69, 0x7D), // 7 faint text
    Rgba::rgb(0xB0, 0x32, 0x3C), // 8 error foreground
    Rgba::rgb(0x85, 0x56, 0x00), // 9 change foreground
    Rgba::rgb(0x2A, 0x40, 0x54), // 10 body text
    Rgba::rgb(0x1F, 0x6B, 0x4A), // 11 ok foreground
    Rgba::rgb(0x1B, 0x5E, 0x9C), // 12 new/info foreground
    Rgba::rgb(0x2A, 0x40, 0x54), // 13 body alt
    Rgba::rgb(0x13, 0x2A, 0x46), // 14 frame / ink blue
    Rgba::rgb(0x0D, 0x1E, 0x33), // 15 high contrast / deep ink
    Rgba::rgb(0xE3, 0xEB, 0xF0), // 16 high contrast surface
    Rgba::rgb(0xF4, 0xF8, 0xFA), // 17
    Rgba::rgb(0xE3, 0xEB, 0xF0), // 18
    Rgba::rgb(0xDF, 0xF2, 0xE8), // 19 ok pastel bg
    Rgba::rgb(0xFB, 0xE3, 0xE6), // 20 error pastel bg
    Rgba::rgb(0xFC, 0xEF, 0xCB), // 21 change pastel bg
    Rgba::rgb(0xDD, 0xEB, 0xFA), // 22 new pastel bg
    Rgba::rgb(0x45, 0x5C, 0x70), // 23 muted high contrast
    Rgba::rgb(0xDC, 0xE5, 0xEC), // 24
    Rgba::rgb(0x9F, 0xB4, 0xC3), // 25 border strong
    Rgba::rgb(0x1F, 0x6B, 0x4A), // 26 ok
    Rgba::rgb(0x85, 0x56, 0x00), // 27 change
    Rgba::rgb(0xC8, 0x45, 0x16), // 28 accent / signal orange
    Rgba::rgb(0x45, 0x5C, 0x70), // 29 muted
    Rgba::rgb(0xB0, 0x32, 0x3C), // 30 error
    Rgba::rgb(0x1B, 0x5E, 0x9C), // 31 info
];

pub fn live_palette() -> Palette {
    Palette {
        colors: LIVE_PALETTE.to_vec(),
    }
}
