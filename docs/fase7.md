# Fase 7 — Editor de pixel art (em andamento)

Status: **ENG-07-01 e ENG-07-02 concluídas em 2026-12-14**. Demais tasks da fase
(ferramentas, camadas, timeline, paleta, metadados, histórico) seguem abertas.

## ENG-07-01 — Shell opcional do editor e toolkit (GPUI)

| Subtask | Entrega | Evidência |
|---|---|---|
| S01 Validar toolkit | **GPUI 0.2.2** fixado no workspace/`Cargo.lock` (Apache-2.0). `0.3.0` foi descartado por usar `trim_prefix_suffix`/`drop_guard` ainda instáveis no toolchain fixo `rust 1.99.1`; `0.2.2` compila. GPUI fica atrás de `editor-gpui/gpui` e da feature `editor` do `app`; build padrão não inclui GPUI | `docs/adr/0008-editor-gpui.md`, `Cargo.toml`, `cargo check -p editor-gpui`, `cargo check -p app --features editor`, `cargo tree -p app` (sem gpui) |
| S02 Shell e painéis | crate `editor-core` puro: `Workspace` (arquivos/sprites/cenas/controladores/systems), `SpriteDocument` (PNG + sidecar TOML + paleta + revisão), `ShellState` com `Panel::{Workspace,Asset,Commands}` e `ShellAction::{Refresh,ReloadAsset,Check}`; `editor-gpui` renderiza painel Workspace clicável, painel Asset com preview indexado/metadados e barra de comandos/diagnósticos | `crates/editor-core/src/{workspace,document,shell}.rs`, `crates/editor-gpui/src/view.rs`, `crates/editor-core/tests/shell.rs` (3/3), `crates/editor-gpui` (`open_state_reports_missing_project_before_ui`) |
| S03 `engine edit sprite` | `engine edit sprite <nome>` existe no CLI; sem feature `editor` responde **E150** com fix (`--features editor`); com feature valida projeto, nome, PNG, sidecar e referência antes de abrir a janela (**E151** para asset ausente/referência inválida, **E148** sidecar inválido); `engine edit vfx` responde E150 (fase 8) | `crates/app/src/edit_cmd.rs`, `crates/app/tests/phase7.rs` (2/2 default + 2/2 feature), `editor-core` testes de diagnóstico |
| S04 Isolar feature | `app` sem `editor` não depende de `editor-gpui`/GPUI; `editor-gpui` default compila só o validador `open_state` (GPUI só com feature `gpui`); `app --features editor` liga `editor-gpui/gpui` e o binário `engine` ganha o comando real. Nenhum módulo de jogo/simulação muda | `crates/app/Cargo.toml`, `crates/editor-gpui/Cargo.toml`, `cargo tree -p app`, `cargo tree -p app --features editor` |

## ENG-07-02 — Canvas pixel-perfect e navegação

| Subtask | Entrega | Evidência |
|---|---|---|
| S01 Zoom/pan ancorado | `CanvasState` puro: zoom 1..64, pan, `zoom_at` mantém o pixel sob o cursor, `zoom_in/out`, `center/fit/reset`; pan/zoom nunca alteram `SpriteDocument.pixels` | `crates/editor-core/src/canvas.rs`, `tests/canvas.rs::zoom_keeps_the_pixel_under_the_anchor_and_pan_never_touches_document` |
| S02 Grid/limites | `grid` é overlay de UI; `pixel_at` recorta viewport+sprite, `visible_bounds` devolve limites lógicos; preview nunca inclui grid | `canvas.rs`, `tests/canvas.rs::visible_bounds_clip_grid_and_pixels_outside_are_none` |
| S03 Preview 1x/ampliado | `preview_1x` retorna os índices originais; `preview_scaled` usa vizinho mais próximo (repetição exata), sem suavização nem cores fora da paleta; limite E152 para previews gigantes | `crates/editor-core/src/preview.rs`, `tests/canvas.rs::preview_is_1x_exact_and_scaled_without_smoothing` |
| S04 Atalhos | `CanvasKeymap` com `=`/`-`/`0`/`f`/`g`/setas, `lookup` normaliza `+`, `rebind` explícito e conflito E152; toolbar GPUI mostra e aplica os atalhos/zoom/grid/pan, roda do mouse amplia ancorada no pixel sob o cursor e botão do meio arrasta o pan | `crates/editor-core/src/keymap.rs`, `tests/canvas.rs::navigation_keymap_defaults_and_rebinding_is_explicit`, `crates/editor-gpui/src/{view,canvas_view,canvas_paint}.rs` |

## Fora do escopo desta task (próximas)

- Ferramentas de pintura
  (ENG-07-03/04/05), camadas/animação/paleta/metadados (ENG-07-06..09),
  tileset (ENG-07-10) e histórico/salvamento atômico/conflito (ENG-07-11).
- O canvas já navega (zoom real 1..64, pan, grid/limites, preview 1x), mas
  ainda não altera pixels nem salva; isso começa nas ferramentas (ENG-07-03).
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
