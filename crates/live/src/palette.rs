//! Warm monochrome 32-colour palette for the headless Live View HUD.
//! Surfaces are paper/ink; semantic pastel indices stay fixed so themes,
//! plugins and tests keep their semantic contract without neon colors.
use gfx::{Palette, Rgba};

pub const LIVE_PALETTE: [Rgba; 32] = [
    Rgba::rgb(0xF7, 0xF6, 0xF3), // 0  bg / warm bone
    Rgba::rgb(0xFF, 0xFF, 0xFF), // 1  surface / white
    Rgba::rgb(0xFB, 0xFB, 0xFA), // 2  surface alt
    Rgba::rgb(0xF1, 0xEF, 0xEA), // 3  elevated
    Rgba::rgb(0xEA, 0xEA, 0xEA), // 4  hairline border
    Rgba::rgb(0x11, 0x11, 0x11), // 5  ink text
    Rgba::rgb(0x78, 0x77, 0x74), // 6  muted text
    Rgba::rgb(0x9B, 0x98, 0x93), // 7  faint text
    Rgba::rgb(0x9F, 0x2F, 0x2D), // 8  error foreground
    Rgba::rgb(0x95, 0x64, 0x00), // 9  change foreground
    Rgba::rgb(0x2F, 0x34, 0x37), // 10 body text
    Rgba::rgb(0x34, 0x65, 0x38), // 11 ok foreground
    Rgba::rgb(0x1F, 0x6C, 0x9F), // 12 new/info foreground
    Rgba::rgb(0x2F, 0x34, 0x37), // 13 body alt
    Rgba::rgb(0x11, 0x11, 0x11), // 14 frame / ink
    Rgba::rgb(0x11, 0x11, 0x11), // 15 high contrast text
    Rgba::rgb(0xF1, 0xEF, 0xEA), // 16 high contrast surface
    Rgba::rgb(0xFB, 0xFB, 0xFA), // 17
    Rgba::rgb(0xF1, 0xEF, 0xEA), // 18
    Rgba::rgb(0xED, 0xF3, 0xEC), // 19 ok pastel bg
    Rgba::rgb(0xFD, 0xEB, 0xEC), // 20 error pastel bg
    Rgba::rgb(0xFB, 0xF3, 0xDB), // 21 change pastel bg
    Rgba::rgb(0xE1, 0xF3, 0xFE), // 22 new pastel bg
    Rgba::rgb(0x5E, 0x5B, 0x57), // 23 muted high contrast
    Rgba::rgb(0xE8, 0xE5, 0xDF), // 24
    Rgba::rgb(0xD9, 0xD6, 0xCF), // 25 border strong
    Rgba::rgb(0x34, 0x65, 0x38), // 26 ok
    Rgba::rgb(0x95, 0x64, 0x00), // 27 change
    Rgba::rgb(0x11, 0x11, 0x11), // 28 accent (ink)
    Rgba::rgb(0x78, 0x77, 0x74), // 29 muted
    Rgba::rgb(0x9F, 0x2F, 0x2D), // 30 error
    Rgba::rgb(0x1F, 0x6C, 0x9F), // 31 info
];

pub fn live_palette() -> Palette {
    Palette {
        colors: LIVE_PALETTE.to_vec(),
    }
}
