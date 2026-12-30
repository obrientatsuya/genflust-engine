REPROVADO em 2026-12-29 (rodada 2). Revisor: QA / Independent Reviewer (agente independente).

# QA_REPORT (rodada 2): Genflust Engine / SCRIPTORIUM, re-auditoria pos-REPROVADO

Relatorio da rodada 1: commit `0419fd4`. Detalhe de comandos e saidas: `evidence/reviewer-scriptorium.md`
(secoes 1-6 da rodada 1 e secao 7 da rodada 2).

## Escopo auditado

- Branch local `eng/ui-tecno-medieval`, sem push/PR/release.
- Commits novos auditados: `0419fd4..e2a2f92` (`ae569e8` RED, `66a57bb` GREEN, `e2a2f92` evidencias).
- Criterios: `ACCEPTANCE_CRITERIA.md` (AC-1..AC-10), `contracts/ui-contracts.md`, `QA_REPORT.md` da
  rodada 1 (correcoes obrigatorias 1-5 e recomendados 6-8).

## Correcoes da rodada 1: conferencia item a item

| # (rodada 1) | Correcao exigida | Status | Evidencia |
|---|---|---|---|
| 1 (ALTO) | `FieldOrigin::Preset` legivel sobre `SURFACE` | fechado no codigo; teste so no helper | `design_state.rs:68-75` mapeia `Explicit -> TEXT`, `Preset -> TEXT_MUTED`, `SchemaDefault -> TEXT_FAINT`; `scene_inspector_components.rs:118` chama `field_origin_color`; `ui_state::field_origin_labels_read_on_surface` passa (TEXT_MUTED em SURFACE >= 4.5:1). Mutacao do call site sobrevive (Achado R2-1) |
| 2 (MEDIO) | borda do keyframe selecionado >= 3:1 | fechado no codigo; teste so no helper | `design_state.rs:77-79` `selection_border() = TEXT`; `vfx_inspector.rs:131` usa o helper; `ui_state::selected_keyframe_border_reads_on_elevated_and_surface` passa (TEXT em ELEVATED/SURFACE >= 3:1) |
| 3 (MEDIO) | `[x]` nos cards de diagnostico, `[~]` no pending; teste de Tone/stamp | fechado no codigo; teste so nos helpers | `design_state.rs:82-89` `diagnostic_head` prefixa `STAMP_ERROR`, `pending_row_text` prefixa `STAMP_CHANGE`; `vfx_sidebar.rs:250` e `scene_pending.rs:73` usam os helpers; `ui_state` (6 testes) cobre pares AA, glifos unicos e prefixo. Mutacao do call site sobrevive (Achado R2-1) |
| 4 (MEDIO) | copy centralizada em `design_copy.rs`, scanner de prosa, `DESIGN.md` corrigido | fechado | `design_copy.rs` (262 linhas) com macro `copy_texts!` gerando consts + `TEXTS`; telas migradas (`copy::*`); `ui_copy::screen_literals_with_prose_must_live_in_design_copy` falha em prosa literal em modulo de tela (mutante C morto); `DESIGN.md:147-159` corrigido e documenta exclusoes (`lib.rs`, `window.rs`, `live_open.rs`, `design_*`) |
| 5 (BAIXO) | `docs/design-interfaces.md` sem contradicao | fechado | titulo e intro agora SCRIPTORIUM (2026-12-29), nota de supersessao no topo, secoes 2 e 8 marcadas "superseded by section 9", secao 1 alinhada ao shell preto/vellum |
| 6 | commits RED/GREEN separados | fechado | `ae569e8` (testes + seam `design_state.rs` com comportamento antigo: `Preset => INFO`, `selection_border() = INFO`, sem glifos) antes de `66a57bb` (fixes). RED real no log: `origin Preset ink 0xFFFFFF on SURFACE = 1.12:1`, `selection border 0xFFFFFF on ELEVATED = 1.25:1`, `diagnostic head "E160: bad value" must start with "[x]"`, `pending row "1 -> 2" must start with "[~]"`, `UI prose literals outside design_copy.rs`, `8-digit hex literal not detected: []`. Unica alteracao de teste entre RED e GREEN: implementacao do scanner `colour_literals` em `ui_tokens.rs` (nada enfraquecido) |
| 7a | scanner de hex 8 digitos e rgb/rgba numerico | fechado | `ui_tokens::scanner_catches_eight_digit_hex_and_numeric_rgb` + `colour_literals`; `no_hex_colour_literals_outside_design_tokens` usa o scanner novo; mutante D morto; grep manual: 0 hex/rgb fora dos tokens |
| 7b | cmap do TTF no teste; sem `unsafe`/fallback `\0` | fechado | `ui_icons::every_mapped_glyph_exists_in_the_ttf_cmap` (parser format 4/12); `design_icons.rs` sem `unsafe` (`tsv_slice` com `str::from_utf8`), fallback `'?'` visivel. Verificacao independente (node): 496 nomes TSV, 494 codepoints distintos em U+E900..U+EAEE, 495 PUA no cmap, 0 glifos do TSV ausentes no cmap (2 pares compartilham codepoint: `sword`/`broadsword` U+E946, `broken-bottle`/`broken-heart` U+E948) |
| 7c / 8 | comentarios "ink-blue"/"cel-paper" limpos | fechado | `grep -rn "ink-blue\|cel-paper" crates/editor-gpui/src` = 0 linhas |

## Evidencias reconferidas (rodada 2, HEAD `e2a2f92`)

| Item | Comando | Resultado real |
|---|---|---|
| Workspace | `cargo test --workspace` | EXIT=0; 493 passed; 0 failed; 11 ignored (127 blocos) |
| Editor contrato | `cargo test -p editor-gpui` | EXIT=0; 3 + 6 + 6 + 7 + 6 + 9 = 37 passed |
| Editor GPUI check | `cargo check -p editor-gpui --features gpui` | EXIT=0 |
| Editor GPUI test | `cargo test -p editor-gpui --features gpui` | EXIT=0; 5 + 6 + 6 + 7 + 6 + 9 = 42 passed |
| Live | `cargo test -p live` | EXIT=0; 3 + 3 + 8 + 5 = 19 passed |
| App regressao | `cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra` | EXIT=0; 9 + 3 + 3 = 15 passed |
| fmt | `cargo fmt --check` | EXIT=0 |
| clippy | `cargo clippy --all-targets -- -D warnings` | EXIT=0 |
| arch-check | `cargo xtask arch-check` | EXIT=0; `ok (435 arquivos Rust, 16 traits, 50 funções API, 0 gerados excluídos)` |
| token-budget | `cargo xtask token-budget` | EXIT=0; `ok` (llms 2264/3000; cycle 3/10 e 30/200; state 413/500; map 39/300; resume 82/400; error 42/150) |
| tree sem GPUI | `cargo tree -p app -e normal` | EXIT=0; `grep -i gpui` = 0 linhas (68 pacotes) |
| Escopo | `git diff 0419fd4..HEAD --stat -- crates/live site Cargo.toml Cargo.lock crates/app crates/gfx crates/editor-core kits examples` | vazio (nada fora de `crates/editor-gpui`, `DESIGN.md`, `docs/design-interfaces.md`, `evidence/`) |
| R1 | `wc -l` nos arquivos novos/alterados | `design_copy.rs` 262, `design_state.rs` 89, `design_icons.rs` 171, `design_widgets.rs` 155, `ui_copy.rs` 251, `ui_icons.rs` 260, `ui_state.rs` 97, `ui_tokens.rs` 266; todos <= 300 |
| Ordem teste -> codigo | `git log --name-status 0419fd4..HEAD` | `ae569e8` (testes) antes de `66a57bb` (fixes); `git diff ae569e8 66a57bb -- tests/` so mexe no scanner de `ui_tokens.rs` |
| Asset de icones | sha256 + parser CSS->TSV + cmap (node) | sha256 `0e6bb471...bcde9a`, 148988 bytes; CSS 496 == TSV 496; 495 PUA no cmap; 0 ausentes |
| Exploratorio headless | `engine live --frames 2 --out out/live.png` 2x no Bomberman | 640x360 RGB; sha256 identico `311b8f5f...e8e8e`; 6 cores, 0 pixels cromaticos, 0 fora da `LIVE_PALETTE` |

## Cobertura dos criterios (rodada 2)

| Criterio | Teste/verificacao | Status | Observacao |
|---|---|---|---|
| AC-1 | `ui_tokens` (9), `ui_palette` (5); scanner hex 6/8 + rgb/rgba | comprovado | mutantes D e E mortos; 0 literais de cor fora dos tokens |
| AC-2 | `ui_tokens::required_pairs_meet_wcag_contrast`, `ink_text_on_ink...`; `ui_palette` default/AA | comprovado para os pares exigidos | pares de uso real agora tambem cobertos por `ui_state` nos helpers (ver Achado R2-1 para wiring) |
| AC-3 | `ui_ascii` (6) + uso nas telas | comprovado | inalterado desde a rodada 1; gates verdes |
| AC-4 | `ui_icons` (7, inclui cmap do TTF) + verificacao independente | comprovado | `unsafe` removido; fallback visivel; cmap 495 PUA / 494 distintos |
| AC-5 | `ui_copy` (6): banidas, limites de `TEXTS`, scanner de prosa em telas | comprovado | mutante C morto; telas usam `copy::*`; `DESIGN.md` atualizado; `design_copy.rs` 262 linhas |
| AC-6 | `ui_state` (6): pares AA por Tone, glifos unicos, stamps `[x]`/`[~]`, campo/pending/borda; inspecao | parcial (lacuna de wiring) | helpers corretos e testados; mutar os call sites (`scene_inspector_components.rs:118`, `vfx_sidebar.rs:250`) sobrevive a suite (Achado R2-1); literais dos glifos do contrato nao fixados (Achado R2-2) |
| AC-7 | `check/test --features gpui`, suites de estado, inspecao | parcial (lacuna de wiring) | compila e passa; telas usam os helpers corretos no codigo; mesma lacuna de teste de call site do Achado R2-1; janelas GPUI sao verificacao visual local do dono |
| AC-8 | `ui_palette` (5), `app` phase5/6/8 (15), `live --out` 2x | comprovado | inalterado desde a rodada 1; PNG deterministico identico |
| AC-9 | grep documental + leitura | comprovado | `DESIGN.md` corrigido; `docs/design-interfaces.md` com titulo SCRIPTORIUM e nota de supersessao; `.impeccable`, `docs/licencas.md`, `AGENTS.md` seguem ok |
| AC-10 | gates acima | comprovado | todos EXIT=0; evidencias da rodada 2 em `evidence/frontend-ui-scriptorium.md` + logs versionados; RED/GREEN separados |

## Mutation testing (rodada 2)

| # | Mutante | Comando | Resultado |
|---|---|---|---|
| a1 | CALL SITE `scene_inspector_components.rs` volta a `design::INFO` sobre `SURFACE` | `cargo check -p editor-gpui --features gpui`; `cargo test -p editor-gpui` | **SOBREVIVEU**: CHECK_EXIT=0, TEST_EXIT=0, 37 passed (0 failed) |
| a2 | HELPER `design_state.rs` `field_origin_color(Preset) -> INFO` | `cargo test -p editor-gpui --test ui_state` | morto: `origin Preset ink 0xFFFFFF on SURFACE = 1.12:1 < 4.5` |
| b1 | HELPER `design_state.rs` `diagnostic_head` sem `STAMP_ERROR` | `cargo test -p editor-gpui --test ui_state` | morto: `diagnostic head "E160: bad value" must start with "[x]"` |
| b2 | CALL SITE `vfx_sidebar.rs` sem `diagnostic_head` (format cru) | `cargo check -p editor-gpui --features gpui`; `cargo test -p editor-gpui` | **SOBREVIVEU**: CHECK_EXIT=0, TEST_EXIT=0, 37 passed |
| c | prosa `"edit the file and save it"` inserida em `scene_chrome.rs` | `cargo test -p editor-gpui --test ui_copy` | morto: `UI prose literals outside design_copy.rs` |
| d | hex de 8 digitos `0x132A46FF` inserido em `design_state.rs` | `cargo test -p editor-gpui --test ui_tokens` | morto: `hex colour literals outside design_tokens.rs` |
| e | `LIVE_PALETTE[4] = (0xBD,0xBD,0xBE)` cromatico | `cargo test -p live --test ui_palette` | morto: `indice 4 cromatico (#BDBDBE)` + `pixel cromatico #BDBDBE no PNG headless` |
| extra | `STAMP_ERROR` `"[x]"` -> `"✗"` (U+2717) | `cargo test -p editor-gpui` | **SOBREVIVEU**: TEST_EXIT=0, 37 passed (Achado R2-2) |

Todos os mutantes foram revertidos com `git checkout --`; working tree final: so `?? evidence/logs/backend-live-bw/`.

## Achados (rodada 2)

| # | Severidade | Arquivo:linha | Achado | Como reproduzir | Dono |
|---|---|---|---|---|---|
| R2-1 | ALTO (mutacao sobrevivente em caminho critico) | `crates/editor-gpui/tests/ui_state.rs:53-97`; call sites `scene_inspector_components.rs:118`, `vfx_inspector.rs:131`, `vfx_sidebar.rs:250`, `scene_pending.rs:73` | Os testes da rodada 2 cobrem so os helpers puros de `design_state.rs`; nenhum teste fixa que as telas chamam esses helpers. Mutar o call site do achado ALTO da rodada 1 (`FieldOrigin` de volta para `design::INFO` sobre `SURFACE`) ou remover `diagnostic_head` em `vfx_sidebar.rs` compila (`--features gpui`) e passa 37/37 testes default: a regressao de contraste/glifo que reprovou a rodada 1 pode voltar sem nenhum teste falhar (foi exatamente o que os mutantes a1 e b2 do pedido deviam pegar). | Reaplicar os mutantes a1/b2 (ver `evidence/reviewer-scriptorium.md` secao 7) e rodar `cargo test -p editor-gpui`: tudo verde | Frontend |
| R2-2 | BAIXO | `crates/editor-gpui/src/design_copy.rs:38-45`; `crates/editor-gpui/tests/ui_state.rs:24-49`; `crates/editor-gpui/tests/ui_copy.rs:58-86` | `STAMP_*` ficaram fora de `TEXTS` (o macro `copy_texts!` nao os inclui) e nenhum teste afirma os literais do contrato secao 6 (`[+] [x] [!] [i] [~] [*] [>] [||]`): `ui_state` compara `tone_glyph` com as proprias constantes. Trocar `STAMP_ERROR` para `"✗"` (nao-ASCII) passa toda a suite (mutante extra sobreviveu). | Trocar `STAMP_ERROR` por `"✗"` e rodar `cargo test -p editor-gpui` (37 passed) | Frontend |
| R2-3 | BAIXO (informativo) | `crates/editor-gpui/tests/ui_tokens.rs:215-266` | O scanner de cor e lexical: pega hex de 6/8 digitos e `rgb(`/`rgba(` numericos, mas nao hex de 3/4 digitos (ex.: `0xFFF`), `hsl(...)` ou nome de cor CSS. Hoje nao ha ocorrencia (grep). Documentado como limitacao no evidence. | `grep -rnE "0x[0-9A-Fa-f]{3,4}\b|hsl\(" crates/editor-gpui/src` (0 fora dos tokens/paleta) | Frontend |

## Teste exploratorio e limitacoes

- Re-executado o charter headless da rodada 1 no HEAD da rodada 2: `engine live --frames 2 --out out/live.png`
  no Bomberman (copia scratch) 2x: 640x360 RGB, sha256 identico `311b8f5f...e8e8e` (igual a rodada 1),
  6 cores, 0 pixels cromaticos, 0 cores fora da `LIVE_PALETTE`. `crates/live` intocado.
- Janelas GPUI continuam sem screenshot automatico em CI headless; o dono deve abrir localmente:
  `cargo run -p app --features editor -- live --window`, `... -- edit sprite tiles`,
  `... -- edit vfx explosion`, `... -- edit scene level1`. Foi por isso que os mutantes a1/b2 (codigo
  `cfg(gpui)`) nao sao pegos por teste de runtime default.
- `evidence/logs/backend-live-bw/` segue untracked por decisao da rodada 1 (ruido local; resumo auditavel em
  `evidence/backend-live-bw.md`).

## Correcoes obrigatorias (REPROVADO)

1. Frontend: fixar o wiring das telas aos helpers de estado (fecha R2-1 e os mutantes a1/b2). Opcao alinhada ao
   padrao do repo (como `ui_icons::font_is_registered_before_every_window_opens` e
   `ui_ascii::ascii_art_is_used_in_the_screens`): teste em `ui_state.rs` que le os `.rs` de
   `crates/editor-gpui/src` e exige que `scene_inspector_components.rs` use
   `design_state::field_origin_color`, `vfx_inspector.rs` use `selection_border`, `vfx_sidebar.rs` use
   `diagnostic_head`, `scene_pending.rs` use `pending_row_text`, e que nenhum modulo de tela use
   `design::INFO` diretamente como tinta. Alternativa: testes de call site compilados com
   `--features gpui`. Criterio de aceite: reaplicar a1 e b2 e ver os testes falharem (RED), depois GREEN.
2. Frontend (recomendado, junto da correcao 1): fechar R2-2: afirmar em `ui_state`/`ui_copy` os literais exatos
   da secao 6 (`[+]`, `[x]`, `[!]`, `[i]`, `[~]`, `[*]`, `[>]`, `[||]`) e reincluir `STAMP_*` nos limites de
   texto (ASCII, <= 28, sem `.` final). R2-3 e limitacao documentada, nao bloqueia.

Todo o resto da entrega esta correto no HEAD: as 5 correcoes obrigatorias da rodada 1 e os recomendados 7-8
foram de fato aplicados, os gates estao verdes e o escopo esta intacto. Reprovado apenas pela lacuna de teste
de wiring (R2-1) apontada pela mutacao.
