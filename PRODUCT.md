Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

Cross-platform native desktop (Windows and Linux) for the interactive GPUI
windows; the CLI and headless Live View dashboard run without a display. Not a
web or mobile product. (Inferred from crates/editor-gpui, crates/app, and
docs/design-interfaces.md.)

## Stack

Existing repository stack: Rust workspace (edition 2024, MSRV 1.99.1) with GPUI
0.2.2 for native editor and Live View windows, Luau scripting, TOML/PNG source
assets, and a headless CLI (`engine`). No web framework. (Confirmed by
Cargo.toml, crates/editor-gpui, crates/app.)

## Users

Primary users are two people sharing one project:

- A game developer/artist working visually in the native windows: drawing
  sprites frame by frame, tuning VFX parameters against a runtime-identical
  preview, and watching or playing a game live while inspecting entities and
  scene attributes.
- An AI coding agent working through the CLI and project files (TOML, Luau,
  PNG), whose edits and commands appear in the human's Live View without the
  agent knowing the UI exists.

Secondary user: a developer streaming or watching an agent session in Live
View to understand what changed and verify the game still runs.

## Product Purpose

Genflust Engine is a pixel-art 2D engine (Rust core + Luau scripting) that is
CLI-first and agent-first. Its three native interface surfaces make the same
project files visible and editable to a human:

- Live View (`engine live --window`): watch the real game run in real time,
  play it, inspect/edit entities and components, scrub the event timeline, and
  read the agent's activity feed.
- Sprite editor (`engine edit sprite <name>`): draw indexed pixel art on the
  same PNG+TOML contract the runtime loads.
- VFX editor (`engine edit vfx <name>`): edit TOML VFX parameters with a
  preview that matches runtime.

Success means the human can see what the agent is doing, verify the game, and
make visual fixes without leaving the engine, while the CLI remains the source
of truth. (Confirmed by docs/design-interfaces.md, docs/estado.md, README.md.)

## Positioning

Every UI surface reads and writes the same files, schema validation, and
loaders as the CLI. The interface is not a separate editor format: projects
stay small text + PNG folders, deterministic, headless-testable, and legible to
both an agent and a human. (Confirmed by AGENTS.md R14/R15 and
docs/design-interfaces.md.)

## Operating Context

- Windows and Linux desktops; typical work happens in a resizable window on a
  1366x768 to 1920x1080 display, sometimes at 125% OS scaling, alongside a
  terminal or browser.
- Live View may be running while another shell edits scene TOML, tests, or
  Luau, and while the engine hot-reloads.
- Sprite work iterates Draw -> Frames -> Play -> Save on small pixel canvases
  with a palette up to 255 colors (index 255 transparent).
- VFX work iterates emitter parameters, curves, gradient steps, and preview.
- Headless `engine live --out` produces a deterministic 640x360 PNG dashboard
  and is not the interactive window.
- UI copy is English, ASCII punctuation, with no corrupted glyphs. (Confirmed
  by docs/design-interfaces.md and tests.)

## Capabilities and Constraints

- Native GPUI shell compiled only behind the `editor` feature; runtime game
  binary stays free of GPUI. The headless HUD keeps a separate indexed
  32-color deterministic renderer.
- Shared design system lives in `crates/editor-gpui/src/design.rs` and
  `design_widgets.rs`; no screen invents its own palette.
- Sprite editor: tools (pencil, eraser, eyedropper, line, rect, ellipse,
  bucket, select, move), Aseprite-like shortcuts, undo/redo, layers, frames,
  onion skin, animations with fps/loop, play preview, palette editing,
  metadata (pivot/hitbox/sockets/slices), new/import design panel, save with
  conflict handling.
- VFX editor: emitter list, burst/continuous params, limits, curves/keyframes,
  gradient steps, screen/tween/sound/composition settings, deterministic
  preview, undo/redo, save.
- Live View: real-time nearest-neighbor game stage (never covered by chrome),
  entity list, component palette drag/drop, entity numeric fields with drag
  scrubbing, timeline scrubber with action detail, agent feed with semantic
  actions (`component add`, `attribute`, `test add`, etc.), pause/step/restart,
  keyboard play.
- Accessibility: keyboard focus and controls, text contrast, status never by
  color alone (semantic tags pair color with labels). `--calm` reduces motion
  in Live View/headless HUD.

## Brand Commitments

- Name: Genflust / Genflust Engine. Existing wordmark is plain text.
- CLI-first, agent-friendly, deterministic, minimal and quiet; no emojis,
  no decorative icon fonts, no fake telemetry, no invented metrics.
- The interface language is English; documentation in the repository is
  Portuguese/English mixed.

## Evidence on Hand

- Screens and flows are implemented in `crates/editor-gpui/src/` and described
  in `docs/design-interfaces.md`, `docs/fase7.md`, `docs/fase8.md`.
- Example projects: `examples/bomberman` (Live View + game), `examples/tileset`
  (sprite/tile assets), `examples/vfx/explosion.toml` (VFX), `examples/hello`.
- Tests: `crates/editor-core/tests/`, `crates/live/tests/`, `crates/app/tests/`,
  workspace tests; `cargo xtask arch-check` and `token-budget`.
- No formal user research, no brand style guide beyond prior design docs, no
  final art assets (placeholders are accepted by the owner).

## Product Principles

1. The game and the work stay visible: every pixel either shows the game,
   the agent's work, or a control.
2. Same files, same validation: UI actions are thin over the same core/TOML
   contracts as the CLI; never invent a parallel format.
3. The agent never needs to know the UI: file diffs, session journal, and
   explicit trace are the source of truth for Live View.
4. Precision over decoration: dense, legible, keyboard-friendly tools with
   unambiguous states and honest feedback.
5. Deterministic and headless-testable: observation never changes simulation;
   output hashes stay stable across platforms.

## Accessibility & Inclusion

- Semantic color is always paired with a text label; contrast for body text
  and controls is required.
- `--calm` must reduce or remove non-essential motion.
- Keyboard play, shortcuts, and focus handling in the editors. (Inferred from
  existing implementation and docs; no formal WCAG audit exists.)
