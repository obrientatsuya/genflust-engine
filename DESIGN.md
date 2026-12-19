# Design System - Genflust Exposure Sheet

<!-- impeccable:design-schema 1 -->

Direction: **Exposure Sheet** (animation studio light table + dope sheet).
Mode: Operate (desktop tools for a game developer and an AI agent sharing one
project). Replaces the 2026-12-15 warm-monochrome editorial pass.

## Visual World

An animation studio's backlit light table framed by ink-blue equipment:
cool cel-paper work ground, white film cells, signal-orange active frame and
pegbar-gold highlights on the dark shell. Every surface is ruled by a
monospaced frame rail (ticks, frame counts, hold ticks, revisions, paths).
No gradients, glass, neon, serif display, heavy shadows, rounded pills or
decorative icon fonts. Color is either structural (shell/work ground) or
semantic (active cell, ok, error, change, new, selection marker).

## Tokens

Source of truth: `crates/editor-gpui/src/design.rs`. Headless 32-colour palette:
`crates/live/src/palette.rs` (same roles, fixed indices 0..31).

### Ink-blue shell

| Token | Hex | Job |
|---|---|---|
| `INK` | `#132A46` | Top programme bar |
| `INK_DEEP` | `#0D1E33` | Stage mat, darker controls, game surround |
| `INK_RAIL` | `#183252` | Left rail surfaces |
| `INK_HOVER` | `#24466C` | Selected/hover row on rails |
| `INK_LINE` | `#31557C` | Hairlines on ink surfaces |
| `INK_TEXT` | `#F2F7FB` | Primary text on ink |
| `INK_MUTED` | `#B5C8D9` | Secondary text on ink |
| `INK_FAINT` | `#93ADC3` | Meta text on ink |

### Cel-paper work surfaces

| Token | Hex | Job |
|---|---|---|
| `BG` | `#EDF2F5` | Work ground |
| `PANEL` | `#FFFFFF` | Film cells, stage card, inspector, feed |
| `SURFACE` | `#F4F8FA` | Inputs, quiet controls, command ribbon |
| `ELEVATED` | `#E3EBF0` | Selected rows, neutral stamp |
| `HOVER` | `#E0E9EF` | Hover wash |
| `BORDER` | `#CFDBE3` | Hairline borders and dividers |
| `BORDER_STRONG` | `#9FB4C3` | Input/canvas outlines |

### Ink text

`TEXT` `#102133` · `TEXT_MUTED` `#455C70` · `TEXT_FAINT` `#52697D`.
All meet >= 4.5:1 on their intended surfaces (verified).

### Action and semantic tones

| Role | Ink | Tint |
|---|---|---|
| Primary action (`ACCENT`) | `#C84516` (`ACCENT_HOVER` `#A5360F`, white text 4.86:1) | white text on orange |
| Shell highlight (`GOLD`) | `#F5B942` (`GOLD_HOVER` `#FFCE6B`, text `#132A46`) | on ink only |
| Selection/click marker | `#66D9F2` (`MARKER`) | dark stage only |
| Ok | `#1F6B4A` | `#DFF2E8` |
| Error | `#B0323C` | `#FBE3E6` |
| Change/warn | `#855600` | `#FCEFCB` |
| New/info | `#1B5E9C` | `#DDEBFA` |

Semantic states are never color alone: stamps pair the tint with a label
(`LIVE`, `PAUSED`, `OK`, `ERROR`, verbs such as `COMPONENT ADD`).

## Typography

- **Display / labels / stamps:** Bahnschrift on Windows, Avenir Next Condensed
  on macOS, DejaVu Sans on Linux (`font_display`). Bold DIN-style caps for
  brand, surface names, section labels, buttons, event verbs and metric values.
- **Body / controls:** platform system UI (`.SystemUIFont`).
- **Metrics / frame numbers / paths / code:** Consolas (Windows), Menlo (macOS),
  DejaVu Sans Mono (Linux) (`font_mono`). Monospace is reserved for real
  technical data: ticks, revisions, frame holds, coordinates, paths, values.
- No serif face anywhere in the product shell.

## Layout and Surfaces

- **Window:** preferred 1280x760 logical, clamped at open to the primary
  display bounds (`fitted_bounds`) so the layout never opens larger than the
  screen. Rails: left `212px` ink-blue (`SIDEBAR_W`), right `286px` white
  (`INSPECTOR_W`), Live View feed `284px`.
- **Signature move - frame rail:** a monospaced metric strip and exposure
  sheet timeline. Live View's timeline is a tick ruler with tone-stamped event
  cells and an orange-framed selected cell; the VFX header is a single white
  strip of hairline-divided metric cells; Sprite frame thumbnails are numbered
  cells with orange active border; the stage carries crop/registration marks.
- **Live View:** ink-blue programme bar (brand mark, `LIVE / <project>`,
  LIVE/PAUSED stamp, tick counter, transport controls) over three columns:
  ink-blue scene/component/entity rail, dark light-table game stage + exposure
  sheet timeline, white agent feed with a tinted "now" cue and aligned rows.
  Selected entity rows use a gold cell + hairline frame. Footer carries status
  and key hints.
- **Sprite editor:** ink-blue programme bar (New / Import, Guide, Commands,
  Validate, Save), ink-blue workspace rail (Assets, Layers, Files), cel-paper
  center with compact title, toolbar card (orange active tool), 640x320 canvas
  viewport with inline 1x preview, and a white scrollable inspector for
  workflow hint, Frames/animations, Palette, Sprite metadata, Diagnostics.
- **VFX editor:** ink-blue programme bar (Commands, Reload, Save), ink-blue
  left rail (Effects, Composition, Dependencies, Diagnostics), cel-paper center
  with metric strip and preview card (dark ink stage, transport row, stats,
  deterministic filmstrip), white scrollable inspector for emitters, life
  curves, gradient, screen/tween/sound.
- **Headless HUD (`engine live --out`):** same 32-colour role mapping:
  cel-paper bg, white cells, ink-blue frame, signal-orange accent, cool
  semantic tones; deterministic 640x360 / 320x180 output unchanged.

## Components

- `app_bar`, `footer_bar`, `rail_panel`, `rail_header`, `brand_mark`,
  `keycap_dark` in `design_shell.rs`.
- `button` kinds: `Primary` (signal orange), `Secondary` (bordered white),
  `Ghost` (quiet), `OnDark` (outlined on ink), `OnDarkPrimary` (pegbar gold).
  Flat, 4px radius, 26px height.
- `panel_card` (white, 1px cool hairline, 6px radius), `section_header`
  (orange square + DIN caps + mono meta), `tag`/`badge` (rectangular stamp,
  3px radius, tint + ink + hairline), `metric_strip`/`metric_cell` (one strip,
  hairline dividers), `field_row` (hairline label/value), `meter`,
  `status_dot` (square registration lamp), `divider`.
- `keycap` (light surfaces) and `keycap_dark` (shell).

## Motion

Quiet by default: hover/press washes, canvas/game updates, Live View click ring
(GOLD) and entity brackets (MARKER, cel cyan). `--calm` shortens click ring
life and removes non-essential motion in the headless HUD. No pulsing chrome.

## Accessibility

- Text contrast: body/muted/faint >= 4.5:1 on panel and work ground; shell
  text >= 5.5:1 on ink; gold on ink 8.2:1; white on signal orange 4.86:1.
- Status always paired with text (`status_dot` + message, semantic stamps).
- Keyboard shortcuts for sprite tools/history/save, VFX fire/step/history/save,
  and Live View play/pause/step; focus rings and tab-less workbenches keep
  explicit click targets.

## Evidence

- Implemented: `crates/editor-gpui/src/{design,design_shell,design_widgets,
  live_*,sprite_*,vfx_*,view,inspector,workspace_view,canvas_*}.rs`,
  `crates/live/src/palette.rs`.
- Screens validated locally at the fitted 1280x760 window (2026-12-19):
  Live View with active agent events, Sprite editor, VFX editor.
