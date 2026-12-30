# Engine interface - Scriptorium workbench

Status: **redesigned and verified on 2026-12-29 (SCRIPTORIUM)**. This document
is the plan and specification for the engine interface: Live View, Sprite
editor, VFX editor and Scene editor. The current visual world is
**SCRIPTORIUM** (section 9): black shell, white vellum, ASCII art, RPG Awesome
glyphs, achromatic tokens and the text-affordance copy rule.

Implementation tokens and rules live in `DESIGN.md`; source of truth is
`crates/editor-gpui/src/design_tokens.rs`, `design_ascii.rs`, `design_icons.rs`,
`design_copy.rs`, `design_state.rs` and the GPUI wrappers `design.rs`,
`design_shell.rs`, `design_widgets.rs`, `design_cells.rs`.

> **Supersession note:** sections 1-8 are the historical record of earlier
> passes, including the 2026-12-19 **Exposure Sheet** world. Wherever they
> describe colour palettes, worlds or chrome (ink-blue shell `#132A46`,
> cel-paper `#EDF2F5`, signal-orange `#C84516`, pegbar-gold, cel-cyan), they
> are **superseded by section 9 (SCRIPTORIUM)**. Functional contracts in
> sections 3-6 (agent trace, Bomberman acceptance, verification limits, DPI
> fixes) remain valid; the visual language is defined only by section 9 and
> `DESIGN.md`.

## 1. What the engine interface is for

Genflust is used by an agent through the CLI *and* watched/used by a human.
The interface has three surfaces and one shared design system:

| Surface | Command | Purpose |
|---|---|---|
| **Live View** | `engine live --window` | Streamable, interactive workbench: watch the game run in real time while the agent works, play the game yourself, inspect/edit the scene, drag components, replay/step/restart, and read the agent activity feed. |
| **Sprite editor** | `engine edit sprite <name>` | Draw pixel art on the same PNG+TOML contract as the runtime. |
| **VFX editor** | `engine edit vfx <name>` | Edit TOML VFX parameters with a runtime-identical preview. |
| **Scene editor** | `engine edit scene <name>` | Edit scene TOML on the same schema/loader as the CLI: outliner, stage markers, component/relation/message inspector and pending diff. |

`engine live` without `--window` stays headless (deterministic summary,
`--out` PNG dashboard, `out/live-session.json`) so CLI/agent flows and tests
never depend on a display. `engine live --window` requires `--features editor`
and opens the GPUI Live View window. The scene editor uses the same shared shell
(section 9: black programme bar, black outliner rail, vellum inspector and
pending-changes panel) and keeps every edit in `SceneDoc` until an explicit
Ctrl+S/save; it requires `--features editor` (E150) and validates the scene
before the window opens (E153).

### What Live View is today (before this change)

`engine live` only rendered a static 640x360 neon HUD PNG summarizing events
from a short headless run. It did not show the game, could not be clicked or
dragged, did not run in real time, and could not see what the agent was doing
across CLI invocations. That was a report card, not Live View.

### What Live View must be

- **The game, always visible and real-time:** the 320x180 framebuffer rendered
  nearest-neighbour in the center, never covered by HUD chrome.
- **Watchable:** a quiet, readable editorial layout where the agent's current
  action is the visual focus and the feed is chronological, specific and
  low-noise. Each action has a plain verb, target and detail
  (`component add` / `enemy1` / `collider 12x12`, `attribute` / `enemy1.speed`
  / `1 -> 2`, `test add` / `tests/speed.luau`, `replay` / `inputs.toon`,
  `window click` / `game (83, 114)`).
- **Agent-aware:** automatic instrumentation of engine work (file diffs,
  `out/session.jsonl`, explicit `out/live-events.jsonl` trace) plus visual
  markers (selection brackets around the entity, click ring on the game,
  active-window chip). The agent never needs to know the UI; files and CLI
  journal are the source of truth.
- **Usable by a human:** click an entity in the list or game to select it;
  play the game with the keyboard; pause/step/restart; scrub/click the event
  timeline; drag entity numeric attributes to change them; drag a component
  chip from the palette onto an entity to add it (written back to the same
  scene TOML and validated by the same loader); add/remove props. Edits are
  persisted and the live project reloads. Hover/selection states are subtle
  and immediate (game-dev juiciness without noise).
- **Minimal:** no dashboard KPIs, no decorative gradients/glass/neon, no
  redundant cards. Every pixel either shows the game, the agent's work, or a
  control.

### Live View layout

```
+------------------------------------------------------------------------------+
| Genflust / bomberman                   engine live --window   Pause Step etc. |
+------------------+-----------------------------------------+-----------------+
| SCENE            |                                         | AGENT           |
| level1.toml      |            GAME (320x180, fit)          | now: ...        |
| > player         |      selection brackets / click ring    | time  action    |
|   enemy1         |                                         | ... feed ...    |
|   ...            |  [Pause] [Step] [Restart]  tick 480 60Hz| ----------------|
| COMPONENTS       |  ====== timeline scrubber ======        | SELECTED player |
| [transform] etc  |  selected event detail line             | transform x 83  |
| drag onto entity |                                         | props gx 2      |
+------------------+-----------------------------------------+-----------------+
```

## 2. Visual language (Exposure Sheet, 2026-12-19; superseded by section 9)

> Historical: the palette, chrome and radii below were replaced by the
> achromatic SCRIPTORIUM tokens, ASCII rules and glyph states of section 9.

Single source for every editor and Live View surface: `design.rs` (tokens and
`button`, `keycap`), `design_shell.rs` (`app_bar`, `footer_bar`, `rail_panel`,
`rail_header`, `brand_mark`, `keycap_dark`) and `design_widgets.rs` (`tag`,
`badge`, `section_header`, `panel_card`, `metric_strip`/`metric_cell`,
`field_row`, `meter`, `divider`, `status_dot`). No screen invents its own
palette; full token table lives in `DESIGN.md`.

- **Shell:** ink-blue top bar (`#132A46`) with registration-mark logo
  (outlined square + solid centre), `GENFLUST` DIN-style wordmark, surface and
  project crumb, monospaced resolution/revision/schema meta, and right-aligned
  controls. Primary bar action is pegbar gold (`#F5B942`) with ink text;
  secondary bar actions are outlined on ink. Left rails are ink blue
  (`#183252`) with pale labels, gold section squares, gold-bordered selected
  rows and monospaced meta; right inspectors and the Live View feed are white
  film cells. Footer is a quiet light bar with a square status lamp plus text
  and physical keycaps.
- **Work ground:** cool cel paper (`#EDF2F5`), white panels (`#FFFFFF`) with
  1px cool hairlines (`#CFDBE3`), 4-6px radii, no gradients, no glass, no
  serif display, no heavy shadows and no pill-shaped tags.
- **Ink and tones:** graphite ink `#102133`, muted `#455C70`, faint `#52697D`.
  Signal orange (`#C84516`) marks primary actions, active tools, active frame
  cells and selected timeline cells. Semantic states use cool tinted stamps
  with matching ink and hairline border: ok `#1F6B4A` on `#DFF2E8`, error
  `#B0323C` on `#FBE3E6`, change/warn `#855600` on `#FCEFCB`, new/info
  `#1B5E9C` on `#DDEBFA`. Status is never color alone; every stamp carries a
  word (`LIVE`, `PAUSED`, `OK`, `ERROR`, verb labels). Cel cyan (`#66D9F2`)
  is reserved for entity brackets and click rings over the dark stage.
- **Typography:** Bahnschrift / Avenir Next Condensed / DejaVu Sans
  (`font_display`) for brand, surface labels, stamps, buttons and metric
  values; platform system UI for body and controls; Consolas / Menlo /
  DejaVu Sans Mono (`font_mono`) only for real technical data: ticks, frame
  holds, revisions, coordinates, paths and values.
- **Signature frame rail:** Live View's timeline is an exposure-sheet ruler
  (12px ticks, 48px major ticks) with tone-stamped event cells, matching tick
  stamps and an orange-framed selected cell; the VFX header is one white
  metric strip divided by hairlines; sprite frame thumbnails are numbered
  cells with an orange active border; the Live View stage sits on a deep-ink
  mat with registration crop marks around the nearest-neighbour game frame.
- **Copy and controls:** English UI copy with ASCII punctuation (`|`, `->`,
  `x`), plain labels, no icon fonts or emoji. Buttons are 26px high, 4px
  radius, consistent kinds: Primary (signal orange), Secondary (bordered
  white), Ghost (quiet), OnDark (outlined on ink), OnDarkPrimary (gold).

### Sprite editor (`engine edit sprite`)

Ink-blue programme bar with `New / Import`, `Guide`, `Commands` + `Ctrl K`,
`Validate`, `Save`; the command ribbon opens directly under the bar. Left
ink-blue rail holds Assets, Layers and Files with numbered cells and compact
Show/Hide and `+ layer` controls. The cel-paper center has a compact title
block (name, layers/frames/project meta, relative asset path) and one white
card with the tool strip (orange active tool, current colour swatch) and a
640x320 canvas viewport with the inline `1x` preview beside the status line.
The white inspector scrolls workflow hint, Frames/animations, Palette, Sprite
metadata and Diagnostics as a single non-shrinking sheet column.

### VFX editor (`engine edit vfx`)

Ink-blue programme bar with `Commands` + `Ctrl K`, `Reload`, `Save`; command
ribbon under the bar. Left ink-blue rail contains Effects, Composition delay
order, Dependencies and Diagnostics. Center: compact title block, a single
white metric strip (Duration, Particles, Emitters, Domain, Deps) and the
preview card with transport row (Fire primary, Step, Reset, Loop, domain and
fixed-seed stamps), dark ink preview stage with crosshair, usage/dropped
stats and deterministic filmstrip. Right white inspector scrolls emitter
cards, life-curve tabs with the folded 240x64 curve canvas and key rows,
gradient steps, screen/tween/sound sections; the canvas keeps a non-shrinking
64px height while the sheet scrolls.

### Live View (`engine live --window`)

Ink-blue programme bar carries the menu-mark, `LIVE / <project>`, LIVE/PAUSED
stamp, boxed tick readout and Pause/Step/Restart controls. Left ink-blue rail:
Scene entity index (gold selected cell, mono preset/tags), Components drag
palette (outlined chips) and Entity inspector with mono labels and compact
`- / value / +` steppers (drag the value to scrub). Center: white Stage card
(`STAGE`, resolution/nearest/click meta) over a deep-ink mat with the real
game framebuffer, cyan selection brackets and gold click ring, then the
Timeline exposure sheet (ruler, event cells, selected detail strip). Right
white rail: Agent header with event count, tinted "now" cue block, and
clickable feed rows with tone square, DIN verb, tick, target and detail.
Footer shows status and keyboard hints. Edits still write the same scene TOML
through `core::Scene` validation; observation never changes simulation.

### Shared GPUI design system

Tokens and widgets above are the only visual source. Type lives in
`design.rs`/`design_shell.rs`/`design_widgets.rs`; each surface uses standard
workbench patterns (top programme bar, left index rail, center work object,
right inspector/feed, footer status) so the world shows through palette,
type, density and the frame-rail signature, never through costume.
## 3. Agent trace contract

Two sources, both read-only for the UI:

1. **Automatic engine signals** (`app` backend):
   - `out/session.jsonl` entries (`check`, `test`, `cycle`) become
     ok/error actions with failure details and changed files.
   - Project file diffs (polling watcher) become semantic actions:
     new `tests/*.luau` → `test add`; changed test → `test change`; scene TOML
     added `[entities.components.<x>]` → `component add`; changed scalar
     `key = old` → `key = new` → `attribute change` (e.g. `speed 1 -> 2`);
     new entity → `entity add`; controller/Luau edits → `code change`.
2. **Explicit agent trace** `out/live-events.jsonl` (append-only JSONL):
   ```json
   {"kind":"select","target":"enemy1","detail":"enemy1 in scene","window":"game"}
   {"kind":"component_add","target":"enemy1","detail":"Collider 12x12"}
   {"kind":"prop_change","target":"enemy1","detail":"speed 1 -> 2"}
   {"kind":"test_add","target":"tests/speed.luau","detail":"enemy speed test"}
   {"kind":"replay","target":"inputs.toon","detail":"frame 120"}
   {"kind":"window_click","window":"game","x":83,"y":114,"detail":"clicked game"}
   ```
   Unknown fields are ignored; missing fields default safely. Tone is derived
   from kind or an explicit `tone` (`ok|error|change|new`). This is how an
   external agent reports selection, UI window clicks and replay intents that
   the engine cannot infer from files.

Live View state in the UI is pure data (`live::AgentAction`, `SceneDoc`),
unit-tested without opening a window; GPUI only paints and dispatches input.

## 4. Bomberman acceptance (final test)

Using `examples/bomberman` (copied to a scratch dir for edits):

1. `engine live --window` opens the minimalist Live View; the Bomberman grid,
   player, enemies and HUD are visible and animate at 60 Hz; keyboard input
   plays the game.
2. While the window is open, a scripted agent-like session makes real edits
   and runs real CLI commands:
   - select `enemy1`; click the game window at a grid coordinate;
   - change `enemy1.speed` from `1` to `3` in `scenes/level1.toml`;
   - add a `[entities.components.velocity]` / `collider` component by editing
     the scene;
   - add `tests/agent_speed.luau` and run `engine cycle` (journal test pass);
   - emit a `replay` action.
3. Live View shows each step in the feed (`attribute`, `component add`,
   `test add`, `test pass`, `cycle`, `window click`, `replay`), highlights
   the selected entity with brackets and click ring, keeps playing the game,
   and hot-reloads code edits.
4. Screenshots captured locally (not committed) prove the final visual state
   (Live View game + feed + selected entity, Sprite editor, VFX editor); see the
   final chat/evidence paths. The reproducible flow is:

   ```bash
   cargo build -p app --features editor
   cp -r examples/bomberman /tmp/bomberman-live   # scratch copy
   cd /tmp/bomberman-live
   engine live --window                              # interactive workbench
   # while open: edit scenes/level1.toml (speed 1 -> 3 / add collider),
   # create tests/agent_speed.luau, run "engine cycle" from a second shell;
   # append explicit select/window_click/replay lines to
   # out/live-events.jsonl to mark agent intent.
   ```

5. `cargo test --workspace`, `--features editor` phase tests, fmt, clippy,
   arch-check, token-budget and `cargo tree -p app` without GPUI stay green.

## 5. Verification & limits

- `cargo test --workspace`, `cargo test -p app --features editor --test
  phase7/phase8`, `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo xtask arch-check`, `cargo xtask token-budget`,
  `cargo tree -p app -e normal` without GPUI.
- GPUI windows have no automated display-server screenshot test in headless
  CI; they are validated by compilation, pure state tests (scene editing,
  trace parsing, feed diffs) and local screenshots with the reference
  Bomberman project.
- Live View scene editing covers the scene TOML fields/components exercised
  by the palette (transform, sprite, velocity, collider, props, controller)
  through the same `core::Scene` validation; it is not a complete scene
  designer (tilemaps/dialogs/state machines remain later phases).

## 6. Performance and DPI fixes (2026-12-15)
- GPUI `viewport_size()` is already logical: editor/Live View roots fill it directly
  (no `/ scale_factor`), and windows open at 1504x740 logical to stay above the taskbar at 125%.
- Sprite canvas paints horizontal colour runs and renders the 1x preview through a canvas;
  initial viewport is 860x400 with fit zoom (no per-pixel element tree on each mouse move).
- Live View and VFX preview use a wall-clock `StepClock` (60 Hz fixed steps, max 4 catch-up)
  so wall time drives simulation even when UI frames take longer; file polling is 200 ms and
  scene TOML is only re-read on scene actions or every ~240 ms.
- Dev builds use `[profile.dev] opt-level = 1` and `gpui opt-level = 2` so `cargo build -p app --features editor`
  is smooth without a release build; release profile remains unchanged.

## 7. Sprite workbench upgrade (2026-12-15)
- Palette: indexed palette now expands from the 32-color PICO-8 default up to 255
  colors (index 255 stays transparency); imports auto-add unseen opaque colors,
  the Palette inspector edits hex/adds colors, and Save writes `palette.txt`
  (adding `palette = "palette.txt"` to `engine.toml` when absent).
- Resolution: `engine.toml` accepts `resolution = [w, h]` (default 320x180, E026
  validation); framebuffer, screenshot/record, Live View stage and desktop window
  use it. `engine new --resolution WxH` writes it.
- New/Import panel: Name + width/height/frame steppers create blank sprites;
  PSD (8-bit merged composite raw/RLE) or PNG files are imported by path or
  drag-and-drop onto the window, optionally split horizontally into frames.
  Headless CLI mirrors it: `engine edit sprite <name> --size WxH [--frames N]`
  and `--import <file.psd|.png> [--frames N]` (editor build).
- Animation clarity: Frames section has clickable thumbnails, add/duplicate/delete,
  per-frame hold ticks, onion skin overlay drawn on canvas, runtime-timed
  Play preview, and named animations with fps/loop controls. Guide and workflow
  hint explain Draw -> Frames -> Play -> Save.

## 8. Exposure Sheet redesign (2026-12-19; superseded by section 9)

- Replaces the warm-monochrome editorial pass with the **Exposure Sheet**
  world: ink-blue programme bars and rails, cel-paper ground, white film
  cells, signal-orange action colour, pegbar-gold shell highlights, cel-cyan
  stage markers and monospaced frame metrics (`font_display` + system UI +
  `font_mono`; no serif). Tokens and rules: `DESIGN.md`, `PRODUCT.md`, and
  `.impeccable/surfaces/editor-gpui.md` (direction seed
  `8ebb7d6f8673bba0`).
- New shell widgets (`app_bar`, `footer_bar`, `rail_panel`, `rail_header`,
  `brand_mark`, `keycap_dark`, `metric_strip`/`metric_cell`) live in
  `design_shell.rs` / `design_widgets.rs`; all three surfaces rebuilt on
  them (Live View programme bar + dark stage with crop marks + exposure-sheet
  timeline + aligned agent feed; Sprite ink-blue workspace rail + compact
  title + inline 1x preview + scroll-safe inspector; VFX ink-blue rail +
  metric strip + dark preview card + scroll-safe inspector).
- Window sizing: preferred `1280x760` logical is clamped at open to the
  primary display bounds (`fitted_bounds`), fixing clipped content on
  1366x768 / 125%-scaled desktops. Canvas default viewport changed to
  `640x320` (editor-core) and the `1x` preview moved beside the status line so
  the sprite workbench fits without cropping the inspector.
- Headless HUD palette (`crates/live/src/palette.rs`) keeps the same 32
  index roles with the new cool paper / ink-blue frame / signal-orange accent
  RGB values; deterministic layout and theme contracts are unchanged.
- Visual verification (local screenshots, 2026-12-19): Bomberman Live View
  with live agent trace events (selected entity brackets, timeline cells,
  feed rows), Sprite editor `tiles`, VFX editor `explosion` with zero
  diagnostics; `phase7`, `phase7_runtime`, `phase8` app tests, editor-core
  and live suites, clippy and `arch-check` green.
## 9. Scriptorium redesign (2026-12-29)

- **Direction:** SCRIPTORIUM, a medieval scriptorium rebuilt as a monochrome
  terminal. Every interface token is achromatic (black shell `#000000`, vellum
  `#FFFFFF`/`#F2F2F2`, grey hairlines); colour stays only in content (game
  framebuffer, sprite pixels, VFX preview, artist palette swatches). Token
  table and rules: `DESIGN.md`.
- **Tokens:** `crates/editor-gpui/src/design_tokens.rs` (pure module) holds
  the contract ramp, `is_achromatic`, `contrast_ratio` and `REQUIRED_PAIRS`;
  `design.rs` re-exports the same names. No hex literal lives outside
  `design_tokens.rs`/`design_icons.rs` (test enforced).
- **ASCII art:** `design_ascii.rs` exposes `BRAND_CARTOUCHE` (`+--[
  GENFLUST ]--+`), `WORDMARK`, `RULE_LIGHT`/`RULE_HEAVY`, `EMPTY_LIVE`,
  `EMPTY_SPRITE`, `EMPTY_VFX`, `EMPTY_SCENE`, `STAGE_CORNER`,
  `KEY_BRACKET_L`/`KEY_BRACKET_R`; all 7-bit ASCII, no trailing spaces.
- **Icons:** RPG Awesome 0.0.2 TTF embedded via `include_bytes!` (sha256
  `0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a`,
  148988 bytes), CSS glyph map in `rpg-awesome-map.tsv` (496 lines), curated
  `Icon` enum of 22 glyphs. Registered with `add_fonts` before any window in
  `window.rs` and `live_open.rs`; failure returns an explicit `E150` error.
- **State by glyph:** `[+]` ok, `[x]` error, `[!]` warn, `[i]` info, `[~]`
  change, `[*]` new, `[>]` live, `[||]` paused, `>` + inversion for selected
  rows; `status_dot` is an ASCII lamp and `meter` is `[####------]`; timeline
  cells paint 5x5 pixel glyphs so state never depends on colour.
- **Copy / text-affordance:** all UI text lives in `design_copy.rs` (<= 28
  chars, ASCII, no `click`/`press`/`you`/`your`); `BANNED_COPY` is scanned
  across every `.rs` under `crates/editor-gpui/src`. Empty states are an
  `EMPTY_*` art plus one primary action; the sprite flow is four numbered
  steps `[1]..[4]` with the current step inverted; hints are keycap + short
  verb. The rule also entered `AGENTS.md`.
- **Surfaces:** the four windows keep layout, navigation, controls and
  shortcuts (Operate); only chrome changed. Live View, Sprite, VFX and Scene
  all use black bars/rails, vellum work surfaces, glyph transport buttons and
  square corners; canvas, stage and preview content stay coloured.
- **Verification:** contract suites `crates/editor-gpui/tests/ui_tokens.rs`,
  `ui_ascii.rs`, `ui_icons.rs`, `ui_copy.rs`, `ui_state.rs` run on the default build
  (`cargo test -p editor-gpui`); GPUI compile/tests with
  `cargo check -p editor-gpui --features gpui` and `cargo test -p
  editor-gpui --features gpui`; gates in `evidence/frontend-ui-scriptorium.md`.
- **Limits:** GPUI windows have no automated screenshot in headless CI; the
  four windows are verified locally by the owner (`cargo run -p app --features
  editor -- live --window`, `edit sprite tiles`, `edit vfx explosion`,
  `edit scene level1`). Headless palette in `crates/live/src/palette.rs` is
  owned by Backend.
