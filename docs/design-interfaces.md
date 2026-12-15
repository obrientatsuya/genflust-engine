# Interface design system — UI/UX Pro Max + Linear/Zed

This document records the second-pass redesign of every Genflust interface.
The design system was generated with **UI/UX Pro Max**
(`npm install -g ui-ux-pro-max-cli`, package `ui-ux-pro-max-cli@2.15.0`) and
implemented directly in Rust/GPUI and in the headless Live View renderer.
All interface copy — GPUI editors, Live View HUD/panels/timeline, VFX/Record/
Edit CLI messages and diagnostics — is standardized in **English**.

## 1. Skill queries and design decisions

The bundled skill search script was queried with `--design-system` and focused
domain searches (Python from the local `uv` toolchain; no project files were
modified by the CLI itself):

| Query | Result used |
|---|---|
| `"game development editor live dashboard dark" --design-system -p "Genflust Studio" --variance 8 --motion 8 --density 7` | **Real-Time / Operations** pattern: dark neutral surfaces, status colours (green/amber/red), data-dense but scannable, live telemetry only when backed by a current source, pause/visibility controls, static/reduced-motion fallback. |
| `--domain product "real-time monitoring dashboard live events stream"` | Real-Time Monitoring + Timeline, status green + incident red + amber maintenance, dark neutral background. |
| `--domain style "dark neon glassmorphism vibrant creative tool"` | Glassmorphism depth: layered translucent-looking surfaces, 1px light borders, subtle top highlights, vibrant background, clear z-depth. |
| `--domain color "gaming developer tool dark vibrant"` | Blend of **Developer Tool / IDE** (code dark + run green) and **Gaming** (neon purple + rose action) around a deep-space base. |
| `--domain chart "real-time event timeline KPI dashboard"` | Streaming pulse/ticker + compact bullet KPI tiles: current value and status text always visible; colour is supplementary to labels; pause/calm is explicit. |
| `--domain ux "live activity pulse feedback reduced motion"` | Respect reduced motion (`--calm` = ≤160 ms, no shake), animate/pulse only key elements, announce contextual live status rather than raw numbers, keep accessible contrast. |

**Retained ergonomics:** Linear (dense dark chrome, lists, badges, one
contrasted primary CTA, `Ctrl+K` command palette) and Zed (preview workbench,
compact property rails, utility panels, focused content). The visual direction
is intentionally more energetic than the previous pass: neon rails, violet/
pink/cyan accents, gradient headers, live status pills, equalizer/pulse bars
and a broadcast-style HUD for Live View.

## 2. Shared GPUI design system

Source: `crates/editor-gpui/src/design.rs` (single source for every editor
surface; no screen invents its own palette or component).

- **Surfaces:** `BG #07080D`, `PANEL #0C0F17`, `SURFACE #121722`,
  `ELEVATED #1B2233`, `HOVER #232C42`, `BORDER #222A3D`,
  `BORDER_STRONG #35415C`.
- **Type:** `TEXT #F5F7FF`, `TEXT_MUTED #A8B1C8`, `TEXT_FAINT #707B96`.
- **Neon semantics:** primary `ACCENT #7C5CFF` / hover `#927AFF`, pink
  `#FF4ECD`, cyan `#2DE2E6`, lime `#B6FF3B`, emerald `OK #2EE6A6`, rose
  `ERR #FF4D6D`, amber `WARN #FFC857`, sky `INFO #4CC9F0`, violet
  `PURPLE #A78BFA`.
- **Components:** `button` (`Primary`/`Secondary`/`Ghost`, hover feedback,
  single primary action per bar), `badge` (colour + text, bold pill),
  `section_header` (uppercase micro-label + meta), `panel_card`, `kpi`,
  `hero_kpi` (icon dot + label + large value + suffix), `empty_state` (icon +
  next action), `field_row`, `meter`, `divider`, `status_dot`, and
  `gradient(angle, from, to)` for header/top-rail depth.
- **Layout:** persistent top gradient rail + command bar; 228 px left rail;
  flexible center workbench (`min_w(0)` + scroll) with responsive preview;
  286 px right property rail. Zero horizontal overflow at 1536×864 /
  125% DPI; scrollable inspector keeps all controls reachable.

### Sprite editor (`sprite_chrome`, `workspace_view`, `edit_view`, `inspector`, `canvas_view`)

- Branded gradient header with breadcrumb (`GENFLUST / SPRITE STUDIO / name`),
  size/revision pills, `Commands Ctrl+K`, `Validate` secondary and `Save`
  primary.
- Left rail: Project assets, Layers (add/hide/show), Frames (step/dup/rem),
  Files, actionable empty states.
- Center: tool chips with hover states, 32-colour palette swatches, pixel-
  perfect canvas/viewport, 1x preview card, status line, footer shortcuts.
- Right rail: F-pattern summary KPIs (size, layers, frames, used colours,
  history), metadata rows, project palette grid, diagnostics card.
- All legacy Portuguese labels (`Lápis`, `Camadas`, `Salvar`, …) replaced with
  English (`Pencil`, `Layers`, `Save`, …).

### VFX editor (`vfx_view`, `vfx_chrome`, `vfx_sidebar`, `vfx_preview`, `vfx_widgets`, `vfx_inspector*`, `vfx_emitter*`)

- Header: gradient studio bar, `VFX STUDIO` breadcrumb, schema/revision pills,
  command palette, `Reload`, `Save` primary, `Force` ghost.
- Hero KPI strip: colourful `hero_kpi` cards (Duration, Particles, Emitters,
  Domain, Deps) with dot indicators and large tabular values.
- Sidebar: effect list cards with selected accent border/pink dot, composition
  plan cards with domain pills, dependency rows, diagnostics card
  (`ALL CHECKS PASSED` or issue + `fix:`).
- Live preview: runtime-identical canvas with cyber grid, origin marker,
  responsive paint scaling, `▶ Fire` primary, `+ step`, `Reset`, `Loop`,
  domain/seed pills, `● LIVE` indicator, at-a-glance card with particle meter
  and limit/dropped/sound rows, deterministic filmstrip cards with tick labels.
- Inspector: emitter cards with grouped shape/count/emission/limits chips and
  visible numeric summaries, life-curve canvas with cyan/violet curve + pink
  keys and per-key rows (select + t−/t+/v−/v+/rm on their own line), palette-
  only gradient swatches, screen effect/tween/sound/seed sections.
- Preview opens 12 ticks into the burst so the first frame shows visible
  particle energy instead of a static origin dot.
- Every validation error/diagnostic from `editor-core`/`juice` is English with
  stable `E160`/`E161` codes and actionable fixes.

## 3. Live View — stream-ready HUD

The headless renderer (`crates/live/src/render.rs`,
`render_panels.rs`, `render_draw.rs`, `dashboard_font.rs`) was rebuilt as a
broadcast-style 640×360 HUD using a curated 32-colour palette
(`LIVE_PALETTE` in `theme.rs`: deep-space surfaces + electric violet, pink,
cyan, lime, rose, amber) exported through `save_dashboard`. The game
framebuffer is never touched (R9).

- **Top broadcast rail:** five neon gradient segments and glass header with
  logo mark, `GENFLUST / LIVE OPERATIONS HUD`, task pill, `● LIVE`/`● CALM`
  pill, `TICK`, theme, calm, sound and active-FX counters; warning count when
  the theme has fallbacks.
- **Left column:** `FOCUS NOW` hero streak card (`3X` scale-3 value, best
  streak, tests OK/FAIL, five-check momentum meter), 2×2 KPI grid
  (`CYCLES/MIN`, `TASKS DONE`, `TESTS OK`, `ERRORS`) with coloured rails and
  contextual sub-labels (`ON TRACK`, `ALL GREEN`, `NEEDS FIX`), and a task
  strip (`TASK` + value or `NO TASK SET`).
- **Center column:** `LIVE EVENT STREAM` card with gradient top rail and
  `N EVENTS` count; latest feed row highlighted in elevated glass with role
  colour bar, role glyph chip, label, category and tick; empty state
  instructs `RUN ENGINE CYCLE TO START THE STREAM`. Below: `FX` ticker with
  remaining milliseconds per active effect or `FRAME CLEAN · NO ACTIVE
  EFFECT`.
- **Right column:** `STREAM PULSE` card with observed-event counter, best
  streak/tasks summary and 14-bar neon equalizer driven deterministically by
  the event stream; `LIVE PANELS` card rendering plugin/registry panel lines;
  `SIGNAL MIX` card (OK/ERR/CHG/NEW counts) with a data-driven **next
  action** (`NEXT: FIX N ERROR(S)`, `NEXT: SET A TASK`, `NEXT: RUN ENGINE
  CHECK`, `NEXT: KEEP STREAK ALIVE`).
- **Bottom timeline:** `TIMELINE` card with event/check/total/dropped counters,
  right-aligned OK/ERR/CHG/NEW legend, baseline with tick markers and up to 48
  distributed neon bars scaled by sequence (error bars taller), empty-state
  instruction; compact fallback renderer for sub-640×360 sizes.
- **Complete font:** full A–Z, digits and punctuation/symbols (`● ▶ ◆ ✓ ! → ·`)
  in `dashboard_font.rs`, eliminating the previous `?` fallback glyphs and
  garbled labels.
- **Themes:** `default`, `neon`, `stream`/`synthwave` and `high_contrast`
  built-ins share fixed semantic colour indices; `Theme::load_report` returns
  English warnings, validates contrast against `LIVE_PALETTE`, supports
  `bitmap_5x7`/`compact_3x5` and intensity 0..3; `--calm` caps effects at
  160 ms with no shake; `--sound` chiptune stays opt-in (4 voice limit).
- **English copy:** all panels (`Task`, `Activity`), task lines, lock-screen
  diagnostics, timelapse gaps/revisions, theme errors and dashboard text are
  English.

## 4. CLI and errors

- `engine edit sprite|vfx`, `engine record`, `engine live`, `engine playtest`
  and `engine check` VFX diagnostics now emit English `code`/`msg`/`fix`
  strings with the existing stable error codes (`E150`–`E166`).
- `engine live --out out/live.png` writes the new HUD; `engine record` keeps
  deterministic GIF output and structured MP4 fallback; `engine live --theme
  stream` (or `synthwave`) selects the extra neon palette; `--calm` remains
  the reduced-motion/accessibility path.
- Error text is always paired with a concrete fix and file/line when
  available; success remains silent (R13).

## 5. Verification and limits

- `cargo test --workspace`, `cargo test -p app --test phase8`,
  `cargo test -p app --features editor --test phase8/phase7`,
  `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo xtask arch-check`, `cargo xtask token-budget` are green.
- Visual verification: real GPUI screenshots of the redesigned VFX editor and
  sprite editor were captured locally; Live View HUD PNGs are rendered
  deterministically by `crates/live/src/render_panels.rs` and asserted by
  `crates/live/tests/phase8.rs` (dimensions, theme pixel presence, empty vs
  populated difference, calm border).
- Limits: GPUI rendering has no automated display-server screenshot test in
  CI headless; typography in GPUI uses the platform system font (UI/UX Pro
  Max suggested Fira Code/Fira Sans for web; the native app keeps the system
  UI font to avoid bundling web fonts), while the headless HUD uses its own
  complete 5×7 bitmap font. Custom TOML themes are validated against the
  fixed 32-colour Live View palette.
