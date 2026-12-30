APROVADO em 2026-12-29 (rodada 3). Revisor: QA / Independent Reviewer (agente independente).

# QA_REPORT (rodada 3): Genflust Engine / SCRIPTORIUM, re-auditoria final

Rodadas anteriores: rodada 1 (`0419fd4`, REPROVADO por contraste/estado/copy/doc), rodada 2 (`96618e5`,
REPROVADO por mutantes de wiring sobreviventes). Comandos e saidas completos desta rodada:
`evidence/reviewer-scriptorium.md` secao 8.

## Escopo auditado

- Branch local `eng/ui-tecno-medieval`, sem push/PR/release.
- Commits novos auditados: `96618e5..b0c95f0` (`fa088fa` RED, `2e1afc0` GREEN, `b0c95f0` evidencias).
- Diff: `crates/editor-gpui/src/design_copy.rs` (stamps dentro de `copy_texts!`), 4 telas
  (`scene_inspector_components.rs`, `scene_pending.rs`, `vfx_inspector.rs`, `vfx_sidebar.rs`), `tests/ui_state.rs`,
  `tests/ui_copy.rs`, `evidence/**`. Nenhum outro arquivo (live/site/runtime/Cargo intactos).
- Criterios: `ACCEPTANCE_CRITERIA.md` (AC-1..AC-10), `contracts/ui-contracts.md`; correcoes R2-1 e R2-2 da
  rodada 2.

## Correcoes da rodada 2: conferencia

| # | Correcao | Status | Evidencia |
|---|---|---|---|
| R2-1 (ALTO) | Teste de wiring lendo os `.rs`: exige os 4 helpers nas telas e proibe `design::INFO` como tinta em modulo de tela | fechado | `tests/ui_state.rs:116-172`: `state_helpers_are_wired_into_the_screens` exige `design_state::field_origin_color(`, `design_state::selection_border(`, `design_state::diagnostic_head(`, `design_state::pending_row_text(` nos 4 arquivos; `no_screen_module_paints_with_design_info` varre modulos de tela (mesmo escopo de `ui_copy`) e falha em qualquer linha de codigo com `design::INFO`. RED real em `fa088fa` (call sites revertidos ao comportamento antigo): 5 falhas em `ui_state` incl. `scene_inspector_components.rs:120: FieldOrigin::Preset => design::INFO,`; GREEN em `2e1afc0` restaura os 4 helpers. Mutantes a1 e b2 reaplicados por mim: mortos (ver Mutacao). |
| R2-2 (BAIXO) | Literais exatos dos stamps da secao 6 e `STAMP_*` nos limites de TEXTS | fechado | `design_copy.rs:45-52`: os 8 `STAMP_*` entraram em `copy_texts!` (logo em `TEXTS`, com validacao ASCII, <= 28, sem `.` final, sem duplicatas); `tests/ui_state.rs:28-37` `stamps_are_the_exact_contract_literals` afirma `[+] [x] [!] [i] [~] [*] [>] [||]`; `ui_state` passou a comparar `tone_glyph`/prefixos com literais; `tests/ui_copy.rs:88-100` `contract_stamp_glyphs_are_in_texts_and_within_limits`. Mutante `STAMP_ERROR -> "✗"` reaplicado por mim: morto. |
| R2-3 (BAIXO) | Scanner de cor lexical (hex 6/8 e `rgb`/`rgba` numericos) | mantido como limitacao documentada | Nao cobre hex de 3/4 digitos, `hsl(...)` ou nome de cor CSS; 0 ocorrencias hoje em `src/` (grep). Nao bloqueia (documentado em DESIGN.md/evidence). |

## Evidencias reconferidas (rodada 3, HEAD `b0c95f0`)

| Item | Comando | Resultado real |
|---|---|---|
| Workspace | `cargo test --workspace` | EXIT=0; 497 passed; 0 failed; 11 ignored (127 blocos) |
| Editor contrato | `cargo test -p editor-gpui` | EXIT=0; lib 3 + ui_ascii 6 + ui_copy 7 + ui_icons 7 + ui_state 9 + ui_tokens 9 = 41 passed |
| Editor GPUI check | `cargo check -p editor-gpui --features gpui` | EXIT=0 |
| Editor GPUI test | `cargo test -p editor-gpui --features gpui` | EXIT=0; 5 + 6 + 7 + 7 + 9 + 9 = 46 passed |
| Live | `cargo test -p live` | EXIT=0; 3 + 3 + 8 + 5 = 19 passed |
| App regressao | `cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra` | EXIT=0; 9 + 3 + 3 = 15 passed |
| fmt | `cargo fmt --check` | EXIT=0 |
| clippy | `cargo clippy --all-targets -- -D warnings` | EXIT=0 |
| arch-check | `cargo xtask arch-check` | EXIT=0; `ok (435 arquivos Rust, 16 traits, 50 funções API, 0 gerados excluídos)` |
| token-budget | `cargo xtask token-budget` | EXIT=0; `ok` (llms 2264/3000; cycle 3/10 e 30/200; state 413/500; map 39/300; resume 82/400; error 42/150) |
| tree sem GPUI | `cargo tree -p app -e normal` | EXIT=0; `grep -i gpui` = 0 linhas (68 pacotes) |
| Escopo | `git diff 96618e5..HEAD --stat -- crates/live site Cargo.toml Cargo.lock crates/app crates/gfx crates/editor-core kits examples` | vazio (0 arquivos) |
| R1 | `wc -l` | `design_copy.rs` 265, `ui_state.rs` 195, `ui_copy.rs` 265; demais inalterados desde a rodada 2 (todos <= 300; arch-check ok) |
| Ordem teste -> codigo | `git log --name-status 96618e5..HEAD` | `fa088fa` (testes + call sites no estado antigo) antes de `2e1afc0` (GREEN); `b0c95f0` so evidencia |
| Evidencia do dev | `red-round3.txt`, `green-round3.txt`, `gates-round3.txt` | RED com falhas reais de wiring/stamp; GREEN 41 passed; gates batem com a minha execucao |

## Cobertura dos criterios (rodada 3)

| Criterio | Teste/verificacao | Status | Observacao |
|---|---|---|---|
| AC-1 | `ui_tokens` (9), `ui_palette` (5); scanner hex 6/8 + rgb/rgba | comprovado | rodadas 1-2: mutantes A/B/D/E mortos; 0 literais de cor fora dos tokens |
| AC-2 | `ui_tokens::required_pairs_meet_wcag_contrast`, `ink_text_on_ink...`; `ui_palette` default/AA | comprovado | pares exigidos + pares de uso real em `ui_state` (Tone AA, `field_origin_color` em SURFACE, `selection_border` em ELEVATED/SURFACE) |
| AC-3 | `ui_ascii` (6) + uso nas telas | comprovado | inalterado desde a rodada 1 |
| AC-4 | `ui_icons` (7, inclui cmap TTF) + verificacao independente | comprovado | 496 TSV == CSS; 495 PUA no cmap; 0 glifos ausentes; `unsafe` removido; `add_fonts` antes da janela com `E150` |
| AC-5 | `ui_copy` (7): banidas, limites de TEXTS (agora inclui stamps), scanner de prosa em telas | comprovado | mutante C morto na rodada 2; `DESIGN.md` corrigido; telas usam `copy::*` |
| AC-6 | `ui_state` (9): Tone AA, glifos unicos, stamps literais, diagnostico `[x]`, pending `[~]`, field origin, selection border, **wiring nos 4 arquivos**, proibicao de `design::INFO` em tela | comprovado | mutantes a1, a2, b1, b2 e extra mortos (rodadas 2-3); estado nunca so por cor com teste de helper + wiring |
| AC-7 | `check/test --features gpui`; suites de estado; inspecao | comprovado | 46 testes com gpui; telas compilam usando os helpers; layout/controles/atalhos preservados; regressao de contraste/glifo coberta pelo teste de wiring. Limite conhecido: janelas GPUI sem screenshot automatico (conferencia visual local do dono) |
| AC-8 | `ui_palette` (5), `app` phase5/6/8 (15), `live --out` 2x | comprovado | 32 indices do contrato, builtins, warnings vazio; PNG 640x360 P/B deterministico |
| AC-9 | grep documental + leitura | comprovado | `DESIGN.md` (schema, tokens, scriptorium, copy, stamps), `docs/design-interfaces.md` secao 9 + nota de supersessao, `.impeccable`, `docs/licencas.md`, `AGENTS.md` |
| AC-10 | gates acima | comprovado | todos EXIT=0; evidencias versionadas; `QA_REPORT.md` final |

## Mutation testing (rodada 3, reaplicado por mim)

| # | Mutante | Comando | Resultado |
|---|---|---|---|
| a1 | CALL SITE `scene_inspector_components.rs` volta ao `match` com `FieldOrigin::Preset => design::INFO` sobre `SURFACE` | `cargo check -p editor-gpui --features gpui`; `cargo test -p editor-gpui --test ui_state` | MORTO: CHECK_EXIT=0; TEST_EXIT=101; 2 failed: `state_helpers_are_wired_into_the_screens` (`scene_inspector_components.rs must call design_state::field_origin_color(...)`) e `no_screen_module_paints_with_design_info` (`scene_inspector_components.rs:120: FieldOrigin::Preset => design::INFO,`) |
| b2 | CALL SITE `vfx_sidebar.rs` troca `diagnostic_head` por `format!("{}: {}", ...)` | `cargo check -p editor-gpui --features gpui`; `cargo test -p editor-gpui --test ui_state` | MORTO: CHECK_EXIT=0; TEST_EXIT=101; 1 failed: `state_helpers_are_wired_into_the_screens` (`vfx_sidebar.rs must call design_state::diagnostic_head(...)`) |
| extra | `STAMP_ERROR` `"[x]"` -> `"✗"` (U+2717) em `design_copy.rs` | `cargo test -p editor-gpui` | MORTO: TEST_EXIT=101; `ui_copy` 2 failed (`contract_stamp_glyphs_are_in_texts_and_within_limits`, `ui_texts_are_centralised_and_obey_the_copy_limits`) |
| a2/b1/c/d/e | mutantes das rodadas 1-2 (helper de contraste, helper de glifo, prosa em tela, hex 8 digitos, paleta cromatica) | vistos nas rodadas 1-2; testes inalterados | seguem mortos (codigo/testes dessas areas sem mudanca desde entao) |

Todos revertidos com `git checkout --`; working tree final: somente `?? evidence/logs/backend-live-bw/`.

## Achados

Nenhum achado critico, alto, medio ou baixo aberto nesta rodada.

- R2-3 permanece como limitacao conhecida e documentada (scanner de cor lexical: hex 6/8 e `rgb`/`rgba`
  numericos; nao cobre hex 3/4, `hsl(...)` ou nome de cor CSS; 0 ocorrencias hoje).
- O teste de wiring e lexical (mesmo padrao de `ui_icons::font_is_registered_before_every_window_opens` e
  `ui_ascii::ascii_art_is_used_in_the_screens`): exige a chamada qualificada `design_state::<helper>(` no
  arquivo da tela e proibe `design::INFO` em modulo de tela; nao abre janela GPUI.

## Teste exploratorio e limitacoes

- Headless re-executado no HEAD: `engine live --frames 2 --out out/live.png` 2x no Bomberman (copia scratch),
  640x360 RGB, sha256 identico `311b8f5f...e8e8e` nas duas rodadas e igual as rodadas 1-2 (6 cores,
  0 cromaticos verificado por decode independente na rodada 2; `crates/live` intocado desde entao).
- Limite conhecido (nao e regressao): janelas GPUI nao tem screenshot automatico em CI headless. O dono deve
  abrir localmente e conferir visualmente as 4 superficies:
  `cargo run -p app --features editor -- live --window`,
  `cargo run -p app --features editor -- edit sprite tiles`,
  `cargo run -p app --features editor -- edit vfx explosion`,
  `cargo run -p app --features editor -- edit scene level1`.
- `evidence/logs/backend-live-bw/` permanece untracked (decisao registrada na rodada 1: ruido local; resumo
  auditavel em `evidence/backend-live-bw.md`).

## Correcoes obrigatorias

Nenhuma. Entrega aprovada para o proximo passo do dono: conferencia visual local das janelas GPUI e, com OK
do dono, push/PR e CI Ubuntu+Windows (o Reviewer nao faz push, PR ou release).
