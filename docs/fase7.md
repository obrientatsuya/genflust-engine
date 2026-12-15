# Fase 7 — Editor de pixel art

Status: **concluída em 2026-12-14** (ENG-07-01..ENG-07-11 e subtarefas).
Entrega verificável em testes Rust (`editor-core`, `editor-gpui`, `app`),
feature `editor` e fluxo placeholder → arte → save → screenshot/filmstrip.

## Tasks e evidências

| Task | Entrega | Evidência |
|---|---|---|
| ENG-07-01 Shell e toolkit | GPUI `=0.2.2` atrás de `editor-gpui/gpui` + `app --features editor`; `editor-core` puro (`Workspace`, `SpriteDocument`, `ShellState`, painéis); `engine edit sprite` valida projeto/asset antes da janela (**E150** sem feature, **E151** asset/ref, **E148** sidecar); `cargo tree -p app` sem GPUI | `docs/adr/0008-editor-gpui.md`, `crates/app/src/edit_cmd.rs`, `crates/app/tests/phase7.rs`, `crates/editor-core/tests/shell.rs` |
| ENG-07-02 Canvas e navegação | `CanvasState` zoom 1..64 ancorado no cursor, pan, grid overlay, `visible_bounds`/`pixel_at` recortados, preview 1x/ampliado vizinho mais próximo sem grid, `CanvasKeymap` remapeável (conflito **E152**); UI GPUI com quads, roda/médio e atalhos | `crates/editor-core/src/{canvas,preview,keymap}.rs`, `crates/editor-core/tests/canvas.rs`, `crates/editor-gpui/src/{canvas_view,canvas_paint}.rs` |
| ENG-07-03 Lápis/borracha/conta-gotas/simetria | Lápis com Bresenham contínuo e clipping de borda/seleção; borracha grava `TRANSPARENT` (255) que vira alpha 0 no PNG e recarrega sem alterar paleta; conta-gotas pega o índice real sem criar entrada; `Symmetry` espelha em X/Y com dedup no eixo; um gesto = uma entrada de histórico | `crates/editor-core/src/{paint,pixels}.rs`, `tests/paint_tools.rs` (5), `crates/assets/src/lib.rs`, `crates/gfx/src/{export,raster}.rs` |
| ENG-07-04 Linha/retângulo/elipse/balde | Raster inteiro determinístico (linha Bresenham; retângulo/elipse contorno/preenchido normalizados para arraste invertido, 1px e degenerados); preview ao vivo sem comprometer documento; cancelar restaura bytes exatos; balde 4-vizinhos com pilha explícita, limite 16M px e clipping de seleção; gesto único, undo/redo restaura os mesmos índices | `crates/editor-core/src/{paint,pixels}.rs`, `tests/shapes.rs` (4) |
| ENG-07-05 Seleção e mover | `Selection` retangular normalizada e máscara pura (troca de ferramenta preserva até `clear_selection`); mover com preview = confirmado, borda clampa para não perder pixel e origem recebe `move_fill` (padrão transparente); cancelar/Escape e troca de frame/documento cancelam sem apagar/duplicar; copiar/colar entre frames em um comando, frames não editados intactos, paleta incompatível recusa | `crates/editor-core/src/{selection,selection_ops}.rs`, `tests/selection_move.rs` (5) |
| ENG-07-06 Camadas | Convenção pública: sidecar `[[layer]] name/visible` + PNGs `assets/layers/<sprite>/f<frame>_<layer>.png`; `<sprite>.png` é o derivado de runtime (composição; tira horizontal quando `frames > 1` + `frame_width/frame_height`); adicionar/remover/reordenar/ocultar com identidade/ordem estáveis e undo; composição visível = PNG exportado; runtime carrega só PNG+TOML, sem estrutura de UI | `crates/editor-core/src/{structure,persist}.rs`, `tests/layers_frames.rs`, `tests/palette_meta.rs`, `crates/app/tests/phase7_runtime.rs` |
| ENG-07-07 Frames/timeline/onion | Adicionar/duplicar/remover/reordenar frames mantém seleção e atualiza animações/tags/durações sem referência pendente; onion skin só em preview (não entra em composição/export); `[[timeline]]` from/to/mode validados e recusados no save se inválidos; avaliador compartilhado `assets::sample_animation(meta, anim, tick)` usado pelo editor (`preview_at_tick`) e pelo runtime (`gfx.anim`) | `crates/editor-core/src/{frames,timeline}.rs`, `crates/assets/src/animation.rs`, `tests/layers_frames.rs`, `crates/app/tests/phase7_runtime.rs::runtime_animation_uses_the_same_evaluator...` |
| ENG-07-08 Paleta/ramps/remoção | Paleta do projeto é a mesma do renderer; `edit_color`/`swap_palette` alteram definições e conservam índices; `remap_color`/`remap_indices` alteram pixels e não definições; `ChangeScope` informa cores/pixels/frames/camadas/dropped; undo restaura ambos; ramps são `[[ramp]]` textuais sem reordenar paleta; redução com índice usado sem correspondência falha **E158** até política explícita `DropMissingToTransparent`; salvar paleta exige `palette` em `engine.toml` (**E159**) e grava atômico | `crates/editor-core/src/{palette_ops,palette_remap,persist}.rs`, `tests/palette_meta.rs` (4), `crates/assets/src/meta*.rs` |
| ENG-07-09 Pivô/hitbox/sockets/slices | Edição numérica com validação de limites (**E153**) sem tocar pixels; sockets nomes únicos/finitos, remoção de socket usado em cena/controller gera diagnóstico com arquivo:linha; slices validam caixa e margens 9-slice (`left+right <= w`, `top+bottom <= h`) e fazem roundtrip TOML; sockets do sidecar são aplicados ao mundo após validação (`apply_asset_sockets`) e usados por `ent.attach` | `crates/editor-core/src/meta_edit.rs`, `tests/palette_meta.rs`, `crates/assets/src/meta_check.rs`, `crates/app/src/project_mount.rs`, `crates/script/src/bind_gfx.rs`, `tests/phase7_runtime.rs::asset_socket_metadata...` |
| ENG-07-10 Tileset/autotile | `[tileset]` no sidecar (tile_width/height/margins/spacing/first_index) com grade validada contra o PNG (**E153**, nunca referencia pixel fora); `TileMapSession` pinta/remove células em `maps/<nome>.toml`, salva atômico e valida contra tileset; autotile básico resolve máscara exata N/E/S/W (`[[autotile]] base` + `[[autotile.rules]]`), mesma vizinhança = mesma variante, regra ausente usa base e gera aviso; runtime assa via `assets::bake_tilemap` e desenha com `gfx.tilemap`; `engine check` valida mapas; exemplo `examples/tileset` cobre as 16 máscaras | `crates/assets/src/{tilemap,autotile}.rs`, `crates/editor-core/src/tileset_edit.rs`, `tests/persistence_tileset.rs`, `crates/app/src/{check,project_mount}.rs`, `crates/script/src/bind_gfx.rs`, `examples/tileset/`, `tests/phase7_runtime.rs` |
| ENG-07-11 Histórico/salvamento/conflito | `History` sem teto artificial de passos (teste 300 gestos), limite real de memória (64 MiB padrão configurável, **E157** comunica bytes usados/necessários/limite); PNG+TOML escritos em temporários e publicados com `image_hash` FNV no sidecar, par inconsistente = **E155** (teste de falha entre renames); conflito externo comparado por revisão = **E154**, `reload_external` concilia texto do agente e `ConflictPolicy::Overwrite` sobrescreve explicitamente; fluxo humano placeholder → arte → save → gameplay/screenshot/filmstrip | `crates/editor-core/src/{history,save,persist}.rs`, `tests/persistence_tileset.rs`, `tests/phase7_runtime.rs::human_flow...` |

## Decisões e convenções públicas (ENG-07-06/07/10)

- **Sidecar TOML** (mesma fonte `assets::AssetMeta` para runtime/CLI/editor):
  `frames`, `fps`, `pivot`, `hitbox`, `tags`, `[[animation]]` (`name/from/to/fps/mode = forward|ping_pong|once`),
  `[[layer]]` (`name/visible`), `[[socket]]` (`name/x/y`), `[[slice]]` (`name/x/y/w/h/margin = [left,right,top,bottom]`),
  `[[ramp]]` (`name/colors`), `[[timeline]]` (`name/from/to/mode`), `frame_durations` (ticks 60Hz),
  `frame_width`/`frame_height`, `[tileset]`, `image_hash`.
- **Camadas:** fonte editável em `assets/layers/<sprite>/f<frame>_<layer>.png` (PNG RGBA padrão,
  transparência = alpha 0); `<sprite>.png` é o derivado de runtime. Reconstruir a edição dispensa
  arquivo proprietário. Runtime não importa `editor-core`/GPUI e lê apenas `<sprite>.png` + sidecar.
- **Frames:** tira horizontal no PNG de runtime (`width * frames`) quando `frames > 1`, com
  `frame_width`/`frame_height`; `frames = 1` mantém PNG simples. O avaliador compartilhado
  `assets::sample_animation` decide o frame por tick/duras/fps/modo; `gfx.anim(name, anim, tick, x, y)`
  recorta e desenha o frame no runtime.
- **Tileset/tilemap (MVP):** `maps/<nome>.toml` com `schema = 1`, `tileset`, `width`, `height`,
  `tiles` (0 = vazia; `k >= 1` usa slot `first_index + k - 1` do recorte) e `[[autotile]]`
  (`name`, `base`, `[[autotile.rules]] neighbors = [...] tile`). Autotile é vizinhança exata de
  4 bits (north/east/south/west); regra ausente usa `base` + aviso; não há terreno multi-camada,
  variações por 8 vizinhos, WFC ou editor de mundo (fora do MVP). Exemplo executável:
  `examples/tileset` (16 regras, `engine check`/`run`).
- **Erros novos:** `E153` edição/metadado/tileset inválido, `E154` conflito externo,
  `E155` par PNG/TOML inconsistente ou camada ausente, `E156` animação inválida, `E157`
  limite de memória do histórico, `E158` redução de paleta com índice sem correspondência,
  `E159` paleta alterada sem arquivo de paleta configurado.
- **API nova (R16):** `gfx.tilemap(name, x, y)` e `gfx.anim(name, animation, tick, x, y)` (43/60
  funções). Justificativa: mapas/anim frames precisam do mesmo caminho de comando `Spr`/raster do
  jogo; sem função nova seriam necessários comandos paralelos ou draw por tile no Luau. L0
  (`llms.txt`) atualizado; `.d.luau`/docs derivam do schema (`engine api --emit`, `engine docs`).
- **Metadados no runtime:** sockets do sidecar são registrados no pai da entidade que usa o sprite
  depois da validação do sidecar; `ent.attach(..., socket)` passa a resolver o socket. Sidecar com
  metadado inválido falha no `load_sidecar` (**E148**) antes de qualquer simulação.

## Aceite da fase (§9)

**Arte humana substitui placeholder mantendo identidade do asset e gameplay.** O teste
`phase7_runtime::human_flow_draws_requested_asset_and_replaces_placeholder_without_changing_gameplay`
cria um projeto com `gfx.spr("hero", ...)` sem PNG (placeholder), desenha `hero` via
`EditSession::create_blank` + ferramenta de retângulo, salva (`assets/hero.png` + `.toml` +
camadas), confirma que `missing_assets` some no `engine check`, que o PNG do screenshot muda para o
pixel desenhado, que `filmstrip` gera o mosaico e que `engine run` continua com o mesmo nome e
código de gameplay. `examples/tileset` passa em `check`/`run`. `editor-core` cobre todas as
ferramentas/metadados/paleta/timeline/tileset/histórico em testes puros; a UI GPUI expõe toolbar de
ferramentas/cores/undo/redo/salvar, camadas, frames e pintura por arraste.

## Limites declarados

- Sem teste de render visual em display no CI headless: UI é validada por compilação
  (`--features editor`), testes de estado `editor-core`/`editor-gpui` e fluxo CLI.
- Edição de paleta persiste só quando o projeto declara `palette = ...` em `engine.toml`
  (**E159** explica a correção).
- Histórico é por documento em memória (64 MiB padrão, configurável por `set_history_limit`);
  não vai para disco.
- Tilemap/autotile é o MVP descrito acima (uma camada, regras exatas de 4 vizinhos).
- A janela GPUI cobre o fluxo de desenho/salvamento; campos numéricos avançados de metadados e
  edição de tags/ramps continuam disponíveis pela API de estado/CLI/TOML (mesmo contrato).

## Roteiro reproduzível

```bash
cargo test -p editor-core -p editor-gpui
cargo test -p app --test phase7
cargo test -p app --test phase7_runtime
cargo test -p app --features editor --test phase7
cargo check -p app --features editor
cargo tree -p app -e normal            # sem editor-core/GPUI
cargo tree -p app --features editor -e normal
cargo test --workspace
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
```

Smoke CLI (exemplos reais):

```bash
cd examples/tileset && ../../target/debug/engine check && ../../target/debug/engine run --frames 2
engine edit sprite player            # build padrão: E150 com fix
cargo run -p app --features editor -- edit sprite player
cargo run -p app --features editor -- edit sprite inexistente # E151 antes da janela
```
