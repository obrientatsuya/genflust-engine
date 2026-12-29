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
