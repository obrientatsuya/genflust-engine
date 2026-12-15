# Phase 8 — VFX Editor + Complete Live View

Status: **completed on 2026-12-15** (ENG-08-01..ENG-08-08 and subtasks).
Verifiable through Rust tests (`juice`, `editor-core`, `live`,
`editor-gpui`, `app`), CLI/TOML/PNG flows, `examples/vfx/explosion.toml`, and
the minimalist monochrome interfaces and the interactive `engine live --window` workbench.

## Delivered

- **ENG-08-01 VFX editor:** `vfx/<name>.toml` (`schema = 1`) drives runtime
  `juice.fx`, `engine check`, preview and editor; emitters
  `point|radial|cone|line|circle`, burst/continuous, loop, limits
  (`MAX_EMITTERS=4`, `MAX_COUNT=256`, `MAX_RATE=240`, `MAX_PARTICLES=512`)
  and visible cost/drop; `engine edit vfx <name>` requires `--features editor`
  (**E150**) and validates the existing file before opening the window
  (**E151**); validation/dependencies **E160/E161**; editor GPUI redesigned in
`editor-gpui` shared warm-monochrome design system.
- **ENG-08-02 Curves/keyframes/gradient:** keyframes/tangents/easings
  (`linear|in|out|inout|outback`), `size/alpha/speed` editing with clipping and
  validation; palette-only step gradient (max 8 indices 0..31); undo/redo and
  external conflict **E154**.
- **ENG-08-03 Screen/tween/sound/composition:** `shake/flash/hitstop/slow_mo`
  with presentation vs simulation domain; tween properties
  `x|y|hp|speed|scale`; sound queue into mixer when `audio` is enabled;
  delay-ordered composition plan; runtime `step_mode` reports hitstop/slowmo
  without skipping gameplay ticks.
- **ENG-08-04 Pluggable Live View:** read-only `api::Panel`/`api::Fx`
  contracts; registry + project `[[live]]` manifests (`panel|fx|theme`);
  optional invalid plugin is diagnosed/removed, mandatory fails **E162**;
  lenient TOML theme loader with legible fallback, contrast validation,
  fonts/intensity and warnings; zero subscribers when Live View is off.
- **ENG-08-05 Semantic feedback, metrics and Live View:** colour + icon
roles, effects ≤400 ms (`--calm` ≤160 ms, no shake, 1 px frame), real
metrics/streaks/tasks/errors, opt-in chiptune with 4-voice limit; **interactive
GPUI Live View** (`engine live --window`) with the real-time game, keyboard
play, pause/step/restart, click-to-select, drag numeric attributes, drag/drop
components, timeline and agent feed/trace; **headless 640×360 HUD** moved to the
same warm-monochrome palette and complete 5×7 bitmap font
(`engine live --out out/live.png`).
- **ENG-08-06 Timeline/scrub/BotTrace:** bounded timeline (256) with filter,
  pagination, zoom aggregation, evidence selection; `Scrubber` checkpoints +
  deterministic replay/hash, version mismatch **E166**; read-only `BotTrace`
  (1024 points, 16 px heatmap, deaths, hash) written to
  `out/playtest.trace.toon`.
- **ENG-08-07 Time-lapse package:** `SessionPackage` JSON
  (`out/live-session.json`) with revision hashes, ordered events/inputs,
  captures + snapshots; explicit gaps/missing artifacts; speed-scaled
  `playback_plan` preserving order and never reusing pixels from another
  revision (**E163**).
- **ENG-08-08 `engine record`:** native GIF89a/LZW deterministic encoder,
  validated limits (`frames 1..=3600`, `fps 1..=60`, `scale 1..=8`, 64M px),
  overlay/select, atomic publish and cancellation **E164**; optional MP4 via
  `ffmpeg`/`ENGINE_FFMPEG` with structured failure **E165** and `.gif`
  fallback.
- **Minimalist interface (docs/design-interfaces.md):** warm monochrome
tokens/widgets shared by sprite, VFX and Live View; flat 1px surfaces, editorial
type, English UI copy, semantic pastels only. `engine live --window` is
streamable and human-usable; `engine live` without `--window` stays headless.
Agent work is visible through session results, automatic scene/Luau/test diffs
and `out/live-events.jsonl` trace (selection, window clicks, replay).

## Public decisions

- **VFX TOML:** single data source for runtime/check/preview/editor; preview
  uses the exact runtime `Juice` engine and seed; limits expose
  `Cost::dropped`/`saturated()`; editor edits validate before mutating and
  atomically save with revision conflict **E154**.
- **Live View:** read-only event contracts; headless dashboard deterministic;
  interactive window reads the same project, edits scene TOML via
  `core::Scene` validation, and never lets observation alter simulation when
  closed. Reduced-motion `--calm`, opt-in sound, bounded feed/effects/timeline.
- **Time-lapse/record:** revision-exact captures, explicit gaps, deterministic
  GIF bytes, no partial artifacts on cancellation.
- **Errors:** `E160` invalid VFX; `E161` missing VFX dependency; `E162`
  invalid recording/Live View plugin; `E163` invalid package/time-lapse;
  `E164` cancelled recording; `E165` missing/failed MP4 codec; `E166` scrub
  version mismatch.

## Phase acceptance (§9)

Effects and visualization use reproducible data/versions: editor saves TOML
that runtime reproduces byte-for-byte in a compile-time sense (identical
particles/hash across preview and `Juice`), `engine live --sound --out` emits
summary + HUD PNG + session package + snapshot without gaps, `engine live --window`
plays the reference Bomberman while agent-like edits and `engine cycle` appear in
the feed, `engine record`
produces deterministic timed GIFs (with MP4 fallback), `examples/vfx` loads
and validates, and `crates/{editor-core,live,editor-gpui,app}` tests cover the
contracts. Verification commands:

```bash
cargo test --workspace
cargo test -p app --features editor --test phase7
cargo test -p app --features editor --test phase8
cargo test -p app --test phase8
cargo check -p app --features editor
cargo tree -p app -e normal            # no editor-core/GPUI
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
```

## Declared limits

- GPUI windows have no automated display-server screenshot test in headless
  CI; verified by compilation (`--features editor`), pure state tests (scene
  edits, trace/feed parsing) and local screenshots. The headless HUD is
  deterministic/indexed and tested by pixels/dimensions.
- `examples/vfx/explosion.toml` is a reference effect (copy into project
  `vfx/` with `features = ["juice"]`).
- Interactive Live View edits the scene recipe/attributes and component set;
  it is not a complete scene designer (tilemaps, dialogs and state machines
  remain later phases). `playback_plan` remains the time-lapse contract.
  Live View plugins are declarative manifests (loaded per project).
- MP4 depends on `ffmpeg`/`ENGINE_FFMPEG`; GIF is native and carries no audio.
- Scrub keeps bounded in-memory checkpoints (64); `live` captures the first 8
  frames; `record` limits are explicit in the record docs.
- No new Luau API (43/60 functions; `juice.fx` is unchanged).
