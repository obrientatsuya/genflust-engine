# Contributing to Genflust Engine

Human and agent contributors follow the same contract: small text-first changes
verified by commands. Read [AGENTS.md](AGENTS.md) (engineering rules) and
[docs/visao.md](docs/visao.md) (source of truth for contracts) before changing
code, and use [docs/README.md](docs/README.md) to find the rest of the docs.

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md). Report
security issues privately as described in [SECURITY.md](SECURITY.md).

## Workflow

1. Open or pick an issue describing the behavior to change and its verifiable
   acceptance (a command, `--expect` expression or test).
2. Write the failing test first (TDD is a rule, not a phase).
3. Implement the smallest change that makes it pass, then refactor.
4. Run the required checks below and open a pull request. CI is the arbiter:
   Linux, Windows and the Fedora container must be green before merge.

Branches: `eng/<topic>` for engine work, `docs/<topic>` for documentation.
Commits are small and imperative ("Add …", "Fix …", "Docs: …"); mention the
issue when there is one. Pull requests are merged with a merge commit so the
phase history stays readable.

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
Optional feature checks that CI also runs:

```bash
cargo test -p app --features net --test phase12_net --test phase12_state
cargo test -p math --features q32 --test backends
cargo test --manifest-path studies/wasm-host/Cargo.toml --locked
```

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

Use the issue templates (bug report / feature request). A bug report includes:
engine version (`Cargo.toml` or the release tag), OS/architecture, minimal
project or scene snippet, exact command, observed vs expected output, and a
deterministic replay (`engine run --frames N --record --out out/input.toon` +
`engine replay`) when possible. See [docs/triagem.md](docs/triagem.md).

## Release and compatibility

Pre-1.0 the public API follows minor-version compatibility: breaking a contract
requires a minor bump and a migration note ([docs/versoes.md](docs/versoes.md)).
See [docs/release.md](docs/release.md) for the release checklist and
[docs/fase10.md](docs/fase10.md) for phase 10 distribution evidence.

Releases are GitHub Releases tagged `vMAJOR.MINOR.PATCH` on `main`; the notes
mirror [CHANGELOG.md](CHANGELOG.md). Historical milestones from before 0.1.0
are tagged `fase-N` at the commit where that phase landed on `main`.
