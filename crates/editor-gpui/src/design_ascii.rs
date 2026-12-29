//! SCRIPTORIUM ASCII art register (contracts/ui-contracts.md section 5).
//!
//! Pure 7-bit printable art used as ornament and structure in the shell,
//! empty states, rules, stage corners and keycaps. No trailing spaces; every
//! line is drawn by hand inside the contract's width/height limits.

/// Brand cartouche on the programme bar: one line, bracketed like a rubric.
pub const BRAND_CARTOUCHE: &str = "+--[ GENFLUST ]--+";

/// Banner for empty states and opening panels: block wordmark.
pub const WORDMARK: &str = r#"  ____ _____ _   _ _____ _   _ ____ _____
 / ___| ____| \ | |  ___| | | / ___|_   _|
| |  _|  _| |  \| | |_  | | | \___ \ | |
| |_| | |___| |\  |  _| | |_| |___) || |
 \____|_____|_| \_|_|    \___/|____/ |_|"#;

/// Light ASCII rule for section headers and dividers.
pub const RULE_LIGHT: &str =
    "- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -";

/// Heavy ASCII rule for major splits.
pub const RULE_HEAVY: &str =
    "=========================================================================";

/// Live View empty state: a quiet lectern window with a waiting tick mark.
pub const EMPTY_LIVE: &str = r#"   .------------------------------.
   |  >  .---------------------.  |
   |     |   . . . . . . . .   |  |
   |     |   .   LIVE FEED   . |  |
   |     |   . . . . . . . .   |  |
   |     '---------------------'  |
   '------------------------------'"#;

/// Sprite editor empty state: a pixel tile waiting to be drawn.
pub const EMPTY_SPRITE: &str = r#"   .--------.
   |  ####  |
   |  #..#  |
   |  #..#  |
   |  ####  |
   '--------'"#;

/// VFX editor empty state: a burst of sparks over a crosshair.
pub const EMPTY_VFX: &str = r#"         . * .
          \ | /
       * -- + -- *
          / | \
         ' * '"#;

/// Scene editor empty state: a lone tower on the map.
pub const EMPTY_SCENE: &str = r#"      .--------.
      |  [] [] |
      |  [] [] |
   .--'--------'--.
   |  . . . . .   |
   '--------------'"#;

/// Crop corner mark printed on the stage chrome.
pub const STAGE_CORNER: &str = "+";

/// Keycap frame halves.
pub const KEY_BRACKET_L: &str = "[";
pub const KEY_BRACKET_R: &str = "]";
