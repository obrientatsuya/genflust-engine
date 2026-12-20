# Contributing to Genflust Engine

Human and agent contributors follow the same contract: small text-first changes
verified by commands. Read `AGENTS.md` (engineering rules) and `ENGINE_VISION2.md`
(source of truth for contracts) before changing code.

## Setup

- Toolchain is pinned by `rust-toolchain.toml` (Rust 1.99.1 + rustfmt + clippy).
- Linux: `build-essential` (C++ compiler for vendored Luau). Windows: MSVC build
  tools. See `docs/ambiente.md`.
- Always keep LF line endings (`git config core.autocrlf false`).

## Required checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo xtask arch-check
cargo xtask token-budget
```

Feature checks:
```bash
cargo check -p app --features desktop
cargo check -p app --features editor
cargo test -p window --features desktop
cargo test -p app --test phase10_package
```

CI is the arbiter: Linux and Windows must be green. `perf-budget` is manual on
a declared self-hosted machine (`cargo xtask perf-budget --machine <name>`).

## Architecture rules (short)

- One purpose per module, files <=300 lines (`arch-check`).
- `api` has contracts only; `app` is the composition root; capabilities never
  import tools; no cycles (`arch-check`).
- Luau decides, Rust executes; gameplay messages/events are queued and delivered
  on the next tick.
- Observation (`draw`, Live View, log, MCP) never changes simulation state.
- Determinism: fixed timestep, seeded RNG, Q16.16/fixed math, stable order,
  golden hashes on Linux + Windows.
- Structured output goes through the encoder; errors have stable `code`, `file`,
  `line`, `msg`, `fix`, `docs`.
- Rust schema is the single source for Luau types, docs, validation and editor
  fields.
- New bootstrap work uses `cargo xtask release --verify`; packaged projects are
  built with `engine build` and tested from a clean directory.

## Plugins and extensions

- Prefer project plugins (`plugins/<name>/plugin.toml`) or `api::EditorTool`
  over adding core fields.
- Plugin manifests declare schema/version/API range, permissions (`fs =
  none|project`), optional/required behavior and `l0`.
- A failing optional tool disables only that tool; a required gameplay plugin
  failure pauses with a diagnostic.

## Reporting bugs

Include: engine version (`Cargo.toml`), OS/architecture, minimal project or
scene snippet, exact command, observed vs expected output, and a deterministic
replay (`engine run --frames N --record --out out/input.toon` + `engine replay`)
when possible. See `docs/triagem.md`.

## Release and compatibility

Pre-1.0 the public API follows minor-version compatibility: breaking a contract
requires a minor bump and a migration note (`docs/versoes.md`). See
`docs/release.md` for the release checklist and `docs/fase10.md` for phase 10
distribution evidence.
