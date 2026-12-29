# Changelog

All notable changes to Genflust Engine are recorded here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the
project uses [Semantic Versioning](https://semver.org/). Before 1.0, a breaking change
to a public contract bumps the minor version and is recorded in
[docs/versoes.md](docs/versoes.md).

## [Unreleased]

Nothing yet.

## [0.1.0] - 2026-12-29

First consolidated public release, covering phases 1–12 on `main`. Pre-1.0: APIs and
formats can still change (see [docs/versoes.md](docs/versoes.md)).

### Added

- **Core runtime (phases 1–2):** fixed 60 Hz tick, seeded RNG, Q16.16 fixed-point math
  (`math`, `core::Fixed`), generational-identity SoA ECS, TOML scenes, Luau scripting
  with sandbox, indexed software renderer, input by tick and player, typed observation
  event bus, JSONL log, input record/replay, deterministic snapshots and golden hashes
  on Linux and Windows.
- **Reference game (phase 3):** playable Bomberman scene with controllers, queued
  messages/events, `attach`/`detach` relations, minimal physics, and the
  `test`/`cycle`/`new` commands.
- **Contracts and diagnostics (phase 4):** Rust schema as the single source for Luau
  types, docs, validation and editor fields (`engine api`), full `check` with lints,
  contract suites for boundary traits and a local session service.
- **Context economy and Live View (phase 5):** TOON output by default, `--budget`,
  `--full`, `--page`, deltas (`--since last`), `engine docs`/`examples`/`search`/
  `map`/`status`/`resume`, MCP server (`engine mcp`), headless Live View and opt-in
  telemetry.
- **Juice, kits, audio and measured performance (phase 6):** `juice` effects, in-memory
  and sink audio mixers, asset sidecars, `engine assets`/`art todo`, genre kits and
  `engine new --template`, `cargo xtask perf-budget` with committed baselines.
- **Pixel-art editor (phase 7) and VFX editor + complete Live View (phase 8):**
  GPUI editors on the same PNG+TOML contracts as the runtime, `editor-core` pure model,
  interactive `engine live --window`, GIF recording (`engine record`).
- **Scene editor and complete MCP (phase 9):** `SceneDoc`/`SceneView` with shared
  validation and atomic saves, versioned MCP resources/prompts with annotations.
- **Distribution (phase 10):** `engine build --target --profile` producing a
  deterministic `game.pak` (Luau bytecode, atlas, metadata), `pak` crate with lazy
  loading, `cargo xtask release --verify` packages with provenance and SHA-256
  checksums, runtime AVX2 dispatch with scalar baseline, optional PGO config, MIT
  license and dependency inventory.
- **Future research (phase 11):** studies for GPU backend, WASM plugins, parallel
  raster, multiple controllers, scene stack, networking, editor data and art tooling
  (ADRs 0009–0016; nothing enabled in the runtime).
- **Modular netcode and optional math (phase 12):** opt-in `net` feature with versioned
  protocol, UDP transport, STUN/ICE/TURN (subset), signed DHT and relay, snapshot
  schema 2, experiment-only Q32 math backend (ADR 0017).
- **Repository and documentation:** new English and Portuguese READMEs, documentation
  index ([docs/README.md](docs/README.md)), the specification moved to
  [docs/visao.md](docs/visao.md), `CHANGELOG.md`, `SECURITY.md`,
  `CODE_OF_CONDUCT.md`, issue/PR templates, workspace-level Cargo metadata, and
  repaired accented characters in docs and messages.

### Known limitations

- macOS is not supported; Linux and Windows x86_64 are the supported platforms.
- The scene editor and the interface are under active redesign.
- Netcode is opt-in and pre-1.0: the DHT/relay stack has local/loopback coverage and
  no real WAN deployment yet.

[Unreleased]: https://github.com/obrientatsuya/genflust-engine/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/obrientatsuya/genflust-engine/releases/tag/v0.1.0
