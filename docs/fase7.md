# Fase 7 — Editor de pixel art (em andamento)

Status: **ENG-07-01 concluída em 2026-12-14**. Demais tasks da fase (canvas,
ferramentas, camadas, timeline, paleta, metadados, histórico) seguem abertas.

## ENG-07-01 — Shell opcional do editor e toolkit (GPUI)

| Subtask | Entrega | Evidência |
|---|---|---|
| S01 Validar toolkit | **GPUI 0.2.2** fixado no workspace/`Cargo.lock` (Apache-2.0). `0.3.0` foi descartado por usar `trim_prefix_suffix`/`drop_guard` ainda instáveis no toolchain fixo `rust 1.99.1`; `0.2.2` compila. GPUI fica atrás de `editor-gpui/gpui` e da feature `editor` do `app`; build padrão não inclui GPUI | `docs/adr/0008-editor-gpui.md`, `Cargo.toml`, `cargo check -p editor-gpui`, `cargo check -p app --features editor`, `cargo tree -p app` (sem gpui) |
| S02 Shell e painéis | crate `editor-core` puro: `Workspace` (arquivos/sprites/cenas/controladores/systems), `SpriteDocument` (PNG + sidecar TOML + paleta + revisão), `ShellState` com `Panel::{Workspace,Asset,Commands}` e `ShellAction::{Refresh,ReloadAsset,Check}`; `editor-gpui` renderiza painel Workspace clicável, painel Asset com preview indexado/metadados e barra de comandos/diagnósticos | `crates/editor-core/src/{workspace,document,shell}.rs`, `crates/editor-gpui/src/view.rs`, `crates/editor-core/tests/shell.rs` (3/3), `crates/editor-gpui` (`open_state_reports_missing_project_before_ui`) |
| S03 `engine edit sprite` | `engine edit sprite <nome>` existe no CLI; sem feature `editor` responde **E150** com fix (`--features editor`); com feature valida projeto, nome, PNG, sidecar e referência antes de abrir a janela (**E151** para asset ausente/referência inválida, **E148** sidecar inválido); `engine edit vfx` responde E150 (fase 8) | `crates/app/src/edit_cmd.rs`, `crates/app/tests/phase7.rs` (2/2 default + 2/2 feature), `editor-core` testes de diagnóstico |
| S04 Isolar feature | `app` sem `editor` não depende de `editor-gpui`/GPUI; `editor-gpui` default compila só o validador `open_state` (GPUI só com feature `gpui`); `app --features editor` liga `editor-gpui/gpui` e o binário `engine` ganha o comando real. Nenhum módulo de jogo/simulação muda | `crates/app/Cargo.toml`, `crates/editor-gpui/Cargo.toml`, `cargo tree -p app`, `cargo tree -p app --features editor` |

## Fora do escopo desta task (próximas)

- Canvas pixel-perfect/zoom/grid/atalhos (ENG-07-02), ferramentas de pintura
  (ENG-07-03/04/05), camadas/animação/paleta/metadados (ENG-07-06..09),
  tileset (ENG-07-10) e histórico/salvamento atômico/conflito (ENG-07-11).
- O shell atual já exibe o documento e o preview indexado, mas ainda não
  altera pixels nem salva; isso começa no canvas/ferramentas.
- Validação gráfica da janela GPUI foi feita por compilação/feature e pelos
  testes de estado antes da janela; não há teste de render visual em display
  no CI headless.

## Roteiro reproduzível

```bash
cargo test -p editor-core -p editor-gpui
cargo test -p app --test phase7
cargo test -p app --features editor --test phase7
cargo check -p app --features editor
cargo tree -p app -e normal
cargo tree -p app --features editor -e normal
cargo xtask arch-check
cargo xtask token-budget
```

Smoke CLI (raiz de um projeto com `assets/player.png`):

```bash
engine edit sprite player            # build padrão: E150 com fix
cargo run -p app --features editor -- edit sprite player
cargo run -p app --features editor -- edit sprite inexistente # E151 antes da janela
```
