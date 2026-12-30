# Backend Live View P/B: paleta headless e tema default (crates/live)

## Tarefa

`tasks/backend-task.md` (branch local `eng/ui-tecno-medieval`, sem push). Objetivo: trocar `LIVE_PALETTE` (32 indices) pelos valores acromaticos
da secao 3 de `contracts/ui-contracts.md`, manter contrato de indices/roles e tema default, garantir contraste >= 4.5:1 e regenerar o que
depender de cor. Criterios: AC-1, AC-2, AC-8 (`ACCEPTANCE_CRITERIA.md`). Seams: `LIVE_PALETTE`, `Theme::default()`, `Theme::contrast_warnings()`,
`Theme::contrast_ratio()`, `live::render::save_dashboard` (PNG headless).

Commits (ordem TDD, so caminhos de `crates/live` + esta evidencia):

```
d4e038a test(live): contrato da paleta headless P/B e tema default AA (RED)
f433aef feat(live): paleta headless de 32 indices em preto e branco (contrato secao 3)
bd66af3 test(live): contrast_warnings deve reprovar pares abaixo do piso AA 4.5:1 (RED)
55d8696 fix(live): contrast_warnings usa o piso AA 4.5:1 do contrato UI
2d13d9b refactor(live): rustfmt em ui_palette.rs (sem mudanca de comportamento)
e909787 refactor(live): LIVE_PALETTE reexportado via theme e teste com as_chunks
```

Logs brutos (nao versionados): `evidence/logs/backend-live-bw/`.

## Testes criados ou alterados

- `crates/live/tests/ui_palette.rs` (novo, 5 testes): tabela de 32 indices igual a secao 3 do contrato e acromatica (`R == G == B`, `a == 255`);
  `Theme::default()` sem `contrast_warnings()` e pares text/muted/accent/ok/error/change/new >= 4.5:1; `Theme::builtin("default"|"high_contrast"|"neon")`
  resolvem, validam e usam indices 0..31 da mesma paleta P/B; `contrast_warnings()` reprova par abaixo de 4.5:1 (indice 7 em bg 4 = 3.73:1);
  `render::save_dashboard(640x360)` gera PNG cujos pixels sao todos acromaticos e pertencem a `LIVE_PALETTE`.
- `crates/live/src/lib.rs` (seam): `pub use theme::{FONTS, LIVE_PALETTE, PALETTE_SIZE, Role, Theme};` e `crates/live/src/theme.rs`:
  `pub use crate::palette::{LIVE_PALETTE, live_palette};`. Exposicao aditiva do const que o contrato ja declara como seam; nenhum id de tema,
  indice ou assinatura existente mudou (R16).

## RED

Fase 1 (paleta), antes de tocar `palette.rs`:

```
$ cargo test -p live --test ui_palette
running 4 tests
test default_theme_has_no_contrast_warnings_and_aa_pairs ... FAILED
test builtin_themes_resolve_inside_the_achromatic_palette ... FAILED
test live_palette_has_32_achromatic_entries_matching_the_contract ... FAILED
test headless_dashboard_png_uses_only_achromatic_palette_colors ... FAILED
par accent (indice 28) com contraste 4.31:1 abaixo de 4.5:1
default.bg usa indice 0 cromatico (#EDF2F5)
indice 0 cromatico (#EDF2F5); contrato exige R == G == B
pixel cromatico #102133 no PNG headless
test result: FAILED. 0 passed; 4 failed
```

Falha pelo motivo certo (valores cromaticos e accent antigo `#C84516` em 4.31:1), nao por compilacao/import. Log: `log-red-ui_palette.txt`.

Fase 2 (piso AA em `contrast_warnings`), depois da paleta P/B e antes de mudar `theme.rs`:

```
$ cargo test -p live --test ui_palette
test contrast_warnings_flag_pairs_below_aa ... FAILED
par text abaixo de 4.5:1 deveria avisar: []
test result: FAILED. 4 passed; 1 failed
```

Causa: `contrast_warnings` usava limiar local 2.0; o par `#595959` em `#BDBDBD` = 3.73:1 nao era sinalizado. Log: `log-red-aa-threshold.txt`.

## GREEN

```
$ cargo test -p live --test ui_palette
test result: ok. 4 passed; 0 failed   (log-green-ui_palette.txt)

$ cargo test -p live
test result: ok. 3 passed   (unit agent/timelapse)
test result: ok. 3 passed   (tests/live_view.rs)
test result: ok. 8 passed   (tests/phase8.rs)
test result: ok. 4 passed   (tests/ui_palette.rs)
EXIT=0   (log-green-live.txt, baseline anterior: 14 testes)
```

Implementacao minima:

- `crates/live/src/palette.rs`: 32 entradas trocadas pelos hex da secao 3 (0 `#FFFFFF` ... 31 `#3D3D3D`), mesmos papeis por indice, comentarios
  atualizados; zero hex cromatico.
- `crates/live/src/theme.rs`: `const MIN_CONTRAST: f32 = 4.5` substitui o `2.0` local em `contrast_warnings`. Default e builtins continuam sem
  warnings (minimo do default: `change` 9 = 8.45:1; demais >= 10.86:1).

Contraste medido no default (bg 0 `#FFFFFF`): text 21.00, ok 21.00, error 21.00, accent 28 = 21.00, muted 10.86, new 10.86, change 8.45.
Fase 2 GREEN:

```
$ cargo test -p live
test result: ok. 3 passed / 3 passed / 8 passed / 5 passed   (19 testes, EXIT=0)
```

Log: `log-green-live-with-aa.txt`.

## REFACTOR

- `refactor(live): rustfmt em ui_palette.rs`: `cargo fmt --check -p live` -> `FMT_LIVE_EXIT=0` (`log-fmt-live.txt`);
  `cargo test -p live` depois -> 3/3/8/5 passed, EXIT=0 (`log-refactor-live.txt`).
- `refactor(live): LIVE_PALETTE reexportado via theme e teste com as_chunks`:
  - arqu-check acusou R1 (`crates/live/src/lib.rs: 302 linhas`, o arquivo ja tinha 300); movi o reexport para a linha existente
    `pub use theme::{...}` e o `pub use crate::palette::{LIVE_PALETTE, live_palette}` para `theme.rs`. `wc -l`: lib.rs 300, theme.rs 266,
    palette.rs 47, ui_palette.rs 144 (todos <= 300).
  - clippy (`-D warnings`) acusou `clippy::chunks_exact_to_as_chunks` no teste; trocado por `as_chunks::<3>()` (com checagem de sobra).
  - `cargo test -p live` -> 3/3/8/5 passed, EXIT=0 (`log-refactor-live2.txt`).

## O que foi regenerado

Nada. Nenhum golden/fixture depende da cor da `LIVE_PALETTE`:

```
$ grep -rn "LIVE_PALETTE\|live_palette" --include=*.rs crates | grep -v "crates/live/src\|crates/live/tests/ui_palette"
(vazio: so palette.rs, theme.rs e o teste novo)
$ git ls-files | grep -iE "live.*\.png|dashboard.*\.png"
(vazio: nenhum PNG de Live View versionado)
```

`render::render_dashboard` devolve o buffer de indices (independe da paleta); a cor so entra em `gfx::write_indexed_png` via `live_palette()`.
`frame_hash`/goldens (`crates/gfx/tests/golden.rs`, `crates/app/tests/goldens.rs`) e os PNGs de asset usam `gfx::Palette::default()` (PICO-8, paleta
de arte, fora do escopo). Logo `GEN_FIXTURE=1` nao foi usado: nenhum diff de fixture.

PNG headless deterministico (`examples/hello` copiado para pasta temporaria, sem tocar no exemplo):

```
$ cargo run -q --manifest-path crates/app/Cargo.toml -- live --frames 2 --out out/live.png
  theme: default
  dashboard: out/live.png
$ file out/live-run1.png -> PNG image data, 640 x 360, 8-bit/color RGB, non-interlaced
$ ls -l out/live.png -> 8615 bytes
$ sha256sum out/live.png out/live2.png (2a rodada)
8c93c8b0c7234892e5e9be333864b7ec25de9dbda43ce71955acecfca9ab3d1a *out/live.png
8c93c8b0c7234892e5e9be333864b7ec25de9dbda43ce71955acecfca9ab3d1a *out/live2.png
DETERMINISTIC: identical PNG   (log-live-headless.txt; sumario TOON com theme/default e indices iguais)
```

Dimensao 640x360 e layout preservados (mesmos indices de tema e mesmo renderer); so a LUT RGB mudou. O teste `headless_dashboard_png_uses_only_achromatic_palette_colors` decodifica o PNG real e prova que todo pixel e acromatico e pertence a `LIVE_PALETTE`.

## Resultado final (gates)

| Gate | Comando | Resultado |
|---|---|---|
| live | `cargo test -p live` | ok, 19 passed (3+3+8+5), EXIT=0 |
| app regressao | `cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra` | ok, 9+3+3 = 15 passed, EXIT=0 (`log-app-regression.txt`) |
| fmt | `cargo fmt --check -p live` | EXIT=0 (`log-fmt-live.txt`) |
| fmt workspace | `cargo fmt --check` | EXIT=1, somente diffs em `crates/editor-gpui/src/design*.rs` (arquivos do Frontend, nao meus; 0 diffs em `crates/live`) |
| clippy (meu escopo) | `cargo clippy -p live -p app --all-targets -- -D warnings` | EXIT=0 (`log-clippy-live-app.txt`) |
| clippy workspace | `cargo clippy --all-targets -- -D warnings` | EXIT=1, somente `crates/editor-gpui/src/tests.rs` (erro de sintaxe do Frontend em andamento) |
| arch-check | `cargo xtask arch-check` | EXIT=1, somente `R1 violada: crates/editor-gpui/src/design_widgets.rs: 406 linhas` (Frontend); meus arquivos 47..300 linhas |
| token-budget | `cargo xtask token-budget` | ok, EXIT=0 (`llms.txt` 2264/3000, cycle 3/10 e 30/200, state 413/500, demais ok) |
| workspace | `cargo test --workspace --exclude editor-gpui` | ok, 147 blocos, 456 passed, 0 failed, 11 ignored, EXIT=0 (`log-workspace-tests.txt`) |

Contagem final do `-p live`: lib 3 (agent, timelapse), `tests/live_view.rs` 3, `tests/phase8.rs` 8, `tests/ui_palette.rs` 5 = 19. Baseline antes: 14.

## Limitacoes conhecidas

- Gates de workspace (`cargo fmt --check`, `cargo clippy --all-targets`, `cargo xtask arch-check`, `cargo test` completo) estao vermelhos apenas por
  arquivos do Frontend em edicao paralela em `crates/editor-gpui` (`design.rs`, `design_shell.rs`, `design_widgets.rs`, `lib.rs`, `tests.rs`).
  Nao toquei nesses arquivos; `cargo test --workspace --exclude editor-gpui` passa (456 testes). Reservado ao Frontend/Integracao.
- `--features editor` nao foi usado para o `live --out`: essa feature compila `editor-gpui` (em edicao pelo Frontend) e o caminho headless
  `engine live --frames 2 --out out/live.png` ja existe sem a feature (mesmo usado em `crates/app/tests/phase8.rs`).
- `Theme::contrast_warnings` passou a usar o piso AA 4.5:1 (antes 2.0). Efeito colateral esperado: temas TOML custom com par abaixo de 4.5:1 agora
  emitem warning estruturado; default, `high_contrast` e `neon` continuam sem warnings. Justificativa: contrato secao 3 e AC-2 amarram
  `contrast_warnings()` vazio ao piso 4.5:1.
- `live::LIVE_PALETTE` virou reexport publico aditivo (via `theme`) para o teste de integracao ler a tabela; nenhuma API publica existente mudou.
- Primeira tentativa de `cargo test -p app` falhou por erro de escrita do Cargo no `target/` compartilhado (fingerprint/incremental, provavel
  concorrencia com builds do Frontend); com `CARGO_INCREMENTAL=0` passou. Nao e regressao de codigo.
- `docs/estado.md` nao foi atualizado (arquivo compartilhado com o Frontend); a evidencia fica aqui.
- Logs brutos em `evidence/logs/backend-live-bw/` ficaram nao versionados; esta evidencia e o unico arquivo commitado em `evidence/`.
