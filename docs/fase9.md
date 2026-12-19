# Phase 9 — Scene Editor + Complete MCP

Status: **completed on 2026-12-19** (ENG-09-01..ENG-09-07, #550–#584 and subtasks).

The scene editor and the MCP server share the same TOML loader, schema
registry and validation as `engine check`/`engine cycle`; no GUI is required to
create, validate, run, test or build an edited scene.

## Delivered

- **ENG-09-01 Viewport and outliner (#550, #557–560):**
  `editor_core::SceneDoc` opens (`open_rel`), creates (`create_named`),
  validates before publishing/reloading, and saves `scenes/<name>.toml` with
  the same `core::Scene` + `schema::scene_check` rules as the CLI. The outliner
  searches by key/tag/preset, exposes editor-only markers for sprite-less
  entities (spawn/logic/audio), and inserts presets from the shared catalog
  with schema-driven Transform placement. `engine edit scene <name>` validates
  before opening the window (**E150** without `--features editor`, **E153** for
  invalid/missing scene paths) and the GPUI `SceneView` provides the stage,
  selectable markers, click/drag Transform editing, outliner, search and
  insert-preset rail using the Exposure Sheet shell.
- **ENG-09-02 Schema inspector (#551, #561–564):**
  component views are generated from `SchemaRegistry` with field metadata
  (`min`/`max`/`default`/`description`/`required`) and origin tracking
  (`Explicit`, `Preset`, `SchemaDefault`); numeric controls edit and restore
  defaults, component choices show dependency reasons and add/remove helpers
  reject dependency breaks (**E013**) with cascade removal, and controller
  module/state fields expose discovered `controllers/*.luau` modules. Preset
  overrides are visible per field and materialized only when the loader needs
  them, so inspector and `check` report the same invalid data (**E039**).
- **ENG-09-03 Relations and messaging (#552, #565–568):**
  spatial relations support parent/socket/align/remove-policy editing with
  cycle and socket validation previews plus a removal-plan preview; logical
  references cover `owner`/`target`/`equipped`; declarative
  `[[entities.messages]]` routes are validated with the public
  `core::validate_message` payload contract and applied by the runtime loader;
  `locate_error`/`locate_error_for` map scene diagnostics back to causal
  entity/component/field pointers.
- **ENG-09-04 Safe apply and persist (#553, #569–572):**
  edits commit atomically on candidate clones (invalid edits never mutate the
  document) with bounded undo/redo (64), `pending_diff`, discard and batch
  preview/apply; `plan_persist`/`apply_persist` turn explicit runtime values
  into scene edits while rejecting transient handles; save is atomic, keeps a
  byte-identical no-op roundtrip and throws **E154** on external CLI/agent
  conflicts with explicit reload/overwrite policies.
- **ENG-09-05 MCP resources/prompts/discovery (#554, #573–576):**
  canonical resources are versioned (`engine://llms.txt|AGENTS.md|api?version=…&caps=…`,
  versioned plugin L0) while legacy aliases keep working; three verifiable
  workflow prompts (`new-game`, `fix-failing-test`, `add-juice`) are
  schema-checked (`validate_prompt_contract`); plugin tools/resources are
  discovered only from the active project configuration; all tools expose the
  complete annotation set (`readOnlyHint`, `destructiveHint`, `idempotentHint`,
  `openWorldHint`) plus category grouping, still within the 8-tool cap.
- **ENG-09-06 Server filters and workflows (#555, #577–580):**
  `observe`/`why` accept only allowlisted filters (`tag:`, `name:`, `id:`,
  sanitized, invalid input **E106**), `since: last` deltas and
  budget/page-aware projections; `cycle`/`eval` accept typed server-side
  `steps` (`check|test|observe|why|eval|snapshot|cancel`) with per-step
  errors, cancellation and a 16-step cap; screenshots/filmstrips return
  artifact metadata (`artifact`, `mosaic`, frame limit 16, `cursor`) and
  bounded outputs; per-client budgets, delta baselines and session identity
  (`out/mcp/<client>/session.json`) are isolated across concurrent clients.
- **ENG-09-07 Extensions and headless flow (#556, #581–584):**
  `api::EditorTool` (5 methods) is the public extension contract;
  `EditorToolHost` registers/unloads tools, exposes commands/panels/assets and
  disables a failing tool with a diagnostic while keeping other tools alive.
  `SceneDataInspector` and `examples/plugins/data_inspector/` prove a
  removable data-inspector extension (`[[live]]` panel, L0) that can be copied
  into a project, enabled, observed and removed without breaking `check`/`cycle`/`live`.
  The full flow also runs without a GUI: `SceneDoc` edits become TOML validated
  by `engine check`, exercised by `engine cycle`, and checked by the new
  headless `engine build` preflight (writes deterministic
  `out/build/manifest.toon`; **E144** on I/O failure).

## Scope decisions

- **Tilemaps, state machines and dialogs (#583):** stay out of the scene
  editor in v1. Existing tilemap data/kits remain text-driven via CLI/TOML
  until real project demand exists; additional data editors must use the
  `EditorTool`/`EditorToolHost` contract and `api::Panel`/asset selection
  instead of adding core engine code.
- **`engine build` boundary:** Phase 9 only needs a CLI-only verification
  flow, so `build` validates through the shared check core and records source
  hashes/features/scene schema as a preflight manifest. Bytecode compilation,
  `.pak` packaging, targets and reproducible release builds remain Phase 10
  (`ENG-10-01`/`ENG-10-03`).
- **GPUI scope:** the scene window is an optional `editor`-feature shell over
  `SceneDoc`; every editor operation is available through `editor-core` and
  the CLI, and `cargo tree -p app` still contains no GPUI.

## Public errors

Existing codes reused: **E013** component dependency, **E039** invalid scene
data, **E106** invalid MCP filter/client, **E144** build manifest I/O,
**E150** editor feature missing, **E151** invalid editor target/asset,
**E153** scene path/read error, **E154** external conflict.

## Phase acceptance (§9)

Visual-style `SceneDoc` edits (field update, preset insertion, reference and
message route) save to TOML, reopen through the CLI validator, and pass
`engine check`, `engine cycle` and `engine build` in a clean Bomberman copy
without a GUI; the sample data-inspector extension is added/observed/removed
without breaking any command. Evidence:
`crates/editor-core/tests/{scene_editor,scene_inspector,scene_batch,editor_tools}.rs`,
`crates/app/tests/{phase9_mcp,phase9_mcp_clients,phase9_flow}.rs` and
`crates/mcp` tests.

Verification commands:

```bash
cargo test --workspace
cargo test -p app --features editor --test phase4_check --test phase7 --test phase7_runtime --test phase8 --test phase9_mcp --test phase9_mcp_clients --test phase9_flow
cargo check -p editor-gpui --features gpui
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p editor-gpui --features gpui --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
# engine check -> engine cycle -> engine build are asserted by phase9_flow
```

Last run (2026-12-19): workspace tests green; phase 7/8/9 app tests green
(phase7 2, phase7_runtime 5, phase8 9, phase9_mcp 1, phase9_mcp_clients 2,
phase9_flow 2); `arch-check` ok (331 files); `token-budget` ok (llms 1960/3000,
cycle ok 3/10, fail 30/200, state 413/500, map 39/300, resume 82/400, error
42/150); clippy clean with and without GPUI; `cargo tree -p app` has no GPUI.
