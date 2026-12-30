# Evidencia - Frontend SCRIPTORIUM UI (branch eng/ui-tecno-medieval)

Data: 2026-12-29. Papel: Frontend TDD Engineer. Task: `tasks/frontend-task.md`.
Escopo tocado: `crates/editor-gpui/**`, `DESIGN.md`,
`docs/design-interfaces.md` (secao 9), `.impeccable/surfaces/editor-gpui.md`,
`docs/licencas.md`, `AGENTS.md` (secao 8). Fora do escopo, intocado:
`crates/live/**` (Backend), `site/**`, runtime do jogo, paleta de arte, API
Luau, `Cargo.toml`/`Cargo.lock` (0 alteracoes).

## 1. Testes criados / alterados

- `crates/editor-gpui/tests/ui_tokens.rs` (novo): tabela do contrato secao 2
  (hex + acromaticidade), `REQUIRED_PAIRS` >= 4.5:1 (`INK_TEXT` em `INK` >=
  5.5:1), pares de estado, ausencia de hex colorido em `design_tokens.rs` e de
  hex solto fora dele, constantes de layout.
- `crates/editor-gpui/tests/ui_ascii.rs` (novo): 7-bit imprimivel, sem espaco
  a direita, limites de largura/altura do contrato (64x1, 64x10, 80x1, 48x8,
  1..=3 col, 1 col) e uso real das constantes nas telas.
- `crates/editor-gpui/tests/ui_icons.rs` (novo): familia `RPGAwesome`, sha256
  documental, TTF 148988 bytes com cabecalho `00 01 00 00`, TSV 496 linhas na
  faixa U+E900..U+EAEE, codepoints-chave, `Icon::ALL` entre 12 e 40 e todo
  `Icon` igual ao TSV, `add_fonts` antes de `open_window` em `window.rs` e
  `live_open.rs`.
- `crates/editor-gpui/tests/ui_copy.rs` (novo): `BANNED_COPY` igual a lista do
  contrato, varredura recursiva de `src/` (exceto `design_copy.rs`, com
  fronteira de token para nao confundir `preview_1x` com o rotulo `1x`),
  regras de `TEXTS` (<= 28 chars, ASCII, sem `.` final, sem
  click/press/you/your).
- Testes existentes de `editor-gpui` movidos de `lib.rs` para `src/tests.rs`
  (mesmos 3 testes, sem alteracao de assercao) para manter `lib.rs` <= 300
  linhas apos os novos modulos.

## 2. RED (real, antes da implementacao)

Comando: `cargo test -p editor-gpui --no-fail-fast`
Log completo: `evidence/logs/frontend-ui-scriptorium/red-tests.txt`.

```
   Running tests\ui_ascii.rs
running 6 tests
test brand_cartouche_fits_one_line_of_64_columns ... FAILED
test empty_states_fit_48_by_8 ... FAILED
test rules_fit_one_line_of_80_columns ... FAILED
test stage_corner_and_key_brackets_are_small_ascii_tokens ... FAILED
test wordmark_fits_64_by_10 ... FAILED
test ascii_art_is_used_in_the_screens ... FAILED
thread 'brand_cartouche_fits_one_line_of_64_columns' panicked:
BRAND_CARTOUCHE is empty
thread 'ascii_art_is_used_in_the_screens' panicked:
design_ascii::BRAND_CARTOUCHE is never referenced in the screens
test result: FAILED. 0 passed; 6 failed

   Running tests\ui_copy.rs
test ui_texts_are_centralised_and_obey_the_copy_limits ... FAILED
test no_banned_phrase_survives_in_any_source_file ... FAILED
test result: FAILED. 2 passed; 2 failed

   Running tests\ui_icons.rs
test curated_icon_set_is_between_12_and_40_and_every_icon_is_in_the_map ... FAILED
test embedded_ttf_has_contract_size_and_true_type_header ... FAILED
test glyph_map_has_the_496_css_entries_in_the_private_use_range ... FAILED
test known_contract_codepoints_are_mapped ... FAILED
test font_is_registered_before_every_window_opens ... FAILED
assertion `left == right` failed: rpgawesome-webfont.ttf length
assertion `left == right` failed: rpg-awesome-map.tsv lines
assertion `left == right` failed: codepoint for anvil
test result: FAILED. 1 passed; 5 failed

   Running tests\ui_tokens.rs
test design_tokens_file_has_only_achromatic_contract_hexes ... FAILED
test every_token_matches_the_contract_hex_and_is_achromatic ... FAILED
test no_hex_colour_literals_outside_design_tokens ... FAILED
test required_pairs_meet_wcag_contrast ... FAILED
test state_pairs_are_all_encoded_in_the_contrast_table ... FAILED
design_tokens.rs hex 0x132A46 is chromatic
assertion `left == right` failed: token INK differs from contract
pair INK_FAINT on INK_HOVER (meta text on hover) = 4.15:1 < 4.5:1
hex colour literals outside design_tokens.rs: [
test result: FAILED. 3 passed; 5 failed
```

RED pelo motivo certo: todas as falhas sao assercao de comportamento ausente
(hex colorido legado `0x132A46`, contraste antigo 4.15, copy banida viva nos
`.rs`, ASCII vazio, TTF/TSV ausentes, `add_fonts` inexistente), nenhum erro de
sintaxe/setup.

## 3. GREEN (fatias verticais)

1. `design_tokens.rs`: rampa P/B do contrato + `is_achromatic`,
   `contrast_ratio`, `REQUIRED_PAIRS`, `token_value`; `design.rs` passou a
   re-exportar os tokens; `canvas_paint.rs` trocou hex locais por tokens.
   `ui_tokens` 8/8 verde.
2. Pack RPG Awesome baixado (`curl -sSL`):
   - `crates/editor-gpui/assets/fonts/rpgawesome-webfont.ttf`:
     `sha256sum` = `0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a`,
     148988 bytes;
   - `rpg-awesome.css` (fonte), `rpg-awesome-map.tsv` (496 linhas geradas pelo
     parser de referencia do contrato), `LICENSE-rpg-awesome.md`,
     `CREDITS.md`;
   - `design_icons.rs` com parser const do TSV, 22 icones curados e
     `font_icon`; `add_fonts` antes de `open_window` em `window.rs` e
     `live_open.rs` com erro explicito `E150` (sem fallback silencioso).
     `ui_icons` 6/6 verde.
3. `design_ascii.rs` com as 11 constantes (7-bit, sem espaco a direita, dentro
   dos limites) e `design::ascii_art` linha a linha. `ui_ascii` 6/6 verde.
4. `design_copy.rs` com `BANNED_COPY`, `TEXTS` (constantes curtas) e glifos de
   estado; telas migradas: Live View (feed vazio `EMPTY_LIVE` + `Step`, rail
   com glifos/icones, transporte com icones, timeline com glifos 5x5 por
   estado), Sprite (`EMPTY_SPRITE` + `New / Import`, fluxo `[1]..[4]` com passo
   atual invertido, ferramentas com icone + keycap, paleta colorida intacta),
   VFX (`EMPTY_VFX` + `Fire`, preview colorido intacto, metricas/fields por
   `Tone`), Scene (`EMPTY_SCENE` + acao unica, palco com forma por tipo de
   entidade, `In sync` por glifo). `ui_copy` 4/4 verde.
5. `design_shell.rs` / `design_widgets.rs` / `design_cells.rs`: `brand_mark`
   = glifo `rune-stone` + cartouche ASCII; `rail_header` = `>` + icone +
   titulo; `section_header` = icone + regua ASCII; `tag`/`badge` com glifo;
   `status_dot` lampada ASCII; `meter` `[####------]`; `divider`/`divider_heavy`
   com `RULE_LIGHT`/`RULE_HEAVY`; cantos 0px; selecao `>` + inversao.

Log GREEN: `evidence/logs/frontend-ui-scriptorium/green-tests.txt`
(`cargo test -p editor-gpui`: 3 + 6 + 4 + 6 + 8 testes, todos ok).

## 4. REFACTOR

- `design_widgets.rs` passou de 406 para 191 linhas: celulas (`metric_*`,
  `field_row`, `meter`, `status_dot`) extraidas para `design_cells.rs` (186).
- `sprite_setup_controls.rs` (304 linhas, R1) devolveu o guia para
  `sprite_guide.rs` (44); arquivo ficou com 263.
- `lib.rs` (300 linhas) com testes movidos para `src/tests.rs`; ficou 268.
- Apis ambiguas de cor (constantes P/B colidem em `0x000000`/`0xFFFFFF`)
  trocadas por `Tone` em `field_row`, `metric_cell`, `meter`, `status_dot`,
  `badge`; timeline passou a codificar estado por padrao 5x5 de pixels em vez
  de cor; palco de cena por forma cheia/vazada.
- Cantos arredondados removidos de toda a UI (`rounded` zero ocorrencias).
- `cargo clippy -p editor-gpui --features gpui --all-targets -- -D warnings`
  limpo (imports mortos, `let`-return, `format!` inutil).
- Ajuste de teste proprio: a primeira versao do teste de ASCII rejeitava
  espaco a esquerda; o contrato proibe apenas espaco a direita, entao a
  assercao extra foi removida (o art precisa de indentacao). Nada do contrato
  foi enfraquecido.

## 5. Resultado final dos gates (saida real)

Log completo: `evidence/logs/frontend-ui-scriptorium/refactor-gates.txt`.

```
=== cargo test -p editor-gpui ===
running 3 tests -> ok. 3 passed
running 6 tests -> ok. 6 passed (ui_ascii)
running 4 tests -> ok. 4 passed (ui_copy)
running 6 tests -> ok. 6 passed (ui_icons)
running 8 tests -> ok. 8 passed (ui_tokens)
=== cargo check -p editor-gpui --features gpui ===
Finished `dev` profile [optimized + debuginfo] target(s) in 1.91s
=== cargo test -p editor-gpui --features gpui ===
5 passed (lib) + 6 + 4 + 6 + 8 passed (contratos)
=== cargo fmt --check ===
fmt exit: 0
=== cargo clippy --all-targets -- -D warnings ===
Finished `dev` profile
=== cargo clippy -p editor-gpui --features gpui --all-targets -- -D warnings ===
Finished `dev` profile
=== cargo xtask arch-check ===
arch-check: ok (434 arquivos Rust, 16 traits, 50 funcoes API, 0 gerados excluidos)
=== cargo xtask token-budget ===
llms.txt ~2264/3000; ok
=== cargo tree -p app -e normal (gpui) ===
0
```

Documentacao (validacao por grep): `docs/design-interfaces.md` contem
`## 9. Scriptorium redesign (2026-12-29)` (1); `docs/licencas.md` cita RPG
Awesome e Game Icons (1/1); `AGENTS.md` contem a linha
`Texto-affordance` (1); `DESIGN.md` mantem
`<!-- impeccable:design-schema 1 -->` (1) e cita `REQUIRED_PAIRS` + sha256;
`git diff Cargo.toml Cargo.lock` vazio. Sem travessao U+2014/U+2013 nos
arquivos tocados (grep vazio).

## 6. Limitacoes conhecidas

- Janelas GPUI nao tem screenshot automatico em CI headless; a conferencia
  visual das 4 janelas fica para o dono local:
  `cargo run -p app --features editor -- live --window`,
  `cargo run -p app --features editor -- edit sprite tiles`,
  `cargo run -p app --features editor -- edit vfx explosion`,
  `cargo run -p app --features editor -- edit scene level1`.
- `section_header` ganhou regua ASCII + icone (altura levemente maior por
  secao) e `keycap` agora tem colchetes `[ ]`; navegacao, controles e atalhos
  nao mudaram.
- A falha de `add_fonts` em runtime nao e exercitada por teste (ambiente sem
  TTF invalido); o ramo retorna `E150` explicito e foi revisado no codigo.
- A paleta headless de 32 indices (`crates/live/src/palette.rs`) e do Backend
  e nao foi tocada por esta task.
- A varredura de `BANNED_COPY` usa fronteira de token para nao acusar
  identificadores da API como `preview_1x`; o rotulo de UI `1x` virou o keycap
  `[1:1]`.
- Os icones das ferramentas de desenho sao mapeamentos simbologicos dentro do
  vocabulario medieval disponivel (QuillInk, Shield, Gem, Anvil, Compass,
  MetalGate, Key, ScrollUnfurled); ajuste fino de gosto e do dono na
  verificacao visual.
- `docs/estado.md` nao foi alterado (fica com o Reviewer).

## Correcoes pos-REPROVADO (rodada 2, QA_REPORT 0419fd4)

Ordem no git: `ae569e8` (RED: testes de regressao + seam `design_state.rs` com o
comportamento atual) e depois `66a57bb` (GREEN: fixes + docs). Logs:
`evidence/logs/frontend-ui-scriptorium/{red,green,gates}-round2.txt`. Fora do
escopo permaneceu intocado (`crates/live`, site, runtime, paleta de arte; zero
dependencia nova).

### Achado 1 (ALTO) - FieldOrigin::Preset invisivel sobre SURFACE

- RED (`ae569e8`): `ui_state::field_origin_labels_read_on_surface` falhou com
  `origin Preset ink 0xFFFFFF on SURFACE = 1.12:1 < 4.5`.
- GREEN: `design_state::field_origin_color` agora mapeia `Explicit -> TEXT`,
  `Preset -> TEXT_MUTED`, `SchemaDefault -> TEXT_FAINT` (todos >= 4.5:1 em
  `SURFACE`); `scene_inspector_components.rs` usa o helper. Teste verde.

### Achado 2 (MEDIO) - borda de keyframe selecionado (INFO sobre ELEVATED)

- RED: `ui_state::selected_keyframe_border_reads_on_elevated_and_surface`
  falhou com `selection border 0xFFFFFF on ELEVATED = 1.25:1 < 3.0`.
- GREEN: `design_state::selection_border()` devolve `TEXT` (#000000, >= 3:1 em
  `ELEVATED` e `SURFACE`); `vfx_inspector.rs` pinta a borda de selecao com ele.
  Teste verde nos dois fundos.

### Achado 3 (MEDIO) - AC-6 em diagnostics e pending; teste de Tone/stamp

- RED: `ui_state::diagnostic_card_head_carries_error_glyph` falhou
  (`diagnostic head "E160: bad value" must start with "[x]"`) e
  `ui_state::pending_row_carries_change_glyph` falhou
  (`pending row "1 -> 2" must start with "[~]"`).
- GREEN: `design_state::diagnostic_head` prefixa `STAMP_ERROR` (`[x]`) e
  `pending_row_text` prefixa `STAMP_CHANGE` (`[~]`); `vfx_sidebar.rs` (cards de
  diagnostico, com `issue.fix` via `copy::FIX`) e `scene_pending.rs` usam os
  helpers. `Tone`, `tone_colors`, `tone_glyph`, `stamp` passaram para o modulo
  puro `design_state.rs`; `tests/ui_state.rs` prova pares AA por tone, glifos
  unicos do contrato e que todo `stamp` comeca com o glifo do tone. 6/6 verdes.

### Achado 4 (MEDIO) - auditoria de copy do AC-5 + DESIGN.md

- RED: `ui_copy::screen_literals_with_prose_must_live_in_design_copy` falhou
  listando 180+ literais de prosa em telas (ex.: `"{} in palette"`,
  `"Play preview"`, `"sample min ... (clip at extremes)"`,
  `"E153: invalid color | type 6 hex digits..."`,
  `"E170: dropped file must be ..."`, `"Save sprite + TOML"`,
  `"target validated before preview"`).
- GREEN: `design_copy.rs` reescrito com a macro `copy_texts!` (fonte unica dos
  textos + `TEXTS`, sem duplicacao) e todas as telas migradas para constantes
  (`copy::*`); textos longos ou explicativos encurtados (ex.:
  `"E153: invalid color #rrggbb"`, `"E170: use .psd or .png"`,
  `"E170: no import file"`, `"PSD 8-bit | PNG"`, `"validated"`,
  `"min / max / range"` sem "(clip at extremes)"). Novo teste barra prosa em
  modulos de tela (apos remover placeholders `{...}`, literal com espaco e
  palavra de 2+ letras precisa vir de `design_copy`); IDs, chaves, format
  skeletons e rotulos de um token passam. `DESIGN.md` foi corrigido para dizer
  exatamente isso e documentar que `lib.rs`, `window.rs`, `live_open.rs` e
  internals do design system carregam erros de bootstrap fora do scanner de
  tela. `BANNED_COPY` continua igual ao contrato.

### Achado 5 (BAIXO) - docs/design-interfaces.md contraditorio

- Titulo e intro atualizados para SCRIPTORIUM (2026-12-29), com nota de
  supersessao apontando para a secao 9 e delimitando o que das secoes 1-8 segue
  valido (contratos funcionais 3-6) e o que e historico (mundo/paleta). Secoes
  2 e 8 marcadas como superseded by section 9; a frase da secao 1 sobre o shell
  do editor de cena foi alinhada ao shell preto/vellum atual.

### Achado 6 (processo)

- Commits novos separados: `ae569e8` (RED) e `66a57bb` (GREEN). Este arquivo de
  evidencia entra em commit proprio.

### Achado 7 (recomendado)

- (a) Scanner de cor: RED `ui_tokens::scanner_catches_eight_digit_hex_and_numeric_rgb`
  falhou (`8-digit hex literal not detected: []`). GREEN: `colour_literals`
  detecta hex de 6 e 8 digitos e `rgb(...)`/`rgba(...)` numericos; o teste
  `no_hex_colour_literals_outside_design_tokens` passou a usar esse scanner
  (0 ocorrencias em `src/`).
- (b) Icones: removido `unsafe from_utf8_unchecked` de `design_icons.rs`
  (substituido por `tsv_slice` const seguro com `split_at` + `str::from_utf8`);
  fallback `'\0'` de `Icon::glyph` virou `'?'` visivel e inalcancavel (teste
  `every_mapped_glyph_exists_in_the_ttf_cmap` le o `cmap` format 4/12 do TTF:
  495 codepoints PUA U+E900..U+EAEE, todos os 494 glifos distintos do TSV e os
  22 `Icon` presentes; os 496 nomes do TSV compartilham 494 codepoints, com
  sword/broadsword em U+E946 e outro par em U+E948).
- (c) Comentarios de modulo "ink-blue"/"cel-paper" corrigidos em
  `edit_frames.rs`, `live_field.rs`, `live_scene.rs`, `vfx_sidebar.rs`,
  `view.rs`, `workspace_view.rs` (grep vazio em `src/`).

### Gates da rodada 2 (saida real em `gates-round2.txt`)

```
cargo test -p editor-gpui: 3 + 6 + 6 + 7 + 6 + 9 passed (0 failed)
cargo check -p editor-gpui --features gpui: Finished
cargo test -p editor-gpui --features gpui: 5 + 6 + 6 + 7 + 6 + 9 passed
cargo fmt --check: exit 0
cargo clippy --all-targets -- -D warnings: Finished
cargo clippy -p editor-gpui --features gpui --all-targets -- -D warnings: Finished
cargo xtask arch-check: ok (435 arquivos Rust, 16 traits, 50 funcoes API)
cargo xtask token-budget: ok (llms.txt ~2264/3000, cycle ok 3/10, cycle fail 30/200, state 413/500, map 39/300, resume 82/400, error 42/150)
cargo tree -p app -e normal | grep -c gpui: 0
```

### Limitacoes da rodada 2

- O scanner de copy cobre modulos de tela; `lib.rs`, `window.rs`, `live_open.rs`,
  `live_backend.rs`, `frame_clock.rs` e `design_*.rs` ficam fora (erros de
  bootstrap E150, nomes de fonte e helpers). Escopo documentado em
  `tests/ui_copy.rs` e `DESIGN.md`.
- O scanner de cor e lexical (hex 6/8 digitos e `rgb`/`rgba` numericos); nomes
  de cor CSS ou strings `#rrggbb` sao copy/dado do palete do artista.
- A leitura do `cmap` do TTF no teste cobre format 4 e 12 (os presentes no
  pack); nao valida glifos desenhados, so o mapa de codepoints.
- Verificacao visual das 4 janelas GPUI continua local (comandos na secao 6).

## Correcoes pos-REPROVADO (rodada 3, QA_REPORT 96618e5)

Fecha R2-1 (ALTO, mutacao sobrevivente de wiring) e R2-2 (BAIXO, literais dos
stamps e limites de texto). R2-3 segue como limitacao documentada do scanner
lexical. Commits: `fa088fa` (RED: testes novos + call sites revertidos aos
mutantes e `STAMP_ERROR` trocado por `✗`) e `2e1afc0` (GREEN: wiring restaurado
e `STAMP_*` dentro de `TEXTS`). Logs:
`evidence/logs/frontend-ui-scriptorium/{red,green,gates}-round3.txt`. Escopo
intocado (`crates/live`, site, runtime, paleta de arte; zero dependencia nova).

### R2-1 - wiring das telas aos helpers de estado fixado por teste

Testes novos em `tests/ui_state.rs`:

- `state_helpers_are_wired_into_the_screens`: le `crates/editor-gpui/src` e
  exige `design_state::field_origin_color(` em
  `scene_inspector_components.rs`, `design_state::selection_border(` em
  `vfx_inspector.rs`, `design_state::diagnostic_head(` em `vfx_sidebar.rs` e
  `design_state::pending_row_text(` em `scene_pending.rs` (acumula todos os
  ausentes antes de falhar).
- `no_screen_module_paints_with_design_info`: varre os modulos de tela (mesmo
  escopo do `ui_copy`) e falha se qualquer linha de codigo usar `design::INFO`
  diretamente como tinta.

RED (`fa088fa`, com os call sites revertidos aos mutantes a1/b2/b1/c1 e
`STAMP_ERROR` = `✗`): `cargo test -p editor-gpui` falhou em 2 alvos
(`ui_state` 5 failed, `ui_copy` 1 failed). Saida real:

```
test contract_stamp_glyphs_are_in_texts_and_within_limits ... FAILED
contract stamp "[+]" missing from design_copy::TEXTS
test state_helpers_are_wired_into_the_screens ... FAILED
    "scene_inspector_components.rs must call design_state::field_origin_color(...)",
    "vfx_inspector.rs must call design_state::selection_border(...)",
    "vfx_sidebar.rs must call design_state::diagnostic_head(...)",
    "scene_pending.rs must call design_state::pending_row_text(...)",
test no_screen_module_paints_with_design_info ... FAILED
    "scene_inspector_components.rs:120: FieldOrigin::Preset => design::INFO,",
    "vfx_inspector.rs:131: design::INFO",
test every_contract_state_tone_emits_a_unique_glyph ... FAILED
  left: "✗"  right: "[x]"
test stamps_are_the_exact_contract_literals ... FAILED
```

GREEN (`2e1afc0`): call sites restaurados para os helpers e o mesmo teste passa
(`ui_state` 9/9, `ui_copy` 7/7). Prova de mutacao no HEAD GREEN, cada mutante
reaplicado e revertido com `git checkout --` (`gates-round3.txt`):

| Mutante | Resultado no HEAD GREEN |
|---|---|
| `MUT-a1` `scene_inspector_components.rs` volta a `match` com `FieldOrigin::Preset => design::INFO` | MORTO: `state_helpers_are_wired_into_the_screens` e `no_screen_module_paints_with_design_info` FAILED (`scene_inspector_components.rs:120: FieldOrigin::Preset => design::INFO,`), `ui_state` 7 passed / 2 failed |
| `MUT-b2` `vfx_sidebar.rs` troca `diagnostic_head` por `format!("{}: {}", ...)` | MORTO: `state_helpers_are_wired_into_the_screens` FAILED (`vfx_sidebar.rs must call design_state::diagnostic_head(...)`), `ui_state` 8 passed / 1 failed |
| `MUT-b1` `vfx_inspector.rs` troca `selection_border()` por `design::INFO` | MORTO: wiring + `design::INFO` FAILED (`vfx_inspector.rs:131: design::INFO`), `ui_state` 7 passed / 2 failed |
| `MUT-c1` `scene_pending.rs` troca `pending_row_text` por `format!("{old} -> {new}")` | MORTO: wiring FAILED (`scene_pending.rs must call design_state::pending_row_text(...)`), `ui_state` 8 passed / 1 failed |
| `MUT-extra` `STAMP_ERROR` de `"[x]"` para `"✗"` (U+2717) | MORTO: `ui_copy` 5 passed / 2 failed (`contract_stamp_glyphs_are_in_texts_and_within_limits`, `ui_texts_are_centralised_and_obey_the_copy_limits`) e `ui_state` 6 passed / 3 failed (`left: "✗" right: "[x]"`) |

Working tree restaurado e limpo depois dos mutantes (so
`?? evidence/logs/backend-live-bw/`, de outro dono).

### R2-2 - literais exatos dos stamps e limites de texto

- `tests/ui_state.rs`: `stamps_are_the_exact_contract_literals` afirma
  `STAMP_OK == "[+]"`, `STAMP_ERROR == "[x]"`, `STAMP_WARN == "[!]"`,
  `STAMP_INFO == "[i]"`, `STAMP_CHANGE == "[~]"`, `STAMP_NEW == "[*]"`,
  `STAMP_LIVE == "[>]"`, `STAMP_PAUSED == "[||]"`.
  `every_contract_state_tone_emits_a_unique_glyph` compara `tone_glyph` com
  literais (`"[+]"`, `"[x]"`, `"[!]"`, `"[i]"`, `"[~]"`) e nao mais com as
  constantes; `diagnostic_card_head_carries_error_glyph` exige prefixo `"[x]"`
  literal e `pending_row_carries_change_glyph` exige `"[~]"` literal.
- `design_copy.rs`: os 8 `STAMP_*` saíram das constantes soltas e entraram na
  macro `copy_texts!`, logo entram em `TEXTS` e passam pelas regras de
  `ui_texts_are_centralised_and_obey_the_copy_limits` (ASCII 7-bit, <= 28
  chars, sem `.` final, sem click/press/you/your, sem duplicatas).
- `tests/ui_copy.rs`: `contract_stamp_glyphs_are_in_texts_and_within_limits`
  exige os 8 literais do contrato em `TEXTS` e dentro dos limites.

### Gates da rodada 3 (saida real em `gates-round3.txt`)

```
cargo test -p editor-gpui: 3 + 6 + 7 + 7 + 9 + 9 passed (0 failed; 41 total)
cargo check -p editor-gpui --features gpui: Finished
cargo test -p editor-gpui --features gpui: 5 + 6 + 7 + 7 + 9 + 9 passed
cargo fmt --check: exit 0
cargo clippy --all-targets -- -D warnings: Finished
cargo clippy -p editor-gpui --features gpui --all-targets -- -D warnings: Finished
cargo xtask arch-check: ok (435 arquivos Rust, 16 traits, 50 funcoes API)
cargo xtask token-budget: ok (llms.txt ~2264/3000; cycle 3/10 e 30/200; state 413/500; map 39/300; resume 82/400; error 42/150)
cargo test (workspace): 154 binarios ok, 497 passed, 0 failed, 11 ignored, EXIT=0
cargo tree -p app -e normal | grep -c gpui: 0
```

### Limitacoes da rodada 3

- O teste de wiring e lexical (padrao do repo, igual a
  `ui_icons::font_is_registered_before_every_window_opens` e
  `ui_ascii::ascii_art_is_used_in_the_screens`): exige a chamada qualificada
  `design_state::<helper>(` no arquivo da tela e proibe `design::INFO` em
  modulos de tela; nao executa a janela GPUI.
- R2-3 permanece: o scanner de cor e lexical (hex 6/8 e `rgb`/`rgba`
  numericos; nao cobre hex de 3/4 digitos, `hsl(...)` ou nome de cor CSS; hoje
  0 ocorrencias em `src/`).
- Verificacao visual das 4 janelas GPUI continua local (comandos na secao 6).
