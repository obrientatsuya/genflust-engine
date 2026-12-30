# Design System - Genflust Scriptorium

<!-- impeccable:design-schema 1 -->

Direction: **SCRIPTORIUM** (a medieval scriptorium rebuilt as a monochrome
terminal). Mode: Operate (desktop tools for a game developer and an AI agent
sharing one project). Replaces the 2026-12-19 Exposure Sheet pass.

## Visual World

Black shell, vellum paper, grey hairlines, ASCII ornament and RPG Awesome
glyphs. Every interface token is **achromatic** (R == G == B): the programme
bar and rails are pure black with white ink, the work surface is white vellum
with black ink, and semantic states are ink foregrounds over grey tints.
Colour is reserved for **game content only**: the game framebuffer, sprite
pixels, VFX preview and the artist's palette swatches. No gradients, glass,
neon, serif, rounded corners, pill tags or decorative colour in chrome.

The world lends four things and only these (impeccable Operate): type
(monospace voice + Bahnschrift caps), palette (achromatic ramp), density
(1px hairlines, 0px corners, ASCII rules) and one signature move: **the ASCII
cartouche + medieval glyphs on bars, rails and rules**. Layout, navigation and
controls stay standard tool controls.

## Tokens

Source of truth: `crates/editor-gpui/src/design_tokens.rs` (pure module,
compiled without `gpui`; `design.rs` re-exports every name). Headless
32-colour palette: `crates/live/src/palette.rs` (same roles, fixed indices
0..31, achromatic). Every pair in `REQUIRED_PAIRS` is verified >= 4.5:1
(>= 5.5:1 for `INK_TEXT` on `INK`) by `crates/editor-gpui/tests/ui_tokens.rs`.

### Black shell

| Token | Hex | Job |
|---|---|---|
| `INK` | `#000000` | Top programme bar |
| `INK_DEEP` | `#000000` | Stage mat, darker controls, game surround |
| `INK_RAIL` | `#0D0D0D` | Left rail surfaces |
| `INK_HOVER` | `#1F1F1F` | Hover wash on rails |
| `INK_LINE` | `#2A2A2A` | Hairlines on ink |
| `INK_TEXT` | `#FFFFFF` | Primary text on ink (>= 5.5:1) |
| `INK_MUTED` | `#C4C4C4` | Secondary text on ink |
| `INK_FAINT` | `#9E9E9E` | Meta text on ink |

### Vellum work surfaces

| Token | Hex | Job |
|---|---|---|
| `BG` | `#FFFFFF` | Work ground (paper) |
| `PANEL` | `#FFFFFF` | Panels, cells, inspector, feed |
| `SURFACE` | `#F2F2F2` | Inputs, quiet controls |
| `ELEVATED` | `#E6E6E6` | Selected rows, neutral stamp |
| `HOVER` | `#EDEDED` | Hover wash on paper |
| `BORDER` | `#BDBDBD` | Hairline on paper (never text) |
| `BORDER_STRONG` | `#4D4D4D` | Input/canvas outline (>= 3:1) |

Ink: `TEXT` `#000000`, `TEXT_MUTED` `#3D3D3D`, `TEXT_FAINT` `#595959` (all
>= 4.5:1 on `BG`, `PANEL` and `SURFACE`).

### Action and state tones

| Role | Ink | Tint |
|---|---|---|
| Primary action (`ACCENT`) | `#000000` (`ACCENT_HOVER` `#1F1F1F`, `ACCENT_TEXT` `#FFFFFF`) | inverted ink block on paper |
| Shell highlight (`GOLD`) | `#FFFFFF` (`GOLD_HOVER` `#E6E6E6`, `GOLD_TEXT` `#000000`) | inverted white block on ink |
| Stage marker (`MARKER`) | `#FFFFFF` | brackets/click ring on the black stage |
| Ok | `#000000` | `OK_BG` `#E6E6E6` |
| Error | `#000000` | `ERR_BG` `#D6D6D6` |
| Warn | `#000000` | `WARN_BG` `#BDBDBD` |
| Info / New | `#FFFFFF` | `INFO_BG` `#4D4D4D` |
| Change | `#000000` | `CHANGE_BG` `#D9D9D9` |

Layout constants are unchanged: `SIDEBAR_W` 212, `INSPECTOR_W` 286,
`WINDOW_W` 1280, `WINDOW_H` 760 (clamped by `fitted_bounds`).

## Typography

- **Voice:** monospace (Consolas on Windows, Menlo on macOS, DejaVu Sans Mono
  on Linux) via `font_mono()`; `font_ui()` now returns the same stack so body
  text, labels, data and ASCII art share the scriptorium voice.
- **Caps:** Bahnschrift / Avenir Next Condensed / DejaVu Sans via
  `font_display()` only for brand crumbs, section titles and short caps.
- **Icons:** RPG Awesome, family `rpg-awesome` (the TTF nameID 1; the CSS alias `RPGAwesome` does not exist inside the font) via `font_icon()`, never a Unicode glyph or emoji. `tests/ui_icons.rs` parses the TTF name table and fails if `ICON_FONT_FAMILY` drifts.

## ASCII art

Register in `crates/editor-gpui/src/design_ascii.rs`, 7-bit printable only,
no trailing spaces, bounded by the contract: `BRAND_CARTOUCHE` (programme
bar, `+--[ GENFLUST ]--+`), `WORDMARK` (guide/setup banner), `RULE_LIGHT` /
`RULE_HEAVY` (dividers and section rules), `EMPTY_LIVE` / `EMPTY_SPRITE` /
`EMPTY_VFX` / `EMPTY_SCENE` (empty states), `STAGE_CORNER` (`+` crop mark on
stage headers), `KEY_BRACKET_L` / `KEY_BRACKET_R` (`[` `]` keycaps).
`design::ascii_art` renders a block line by line in the mono voice. ASCII
never covers the game framebuffer or canvas pixels.

## Brand icon and window titles

- The window/exe icon is the owner-provided `icone_ascii.ico` (`crates/editor-gpui/assets/brand/`, 45,512 bytes,
  sha256 `2f1dc3c5...d35a1`): embedded by `design_brand.rs`, materialised once in `%TEMP%`, applied to every
  GPUI window with `WM_SETICON` (big and small) on Windows, and embedded into `engine.exe` as a Windows
  resource via `crates/app/icon.rc` + `build.rs` (`embed-resource`). Other platforms: no-op (GPUI 0.2.2 has no
  window icon API). Best-effort cosmetic; never blocks the window.
- Native window titles: `Genflust: Live View`, `Genflust: Sprite editor`, `Genflust: VFX editor`,
  `Genflust: Scene editor` (`TitlebarOptions.title`).

## Icons and license

- Pack: **RPG Awesome 0.0.2** (Daniela Howe, Ivan Montiel), embedded with
  `include_bytes!` from `crates/editor-gpui/assets/fonts/rpgawesome-webfont.ttf`
  (148988 bytes, sha256
  `0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a`).
- Registration: `cx.text_system().add_fonts(vec![Cow::Borrowed(ICON_FONT_BYTES)])`
  before opening any window in `window.rs` and `live_open.rs`; failure is an
  explicit `E150` error, never a silent fallback.
- Map: `rpg-awesome-map.tsv` (496 lines `name<TAB>U+XXXX`, generated from
  `rpg-awesome.css`) parsed at compile time by `design_icons::icon_map`.
- Curated `Icon` enum: `rune-stone`, `anvil`, `sword`, `quill-ink`, `shield`,
  `scroll-unfurled`, `book`, `cog`, `save`, `hourglass`, `key`, `torch`,
  `crossed-swords`, `tower`, `gem`, `lantern-flame`, `compass`, `skull`,
  `ringing-bell`, `clockwork`, `locked-fortress`, `metal-gate`.
- License: repository BSD-2-Clause (`LICENSE-rpg-awesome.md`), font SIL OFL
  1.1, CSS MIT, iconography derived from Game Icons (game-icons.net, CC BY
  3.0). Credited in `docs/licencas.md` and `assets/fonts/CREDITS.md`.

Icons appear in the programme bar, transport/actions, rail headers, empty
states and error diagnostics; every icon is paired with its action label.

## State encoding

State is never colour alone; each state emits its glyph on its tint:

| State | Glyph | fg / bg |
|---|---|---|
| OK | `[+]` | `OK` / `OK_BG` |
| Error | `[x]` | `ERR` / `ERR_BG` |
| Warn | `[!]` | `WARN` / `WARN_BG` |
| Info | `[i]` | `INFO` / `INFO_BG` |
| Change | `[~]` | `CHANGE` / `CHANGE_BG` |
| New | `[*]` | `INFO` / `INFO_BG` |
| Live | `[>]` | inverted: `ACCENT_TEXT` / `ACCENT` |
| Paused | `[||]` | `TEXT` / `SURFACE` + `BORDER_STRONG` |
| Selected row | `>` prefix + inversion | white cell with black ink on rails; black cell with white ink on paper |
| Disabled | glyph absent + `TEXT_FAINT` | no inversion |

`status_dot` is an ASCII lamp (`(*)`, `(x)`, `(!)`, `(i)`, `(~)`); `meter` is
an ASCII bar `[####------]`; timeline cells paint 5x5 pixel glyphs (`+`, `x`,
`!`, `i`, `~`) so the timeline reads without colour.

## Text-affordance rule

The owner's rule (from `docs/templates/AGENTS.game.md`) now applies to the
engine UI itself: **every text on screen fights for its existence**; a state
or action that needs a sentence first gets an affordance (shape, glyph, icon,
shortcut, inversion, position). Explanatory sentences are the last resort.

- All screen UI copy lives in `crates/editor-gpui/src/design_copy.rs`
  (`TEXTS`, built by the `copy_texts!` macro): <= 28 chars, no trailing
  period, ASCII, no `click` / `press` / `you` / `your`.
- `BANNED_COPY` lists the retired sentences; the test scans every `.rs` under
  `crates/editor-gpui/src` (except `design_copy.rs`) with token-boundary
  matching.
- `tests/ui_copy.rs` also fails on prose literals in screen modules (after
  stripping `{...}` placeholders, a whitespace literal with a 2+ letter word
  must come from `design_copy`); format skeletons, IDs/keys and single-token
  labels pass. `lib.rs`, `window.rs`, `live_open.rs` and design-system
  internals carry CLI/window errors outside the screen scanner.
- Every state tone is defined once in `design_state.rs` (`Tone` -> glyph +
  fg/bg pair); `tests/ui_state.rs` proves glyphs are unique, pairs meet AA,
  the field-origin ink reads on `SURFACE`, the selected-keyframe border reads
  on `ELEVATED`/`SURFACE`, and diagnostics/pending rows start with `[x]`/`[~]`.
- Empty states are ASCII art + one primary action (RCD "never ship a blank
  dashboard"); shortcut hints are keycap + short verb (`[Ctrl+S] Save`); the
  sprite workflow is four numbered steps `[1]..[4]` with the current step
  inverted; document state is a glyph stamp (`[+] In sync`).
- RCD attribution: Revenue Centric Design by Richard (@richardrx), distilled
  by Helio Costa.

## Layout and Surfaces

- Business layout unchanged: 1280x760 preferred, left rail 212px, right
  inspector 286px, Live View feed 284px.
- **Signature move:** programme bar = black bar with the ASCII cartouche
  `+--[ GENFLUST ]--+`, the rune-stone glyph, surface crumb, glyph transport
  buttons and the `[>] LIVE` / `[||] PAUSED` stamp. Rails carry `>` + icon +
  caps headers. Stage headers carry `+` crop marks.
- **Live View:** black programme bar, black rail, dark game stage with white
  crop marks/brackets and the coloured game intact, glyph-encoded timeline,
  vellum agent feed whose empty state is `EMPTY_LIVE` + a primary `Step`.
- **Sprite editor:** black bar, black workspace rail (`EMPTY_SPRITE` +
  `New / Import` when no assets), vellum centre with toolbar chips (icon +
  tool + keycap), four-step flow `[1] Draw [2] Frames [3] Play [4] Save`,
  vellum inspector; palette swatches stay coloured (artist content).
- **VFX editor:** black bar/rail (`EMPTY_VFX` + primary `Fire` when no
  effects), vellum centre with metric strip and dark preview stage intact,
  vellum inspector.
- **Scene editor:** black bar, black outliner rail (`>` + inversion on the
  selected row), vellum centre with dark stage (filled white cell for sprite
  entities, hollow white frame for logic entities), `EMPTY_SCENE` + one
  primary action (`Add player` / `Select first`) in the inspector.
- **Headless HUD (`engine live --out`):** same achromatic 32-index role mapping
  in `crates/live/src/palette.rs` (owned by Backend), deterministic output
  unchanged in layout.

## Motion

Quiet by default and colour-free: hover washes, canvas/game updates, the
Live View click ring (white `MARKER`) and entity brackets. `--calm` shortens
click ring life and removes non-essential headless motion. No pulsing chrome.

## Accessibility

- Contrast: every `REQUIRED_PAIRS` entry >= 4.5:1 (`INK_TEXT` on `INK` >=
  5.5:1, outlines/markers >= 3:1) verified by `tests/ui_tokens.rs`.
- State never colour alone: glyph stamps, text lamps, ASCII meters, shape
  differences on the stage and `>` prefix + inversion on selection.
- Every icon action keeps its text label; keyboard shortcuts for tools,
  history, save, fire/step and Live View transport are unchanged.

## Evidence

- Contract tests: `crates/editor-gpui/tests/ui_{tokens,ascii,icons,copy,state}.rs`
  (run with `cargo test -p editor-gpui`, no GPUI needed). The icon test also
  parses the TTF `cmap` and proves every mapped glyph exists in the font.
- Implementation: `crates/editor-gpui/src/{design_tokens,design_ascii,
  design_icons,design_copy,design_state,design,design_cells,design_shell,design_widgets,
  window,live_open,live_*,sprite_*,vfx_*,scene_*,inspector,edit_*,view}.rs`.
- Evidence log: `evidence/frontend-ui-scriptorium.md` (RED, GREEN, REFACTOR,
  gates, limitations). Visual check of the four windows is local (GPUI has no
  headless screenshot): `cargo run -p app --features editor -- live --window`,
  `edit sprite tiles`, `edit vfx explosion`, `edit scene level1`.
