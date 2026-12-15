# Engine interface — minimalist monochrome plan

Status: **implemented and verified on 2026-12-15**. This document is the plan and
specification for the engine interface: Live View, Sprite editor and VFX
editor. It replaces the previous neon/UI-UX-Pro-Max redesign. The design
protocol is **Premium Utilitarian Minimalism** (warm monochrome, editorial
typography, flat bento structure, no gradients, no neon, no heavy shadows,
color only as semantic signal).

## 1. What the engine interface is for

Genflust is used by an agent through the CLI *and* watched/used by a human.
The interface has three surfaces and one shared design system:

| Surface | Command | Purpose |
|---|---|---|
| **Live View** | `engine live --window` | Streamable, interactive workbench: watch the game run in real time while the agent works, play the game yourself, inspect/edit the scene, drag components, replay/step/restart, and read the agent activity feed. |
| **Sprite editor** | `engine edit sprite <name>` | Draw pixel art on the same PNG+TOML contract as the runtime. |
| **VFX editor** | `engine edit vfx <name>` | Edit TOML VFX parameters with a runtime-identical preview. |

`engine live` without `--window` stays headless (deterministic summary,
`--out` PNG dashboard, `out/live-session.json`) so CLI/agent flows and tests
never depend on a display. `engine live --window` requires `--features editor`
and opens the GPUI Live View window.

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

## 2. Visual language (minimalist monochrome)

Adapted from the **minimalist-ui** protocol for native GPUI:

- **Canvas:** warm bone `#F7F6F3`; primary surfaces `#FFFFFF` / `#FBFBFA`;
  structure only with 1px `#EAEAEA` borders and dividers. Cards use 8–12 px
  radius max; buttons 5 px; no gradients, no glass, no neon, no heavy shadows.
- **Ink:** primary `#111111` (never pure black for body copy is acceptable as
  `#2F3437`), secondary `#787774`, faint `#9B9893`.
- **Typography:** system UI sans for body/controls (never Inter/Roboto/Open
  Sans); monospace for metrics, ticks, paths and keystrokes (platform mono
  stack with `.SystemUIFont` fallback); bold editorial hierarchy with
  generous whitespace. No all-caps decorative noise except micro section
  labels and small status tags.
- **Color only with meaning (muted pastels, never as large backgrounds):**
  - ok/verified: bg `#EDF3EC`, text `#346538`
  - error: bg `#FDEBEC`, text `#9F2F2D`
  - change/attribute: bg `#FBF3DB`, text `#956400`
  - new/selection/replay: bg `#E1F3FE`, text `#1F6C9F`
  - Primary CTA: solid `#111111`, white text; hover `#333333`. Secondary:
    white with border; Ghost: transparent, muted text.
- **No emojis or decorative icon fonts.** Use plain labels, `+`/`-`, simple
  geometric marks (a 2px selection bar, a 1px bracket, a small dot) and
  physical keycaps (`<kbd>` style) for shortcuts.
- **Motion:** minimal; hover/press feedback on controls, selection brackets
  and click ring on the game, nothing pulsing in the chrome. `--calm` removes
  non-essential motion in the headless HUD and Live View.

### Shared GPUI design system

`crates/editor-gpui/src/design.rs` is the single source for every editor and
Live View surface: tokens above, `button` (Primary/Secondary/Ghost),
`tag`/`badge` (pastel tone + text), `section_header`, `panel` (1px border),
`keycap`, `divider`, `field_row`, `empty_state`, `meter`, `font_ui`,
`font_mono`, `font_serif`. No screen invents its own palette.

### Sprite & VFX editor cleanup

- Flat white top bar: `Genflust / Sprites / name`, metadata as quiet mono
  text, `Commands` ghost, `Validate` secondary, `Save` primary. No colored
  gradient rail, no logo tile gradient, no decorative badges.
- Workspace rail: plain lists with 2px ink selection bar and hover wash.
  Canvas centered in a single bordered white frame; toolbar above it, status
  in mono below; no nested cards.
- Inspector: plain label/value rows separated by hairlines, metadata and
  palette as compact rows, diagnostics as a small semantic tone block.
- VFX: dark charcoal preview stage only (a stage is meaningful for particle
  preview), neutral filmstrip and curve widgets, flat grouped inspector rows.
  Remove colorful hero KPI strip, neon preview grid, equalizer-style noise.
- All interface strings English, ASCII punctuation, no corrupted glyphs.

### Headless HUD (`engine live --out`)

`crates/live/src/{palette,theme,render*}.rs` moves to the same warm
monochrome palette: bone canvas, white panels, ink typography, semantic
pastes only for ok/error/change/new. Keep the 32-colour indexed output,
deterministic 640x360 and 320x180 compact fallback, and all existing contracts
(theme validation, calm, sound, metrics, timeline, session package). Remove
neon gradient rail/equalizer/hero-streak styling in favor of calm editorial
sections: header, feed, counters, timeline, panels, next action.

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