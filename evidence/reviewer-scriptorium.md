# Evidencia - Auditoria independente SCRIPTORIUM (branch eng/ui-tecno-medieval)

Data: 2026-12-29. Papel: QA / Independent Reviewer. Relatorio: `QA_REPORT.md`.
Base do diff: `895b011..ae14793` (plano `a4aaada`, backend `d4e038a..f6cc8b2`, frontend `adacdf0..ae14793`).
Branch local, sem push/PR/release. Todos os comandos abaixo foram rodados de novo nesta auditoria,
no working tree em HEAD (exceto os mutantes, revertidos com `git checkout --`).

## 1. Ordem no git

```
$ git log --oneline 895b011..HEAD
ae14793 docs(ui): SCRIPTORIUM design system, surface brief, licenses and frontend evidence
adacdf0 feat(editor-gpui): SCRIPTORIUM P/B tokens, ASCII art, RPG Awesome icons, text-affordance copy
f6cc8b2 docs(evidence): backend-live-bw com RED, GREEN, REFACTOR, gates e PNG headless P/B
e909787 refactor(live): LIVE_PALETTE reexportado via theme e teste com as_chunks
2d13d9b refactor(live): rustfmt em ui_palette.rs (sem mudanca de comportamento)
55d8696 fix(live): contrast_warnings usa o piso AA 4.5:1 do contrato UI
bd66af3 test(live): contrast_warnings deve reprovar pares abaixo do piso AA 4.5:1 (RED)
f433aef feat(live): paleta headless de 32 indices em preto e branco (contrato secao 3)
d4e038a test(live): contrato da paleta headless P/B e tema default AA (RED)
a4aaada plan: redesign SCRIPTORIUM ...
```

- Backend: ordem teste -> codigo comprovada no git (dois pares RED `d4e038a`/`bd66af3` antes dos fixes
  `f433aef`/`55d8696`; logs `evidence/logs/backend-live-bw/log-red-ui_palette.txt` e `log-red-aa-threshold.txt`
  mostram falha por assercao: `indice 0 cromatico (#EDF2F5)`, `par accent (indice 28) com contraste 4.31:1`,
  `par text abaixo de 4.5:1 deveria avisar: []`).
- Frontend: testes e implementacao entraram juntos em `adacdf0`; o RED so existe como log
  (`evidence/logs/frontend-ui-scriptorium/red-tests.txt`, commitado depois em `ae14793`). O log e coerente com o
  estado anterior (falhas reais: `design_tokens.rs hex 0x132A46 is chromatic`, `pair INK_FAINT on INK_HOVER = 4.15:1`,
  21 frases banidas ainda em `src/`, `TEXTS must list the UI copy, got 0 entries`, TTF/TSV ausentes, warning de
  `const TSV: &str = ""`), mas o git nao prova, sozinho, que o teste veio antes do codigo nesse lado.

## 2. Gates rodados do zero (HEAD)

| Comando | Resultado real |
|---|---|
| `cargo test --workspace` | EXIT=0; 483 passed; 0 failed; 11 ignored (126 blocos de teste) |
| `cargo test -p editor-gpui` | EXIT=0; lib 3 + ui_ascii 6 + ui_copy 4 + ui_icons 6 + ui_tokens 8 = 27 passed |
| `cargo check -p editor-gpui --features gpui` | EXIT=0 |
| `cargo test -p editor-gpui --features gpui` | EXIT=0; lib 5 + 6 + 4 + 6 + 8 = 29 passed |
| `cargo test -p live` | EXIT=0; lib 3 + live_view 3 + phase8 8 + ui_palette 5 = 19 passed |
| `cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra` | EXIT=0; 9 + 3 + 3 = 15 passed |
| `cargo test -p app --features editor --test phase7 --test phase8` (extra) | EXIT=0; 2 + 9 = 11 passed |
| `cargo fmt --check` | EXIT=0 |
| `cargo clippy --all-targets -- -D warnings` | EXIT=0 |
| `cargo xtask arch-check` | EXIT=0; `arch-check: ok (434 arquivos Rust, 16 traits, 50 funções API, 0 gerados excluídos)` |
| `cargo xtask token-budget` | EXIT=0; `token-budget: ok`; llms 2264/3000; cycle ok 3/10; cycle fail 30/200; state 413/500; map 39/300; resume 82/400; error 42/150 |
| `cargo tree -p app -e normal` | EXIT=0; `grep -i gpui` = 0 linhas (feature nao vaza) |
| `git diff 895b011..HEAD -- Cargo.toml Cargo.lock` | 0 linhas (sem dependencia nova) |
| `git diff 895b011..HEAD --stat -- site` | 0 arquivos (site/ intocado) |

R1 nos arquivos novos/alterados do Frontend (linhas): `design_tokens.rs` 165, `design_copy.rs` 197,
`design_shell.rs` 168, `design_widgets.rs` 191, `design_cells.rs` 186, `design_ascii.rs` 62,
`design_icons.rs` 166, `lib.rs` 268; Backend: `palette.rs` 47, `theme.rs` 266, `ui_palette.rs` 144.
Todos <= 300.

## 3. Verificacoes independentes de asset e contrato

```
$ sha256sum crates/editor-gpui/assets/fonts/rpgawesome-webfont.ttf
0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a *...rpgawesome-webfont.ttf
$ wc -c ...ttf -> 148988 ; wc -l rpg-awesome-map.tsv -> 496
```

Parser independente (node) do CSS com o regex de referencia do contrato comparado ao TSV:
`css 496 tsv 496 equal true []`. Parse independente da tabela `cmap` do TTF:
`cmap cps 499 missing 0 []` e `all in range true` (todos os 496 codepoints U+E900..U+EAEE existem no TTF).
Nenhum literal de cor fora de `design_tokens.rs`/`design_icons.rs`/`palette.rs`:
`grep -rnE "0x[0-9A-Fa-f]{4,8}|(rgb|rgba|hsla)\(\s*[0-9]" crates/editor-gpui/src` fora dos tokens = 0 linhas.
Nenhum consumidor de `LIVE_PALETTE` fora de `crates/live/src` e `crates/live/tests/ui_palette.rs`; nenhum golden
de Live View versionado (fixtures nao precisaram de `GEN_FIXTURE=1`).

## 4. Mutation testing manual (6 mutantes, todos mortos)

Script em `/tmp/qa/mutate.sh`; cada mutante aplicado por `sed`/append, teste rodado, arquivo restaurado com
`git checkout --`. Working tree ao final: somente `?? evidence/logs/backend-live-bw/`.

| # | Mutante | Teste | Resultado |
|---|---|---|---|
| A | `design_tokens.rs` `INK_RAIL 0x0D0D0D -> 0x0D0D14` | `cargo test -p editor-gpui --test ui_tokens` | EXIT=101; 2 failed: `token INK_RAIL differs from contract`, `design_tokens.rs hex 0x0D0D14 is chromatic` |
| B | `design_tokens.rs` `INK_FAINT 0x9E9E9E -> 0x7A7A7A` | `cargo test -p editor-gpui --test ui_tokens` | EXIT=101; 3 failed, incluindo `pair INK_FAINT on INK_HOVER (meta text on hover) = 3.84:1 < 4.5:1` |
| C | frase banida `"Drop PSD/PNG to import"` inserida em `design_shell.rs` | `cargo test -p editor-gpui --test ui_copy` | EXIT=101; 1 failed: `banned copy still present: [...] design_shell.rs:...` |
| D | `STAGE_CORNER "+" -> "+U+2500"` em `design_ascii.rs` | `cargo test -p editor-gpui --test ui_ascii` | EXIT=101; `STAGE_CORNER contains non 7-bit printable byte U+2500` |
| E | `palette.rs` indice 4 `(0xBD,0xBD,0xBD) -> (0xBD,0xBD,0xBE)` | `cargo test -p live --test ui_palette` | EXIT=101; 2 failed: `indice 4 cromatico (#BDBDBE)` e `pixel cromatico #BDBDBE no PNG headless` |
| F | `theme.rs` `MIN_CONTRAST 4.5 -> 2.0` | `cargo test -p live --test ui_palette` | EXIT=101; `par text abaixo de 4.5:1 deveria avisar: []` |

Ressalva: os 6 mutantes de contrato morreram, mas um mutante "semantico" (trocar o token `INFO` para branco
sem migrar os call sites) sobrevive a toda a suite e gerou os Achados 1 e 2 do `QA_REPORT.md`: nenhum teste
verifica o par fg/bg efetivamente usado pelas telas, so a tabela `REQUIRED_PAIRS`.

## 5. Teste exploratorio (headless)

Charter: "Explorar o HUD headless `engine live --out` no projeto de referencia Bomberman para descobrir
nao-determinismo, dimensao errada ou cor cromatica na paleta P/B; e varrer os call sites de token das telas
procurando contraste abaixo do AA."

Passos:

```
cargo build -p app --features editor                      -> BUILD_EXIT=0
cp -r examples/bomberman /tmp/qa/bomberman-live
cd /tmp/qa/bomberman-live
engine.exe live --frames 2 --out out/live1.png            -> EXIT=0; theme: default; dashboard: out/live1.png
engine.exe live --frames 2 --out out/live2.png            -> EXIT=0; package: out/live-session.json
sha256sum live1.png live2.png
311b8f5f89472f6e899bb5225a688a087ba72ea40c0b940490a5a3770d9e8e8e */tmp/qa/live1.png
311b8f5f89472f6e899bb5225a688a087ba72ea40c0b940490a5a3770d9e8e8e */tmp/qa/live2.png
file live1.png -> PNG image data, 640 x 360, 8-bit/color RGB, non-interlaced
```

Decodificacao independente do PNG (node zlib, IHDR 640x360, color type 2): 6 cores distintas
`000000,3D3D3D,4D4D4D,595959,BDBDBD,FFFFFF`, `chromatic pixels 0`, `colors outside LIVE_PALETTE 0`.
Duas rodadas identicas (sha256 igual), 9048 bytes cada.

Varredura estatica de call sites (grep por `text_color`/`border_color`/`bg` com tokens opostos):
encontrou `design::INFO` (#FFFFFF) usado como texto em `scene_inspector_components.rs:113` sobre
`SURFACE` (#F2F2F2) = 1.12:1 (antes do swap o mesmo call site era `#1B5E9C` sobre `#F2F2F2` = 6.00:1), e
`design::INFO` como borda de selecao em `vfx_inspector.rs:127` sobre `ELEVATED` (#E6E6E6) = 1.25:1.
Tambem confirmou `vfx_sidebar.rs:242-256` pintando `ERR_BG`/`ERR` sem glifo `[x]`. Achados no `QA_REPORT.md`.

Janelas GPUI (nao abertas em CI headless; comandos para o dono conferir localmente):

```
cargo run -p app --features editor -- live --window
cargo run -p app --features editor -- edit sprite tiles
cargo run -p app --features editor -- edit vfx explosion
cargo run -p app --features editor -- edit scene level1
```

## 6. Decisao sobre `evidence/logs/backend-live-bw/` (untracked)

Nao commitado, tratado como ruido local (nao e evidencia nova). Justificativa: sao 146 KB de saida bruta do
cargo, com caminhos absolutos da maquina e estados intermediarios do WIP do Frontend que nao existem em HEAD
(`log-arch-check.txt` acusa `design_widgets.rs: 406 linhas`; `log-fmt-check.txt` e `log-clippy.txt` acusam
erros em `editor-gpui`), alem de ANSI escapes. O resumo auditavel ja esta commitado em
`evidence/backend-live-bw.md`; esta auditoria re-executou todos os gates em HEAD (secao 2) e confirmou os
numeros, tornando os logs brutos redundantes e potencialmente enganosos.

## 7. Re-auditoria (rodada 2, commits `0419fd4..e2a2f92`)

Ordem no git: `ae569e8` (RED: testes + seam `design_state.rs` com comportamento antigo) -> `66a57bb`
(GREEN: fixes + docs) -> `e2a2f92` (evidence). `git diff ae569e8 66a57bb -- crates/editor-gpui/tests/`
so altera a implementacao do scanner `colour_literals` em `ui_tokens.rs` (nada enfraquecido).

Gates em HEAD (`temp` logs `/tmp/qa2/`):

```
cargo test --workspace                         EXIT=0; 493 passed; 0 failed; 11 ignored (127 blocos)
cargo test -p editor-gpui                      EXIT=0; 3+6+6+7+6+9 = 37 passed
cargo check -p editor-gpui --features gpui     EXIT=0
cargo test -p editor-gpui --features gpui      EXIT=0; 5+6+6+7+6+9 = 42 passed
cargo test -p live                             EXIT=0; 3+3+8+5 = 19 passed
cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra   EXIT=0; 9+3+3 = 15 passed
cargo fmt --check                              EXIT=0
cargo clippy --all-targets -- -D warnings      EXIT=0
cargo xtask arch-check                         EXIT=0; ok (435 arquivos Rust, 16 traits, 50 funções API, 0 gerados excluídos)
cargo xtask token-budget                       EXIT=0; ok (llms 2264/3000; cycle 3/10 e 30/200; state 413/500; map 39/300; resume 82/400; error 42/150)
cargo tree -p app -e normal                    EXIT=0; grep -i gpui = 0 linhas (68 pacotes)
```

Escopo: `git diff 0419fd4..HEAD --stat -- crates/live site Cargo.toml Cargo.lock crates/app crates/gfx crates/editor-core kits examples` = vazio.
R1: `design_copy.rs` 262, `design_state.rs` 89, `design_icons.rs` 171, `design_widgets.rs` 155, `ui_copy.rs` 251, `ui_icons.rs` 260, `ui_state.rs` 97, `ui_tokens.rs` 266 (todos <= 300).
Verificacao independente do pack (node): TSV 496 nomes / 494 codepoints distintos em U+E900..U+EAEE; cmap do TTF com 495 PUA no range; 0 glifos do TSV ausentes no cmap; pares compartilhando codepoint: `sword`/`broadsword` U+E946 e `broken-bottle`/`broken-heart` U+E948.
Hex/rgb fora dos tokens: `grep -rnE "0x[0-9A-Fa-f]{4,8}|(rgb|rgba|hsla)\(\s*[0-9]" crates/editor-gpui/src` (menos `design_tokens.rs`/`design_icons.rs`) = 0 linhas. Comentarios `ink-blue`/`cel-paper` = 0 linhas. `unsafe` em `crates/editor-gpui/src` = 0 ocorrencias.

### Mutation testing da rodada 2 (script `/tmp/qa2/mutate.sh`, revertido com `git checkout --`)

```
MUT-a1 CALL SITE scene_inspector_components.rs FieldOrigin -> design::INFO (over SURFACE)
  CHECK_EXIT=0; TEST_EXIT=0 (37 passed, 0 failed)   -> SOBREVIVEU (achado R2-1)
MUT-a2 HELPER design_state.rs field_origin_color Preset -> INFO
  ui_state: field_origin_labels_read_on_surface FAILED
  "origin Preset ink 0xFFFFFF on SURFACE = 1.12:1 < 4.5"  TEST_EXIT=101 -> morto
MUT-b1 HELPER design_state.rs diagnostic_head sem STAMP_ERROR
  ui_state: diagnostic_card_head_carries_error_glyph FAILED
  "diagnostic head \"E160: bad value\" must start with \"[x]\""  TEST_EXIT=101 -> morto
MUT-b2 CALL SITE vfx_sidebar.rs diagnostic_head -> format!("{{}}: {{}}", ...)
  CHECK_EXIT=0; TEST_EXIT=0 (37 passed, 0 failed)   -> SOBREVIVEU (achado R2-1)
MUT-c prosa "edit the file and save it" em scene_chrome.rs
  ui_copy: screen_literals_with_prose_must_live_in_design_copy FAILED  TEST_EXIT=101 -> morto
MUT-d 0x132A46FF (8 digitos) em design_state.rs
  ui_tokens: no_hex_colour_literals_outside_design_tokens FAILED  TEST_EXIT=101 -> morto
MUT-e LIVE_PALETTE[4] = (0xBD,0xBD,0xBE)
  ui_palette: indice 4 cromatico (#BDBDBE) + pixel cromatico  TEST_EXIT=101 -> morto
MUT-extra STAMP_ERROR "[x]" -> "✗" (U+2717) em design_copy.rs
  cargo test -p editor-gpui: TEST_EXIT=0 (37 passed)  -> SOBREVIVEU (achado R2-2)
git status --porcelain depois de tudo: ?? evidence/logs/backend-live-bw/
```

### Exploratorio da rodada 2

`cargo build -p app` (BUILD_EXIT=0); copia scratch de `examples/bomberman`; `engine.exe live --frames 2 --out out/live1.png`
e `out/live2.png` (EXIT=0 nas duas): sha256 identico `311b8f5f89472f6e899bb5225a688a087ba72ea40c0b940490a5a3770d9e8e8e`
(igual a rodada 1), PNG 640x360 RGB, 6 cores `000000,3D3D3D,4D4D4D,595959,BDBDBD,FFFFFF`, 0 pixels cromaticos,
0 cores fora da `LIVE_PALETTE`.

## 8. Re-auditoria (rodada 3, commits `96618e5..b0c95f0`)

Ordem no git: `fa088fa` (RED: testes de wiring/stamps + 4 call sites de volta ao comportamento antigo) ->
`2e1afc0` (GREEN: helpers religados nas telas + `STAMP_*` dentro de `copy_texts!`) -> `b0c95f0` (evidence).
Diff total: `design_copy.rs`, `scene_inspector_components.rs`, `scene_pending.rs`, `vfx_inspector.rs`,
`vfx_sidebar.rs`, `tests/ui_state.rs`, `tests/ui_copy.rs`, `evidence/**` (0 arquivos fora do escopo).

Gates em HEAD (`/tmp/qa3/`):

```
cargo test --workspace                         EXIT=0; 497 passed; 0 failed; 11 ignored (127 blocos)
cargo test -p editor-gpui                      EXIT=0; 3+6+7+7+9+9 = 41 passed
cargo check -p editor-gpui --features gpui     EXIT=0
cargo test -p editor-gpui --features gpui      EXIT=0; 5+6+7+7+9+9 = 46 passed
cargo test -p live                             EXIT=0; 3+3+8+5 = 19 passed
cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra   EXIT=0; 9+3+3 = 15 passed
cargo fmt --check                              EXIT=0
cargo clippy --all-targets -- -D warnings      EXIT=0
cargo xtask arch-check                         EXIT=0; ok (435 arquivos Rust, 16 traits, 50 funções API, 0 gerados excluídos)
cargo xtask token-budget                       EXIT=0; ok (llms 2264/3000; cycle 3/10 e 30/200; state 413/500; map 39/300; resume 82/400; error 42/150)
cargo tree -p app -e normal                    EXIT=0; grep -i gpui = 0 linhas (68 pacotes)
```

R1: `design_copy.rs` 265, `ui_state.rs` 195, `ui_copy.rs` 265 (demais inalterados desde a rodada 2).

### Mutation testing da rodada 3 (reaplicado por mim, `/tmp/qa3/mutate.sh`)

```
MUT-a1 scene_inspector_components.rs call site -> match com FieldOrigin::Preset => design::INFO
  CHECK_EXIT=0 (compila com --features gpui)
  cargo test -p editor-gpui --test ui_state: TEST_EXIT=101, 7 passed / 2 failed
    state_helpers_are_wired_into_the_screens FAILED ("scene_inspector_components.rs must call design_state::field_origin_color(...)")
    no_screen_module_paints_with_design_info FAILED ("scene_inspector_components.rs:120: FieldOrigin::Preset => design::INFO,")
MUT-b2 vfx_sidebar.rs call site -> format!("{}: {}", issue.code, issue.msg)
  CHECK_EXIT=0
  cargo test -p editor-gpui --test ui_state: TEST_EXIT=101, 8 passed / 1 failed
    state_helpers_are_wired_into_the_screens FAILED ("vfx_sidebar.rs must call design_state::diagnostic_head(...)")
MUT-extra design_copy.rs STAMP_ERROR "[x]" -> "✗" (U+2717)
  cargo test -p editor-gpui: TEST_EXIT=101; ui_copy 5 passed / 2 failed
    contract_stamp_glyphs_are_in_texts_and_within_limits FAILED
    ui_texts_are_centralised_and_obey_the_copy_limits FAILED
git status --porcelain depois de tudo: ?? evidence/logs/backend-live-bw/
```

### Exploratorio da rodada 3

`engine.exe live --frames 2 --out out/live1.png` e `out/live2.png` no Bomberman scratch: sha256 identico
`311b8f5f89472f6e899bb5225a688a087ba72ea40c0b940490a5a3770d9e8e8e` nas duas rodadas, PNG 640x360 RGB
(igual as rodadas 1-2; `crates/live` intocado). Janelas GPUI: conferencia visual local do dono
(`cargo run -p app --features editor -- live --window`, `edit sprite tiles`, `edit vfx explosion`,
`edit scene level1`).
