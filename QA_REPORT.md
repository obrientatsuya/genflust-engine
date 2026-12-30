REPROVADO em 2026-12-29. Revisor: QA / Independent Reviewer (agente independente).

# QA_REPORT: Genflust Engine / SCRIPTORIUM (redesign da interface em P/B + ASCII + icones + texto-affordance)

Detalhe bruto de comandos e saidas: `evidence/reviewer-scriptorium.md`.

## Escopo auditado

- Tasks: `tasks/backend-task.md`, `tasks/frontend-task.md` (plano `IMPLEMENTATION_PLAN.md`).
- Diff/commits: `895b011..ae14793` na branch local `eng/ui-tecno-medieval` (sem push/PR/release).
  Plano `a4aaada`; Backend `d4e038a..f6cc8b2`; Frontend `adacdf0..ae14793`.
- Criterios: `ACCEPTANCE_CRITERIA.md` (AC-1..AC-10, N-1..N-9, E-1..E-5, NF-1..NF-5); contrato
  `contracts/ui-contracts.md`.

## Evidencias conferidas

| Item | Fonte | Conferido? | Observacao |
|---|---|---|---|
| RED existe e falhou pelo motivo certo (Backend) | `evidence/logs/backend-live-bw/log-red-ui_palette.txt`, `log-red-aa-threshold.txt` | sim | falhas de assercao reais (`indice 0 cromatico (#EDF2F5)`, `par accent 4.31:1`, `par text abaixo de 4.5:1 deveria avisar: []`) |
| RED existe e falhou pelo motivo certo (Frontend) | `evidence/logs/frontend-ui-scriptorium/red-tests.txt` | sim (log), ordem git nao | `0x132A46 is chromatic`, `4.15:1`, 21 frases banidas em `src/`, `TEXTS got 0 entries`, TTF/TSV ausentes; mas testes e impl estao no mesmo commit `adacdf0` (Achado 6) |
| Ordem teste -> implementacao no git | `git log --oneline --name-status 895b011..HEAD` | parcial | Backend: RED `d4e038a`/`bd66af3` antes de `f433aef`/`55d8696`. Frontend: commit unico `adacdf0` |
| GREEN real (rodado de novo) | `cargo test --workspace` | sim | EXIT=0; 483 passed; 0 failed; 11 ignored |
| Suites por crate | `cargo test -p editor-gpui` / `-p live` / `-p app --test ...` | sim | 27 / 19 / 15 passed; `--features editor` phase7+phase8: 11 passed |
| GPUI compila e testa | `cargo check -p editor-gpui --features gpui`; `cargo test -p editor-gpui --features gpui` | sim | EXIT=0; 29 passed (lib 5 + contratos 24) |
| Gates | `fmt --check`, `clippy --all-targets -- -D warnings`, `xtask arch-check`, `xtask token-budget`, `cargo tree -p app -e normal` | sim | todos EXIT=0; arch-check 434 arquivos/16 traits/50 API; budget ok; `gpui` ausente na arvore normal |
| Sem dependencia nova | `git diff 895b011..HEAD -- Cargo.toml Cargo.lock` | sim | 0 linhas |
| Fora de escopo intocado | `git diff --stat -- site` | sim | 0 arquivos; runtime/jogo e paleta de arte sem mudanca (`crates/live/src/palette.rs` e do escopo) |
| Contrato frontend/backend | `contracts/ui-contracts.md` + `ui_tokens.rs`, `ui_palette.rs` | sim | 32 indices e 35 tokens batem com as tabelas; sem hex solto fora de `design_tokens.rs`/`design_icons.rs` |
| Assets de icone | sha256 + parser CSS->TSV + cmap do TTF (independentes) | sim | sha256 `0e6bb471...bcde9a`, 148988 bytes; CSS 496 == TSV 496; TTF cmap contem os 496 codepoints; 22 `Icon` no TSV; `add_fonts` antes de `open_window` em `window.rs`/`live_open.rs` com erro explicito `E150` |
| Mutation testing | 6 mutantes manuais em `design_tokens.rs`, `design_shell.rs`, `design_ascii.rs`, `palette.rs`, `theme.rs` | sim | 6/6 mortos (detalhe abaixo); porem bug semantico de token sobreviveu a suite (Achados 1 e 2) |
| Documentacao (AC-9) | `DESIGN.md`, `docs/design-interfaces.md` secao 9, `.impeccable/surfaces/editor-gpui.md`, `docs/licencas.md`, `AGENTS.md` | sim, com ressalva | itens exigidos presentes; cabecalho/secoes 1-8 de `design-interfaces.md` ainda descrevem Exposure Sheet (Achado 5) |
| Acessibilidade | contraste AA nos pares do contrato + inspecao de uso real | parcial | pares do contrato ok; uso real tem texto invisivel (Achados 1 e 2) |
| Seguranca | revisao do diff | sim | sem rede/segredo; TTF/CSS de fonte com sha256 e licenca; `unsafe` pontual em `design_icons.rs` (Achado 7) |
| Performance | revisao do diff | n/a | mudanca de UI/tokens e paleta; nenhum hot path de simulacao tocado |

## Cobertura dos criterios

| Criterio | Teste que prova | Status | Observacao |
|---|---|---|---|
| AC-1 | `ui_tokens.rs::every_token_matches_the_contract_hex_and_is_achromatic`, `design_tokens_file_has_only_achromatic_contract_hexes`, `no_hex_colour_literals_outside_design_tokens`; `ui_palette.rs::live_palette_has_32_achromatic_entries_matching_the_contract` | comprovado | mutantes A e E mortos; grep manual confirma 0 hex/rgb fora dos tokens |
| AC-2 | `ui_tokens.rs::required_pairs_meet_wcag_contrast`, `ink_text_on_ink_reaches_five_point_five`; `ui_palette.rs::default_theme_has_no_contrast_warnings_and_aa_pairs`, `contrast_warnings_flag_pairs_below_aa` | comprovado para os pares exigidos; lacuna de uso | mutantes B e F mortos; nenhum teste cobre o par fg/bg efetivamente renderizado nas telas (Achados 1 e 2) |
| AC-3 | `ui_ascii.rs` (6 testes) + uso nas 4 telas | comprovado | mutante D morto; 11 consts 7-bit sem espaco a direita; `EMPTY_*` nas 4 superficies, `BRAND_CARTOUCHE` na barra, reguas, `STAGE_CORNER`, keycap |
| AC-4 | `ui_icons.rs` (6 testes) + verificacao independente de sha256/TSV/cmap | comprovado | 22 icones; registro unico antes da janela com `E150`; teste nao le o cmap do TTF (verificado por fora, 496/496) |
| AC-5 | `ui_copy.rs` (4 testes) + inspecao | parcial | mutante C morto; lista de banidas exata, empty states com 1 acao, keycaps+verbo, fluxo `[1]..[4]` com passo atual invertido, regra em `AGENTS.md`/`DESIGN.md`; porem muitos textos seguem fora de `design_copy.rs` (Achado 4) |
| AC-6 | `ui_tokens.rs::state_pairs_are_all_encoded_in_the_contrast_table` + inspecao | parcial | pares de estado ok, timeline 5x5 por glifo, `tag`/`badge`/`tone` com glifo; `vfx_sidebar.rs:242-256` pinta erro sem `[x]`, `scene_pending.rs:72` sem glifo/inversao; nao ha teste de widget para "estado nunca so por cor" (Achado 3) |
| AC-7 | `cargo check/test -p editor-gpui --features gpui` + suites de estado + inspecao | parcial (regressao) | 4 superficies compilam e usam tokens; layout/constantes iguais; porem `FieldOrigin::Preset` fica branco sobre papel (Achado 1) e a borda de selecao de curva some (Achado 2) |
| AC-8 | `ui_palette.rs` (5 testes incl. PNG headless) + `app` phase5/6/8 + `live --out` 2x | comprovado | 32 indices do contrato, builtins ok, warnings vazio, nenhum fixture depende da paleta; PNG 640x360 P/B deterministico |
| AC-9 | grep documental + leitura | comprovado com ressalva | `DESIGN.md` com schema e tokens, secao 9 presente, brief com THESIS/OWN-WORLD/STORY/FIRST VIEWPORT/FORM/FINISH, licenca creditada, regra no `AGENTS.md`; cabecalho antigo em `docs/design-interfaces.md` (Achado 5) |
| AC-10 | todos os comandos da tabela acima | comprovado | gates EXIT=0; evidencias presentes; este `QA_REPORT.md` |

## Mutation testing

| # | Mutante | Teste | Resultado |
|---|---|---|---|
| A | `INK_RAIL 0x0D0D0D -> 0x0D0D14` (cromatico) | `ui_tokens` | morto: `token INK_RAIL differs from contract` + `hex 0x0D0D14 is chromatic` |
| B | `INK_FAINT 0x9E9E9E -> 0x7A7A7A` (contraste abaixo de 4.5) | `ui_tokens` | morto: `pair INK_FAINT on INK_HOVER = 3.84:1 < 4.5:1` |
| C | frase banida em `design_shell.rs` | `ui_copy` | morto: `banned copy still present: [...]` |
| D | `STAGE_CORNER` com U+2500 | `ui_ascii` | morto: `non 7-bit printable byte U+2500` |
| E | indice 4 da `LIVE_PALETTE` para `0xBD,0xBD,0xBE` | `ui_palette` | morto: `indice 4 cromatico (#BDBDBE)` + `pixel cromatico #BDBDBE no PNG headless` |
| F | `MIN_CONTRAST 4.5 -> 2.0` em `theme.rs` | `ui_palette` | morto: `par text abaixo de 4.5:1 deveria avisar: []` |

Todos os arquivos foram restaurados com `git checkout --`; working tree limpo (so `?? evidence/logs/backend-live-bw/`).
Mutante semantico nao injetado como codigo, mas real no HEAD: a troca de `INFO` (#1B5E9C -> #FFFFFF) sem migrar
2 call sites atravessou a suite inteira (Achados 1 e 2). Isso e lacuna de teste, nao de contrato.

## Achados

| # | Severidade | Arquivo:linha | Achado | Como reproduzir | Dono |
|---|---|---|---|---|---|
| 1 | ALTO | `crates/editor-gpui/src/scene_inspector_components.rs:113` (card em `:44`) | `FieldOrigin::Preset` e pintado com `design::INFO` (#FFFFFF) como `text_color` sobre `SURFACE` (#F2F2F2): contraste 1.12:1, rotulo "preset" invisivel. Antes do swap o mesmo call site usava `#1B5E9C` (6.00:1). Regressao de legibilidade e estado por cor (craft floor, AC-6/AC-7, NF-4). | Abrir `edit scene` num projeto cujo componente tenha campo com origem preset (ex.: derivado de preset/controlador); ou calcular `contrast_ratio(0xFFFFFF, 0xF2F2F2) = 1.12`. | Frontend |
| 2 | MEDIO | `crates/editor-gpui/src/vfx_inspector.rs:127` | Borda do keyframe selecionado usa `design::INFO` (#FFFFFF) sobre `ELEVATED` (#E6E6E6): 1.25:1, borda de selecao invisivel (resta so a diferenca sutil `ELEVATED` vs `SURFACE`, 1.16:1). Antes era azul escuro. | Abrir `edit vfx explosion`, selecionar um keyframe da curva; ou calcular `contrast_ratio(0xFFFFFF, 0xE6E6E6) = 1.25`. | Frontend |
| 3 | MEDIO | `crates/editor-gpui/src/vfx_sidebar.rs:242-256`; `crates/editor-gpui/src/scene_pending.rs:72` | AC-6 ("toda funcao que pinta estado tambem emite glifo/stamp/inversao") nao cumprido nesses pontos: cards de diagnostico usam `ERR_BG`/`ERR` sem `[x]`; linha de pending usa `design::WARN` (que em P/B e `#000000`, igual a `TEXT`) sem glifo/inversao. Nenhum teste de widget cobre a regra; `ui_tokens` so verifica a tabela de pares. | Ler os dois trechos; em `edit vfx` com issue de validacao (E160) o card nao mostra `[x]`; em `edit scene` a linha de pending nao tem `[~]`. | Frontend |
| 4 | MEDIO | `crates/editor-gpui/src/vfx_inspector.rs:103`, `sprite_guide.rs:34-40`, `sprite_setup.rs:110`, `sprite_palette.rs:157`, `vfx_inspector_extra.rs:140`; `DESIGN.md:147` | Centralizacao de copy parcial: dezenas de literais de UI seguem nas telas, alguns >28 chars ou explicativos (`"sample min ... (clip at extremes)"`, `"E153: invalid color | type 6 hex digits..."`, `"Save sprite + TOML"`). `ui_copy` so valida `TEXTS` e frases banidas, nao impede literal em tela; `DESIGN.md` afirma "All UI copy lives in design_copy.rs", o que e falso. | `grep -rnE '"[^"]{29,}"' crates/editor-gpui/src --include=*.rs` (ignorando design_*/tests). | Frontend |
| 5 | BAIXO | `docs/design-interfaces.md:1-10, 83-156` | Documento continua titulado "Exposure Sheet workbench" e descreve o mundo antigo (`#132A46`, `#C84516`, `#EDF2F5`) nas secoes 1-8; a secao 9 (SCRIPTORIUM) foi so apendada, sem nota de supersessao no topo. AC-9 literalmente atendido, mas o doc se contradiz. | Abrir o inicio de `docs/design-interfaces.md` e comparar com a secao 9. | Frontend |
| 6 | BAIXO | commit `adacdf0` (frontend) | TDD frontend nao isolado no git: testes de contrato e implementacao entraram no mesmo commit; o RED so existe em log commitado depois (`ae14793`). O log e coerente, mas a ordem nao e auditavel pelo historico. | `git log --oneline --name-status adacdf0`; `git log -- crates/editor-gpui/tests`. | Frontend (processo) |
| 7 | BAIXO | `crates/editor-gpui/src/design_icons.rs:33-39,162`; `tests/ui_tokens.rs:165-183`; `tests/ui_icons.rs:22-48` | Lacunas de teste/regra: scanner de hex so pega `0x` com exatamente 6 digitos (8 digitos ou `rgb(a,b,c)` numerico escapam; hoje 0 ocorrencias por grep); `ui_icons` nao verifica o `cmap` do TTF (verificado por fora: 496/496); `Icon::glyph` cai em `'\0'` silencioso (R18, coberto so por teste); `unsafe from_utf8_unchecked` fora de fronteira de buffer/SIMD (convencao do repo). | Ler os trechos; injetar `0x132A46FF` em `.rs` fora dos tokens e rodar `ui_tokens` (passa). | Frontend |
| 8 | BAIXO | `edit_frames.rs:1`, `live_field.rs:1`, `live_scene.rs:1`, `vfx_sidebar.rs:1`, `view.rs:1`, `workspace_view.rs:1` | Comentarios de modulo ainda dizem "ink-blue"/"cel-paper" (mundo antigo). | `grep -rn "ink-blue" crates/editor-gpui/src`. | Frontend |

Sem achados no Backend: paleta, tema default, builtins, teste novo e evidencia conferem; a mudanca de
`contrast_warnings` de 2.0 para 4.5:1 e justificada por AC-2 e coberta por teste; o reexport de `LIVE_PALETTE`
e aditivo e nao quebra API (R16).

## Teste exploratorio

- Charter 1: explorar o HUD headless `engine live --out` no Bomberman para descobrir nao-determinismo,
  dimensao errada ou cor cromatica na paleta P/B.
- Tempo: ~10 min. Passos e resultado em `evidence/reviewer-scriptorium.md` secao 5. Duas rodadas com
  sha256 identico `311b8f5f...e8e8e`, PNG 640x360 RGB, 6 cores (todas da `LIVE_PALETTE`), 0 pixels cromaticos.
- Charter 2: varrer call sites de token nas telas buscando contraste abaixo do AA.
- Resultado: Achados 1 e 2 (INFO branco sobre papel em `scene_inspector_components.rs:113` e
  `vfx_inspector.rs:127`), Achado 3 (`vfx_sidebar.rs:242-256`).
- Convertido em teste? Nao (o Reviewer nao altera o codigo do dev). Correcao obrigatoria: teste de regressao
  no Frontend (ver abaixo).
- Janelas GPUI nao tem screenshot automatico em CI headless (limite ja conhecido): o dono deve abrir
  `cargo run -p app --features editor -- live --window`, `... -- edit sprite tiles`, `... -- edit vfx explosion`,
  `... -- edit scene level1`.

## Lacunas e limitacoes conhecidas

- Janelas GPUI nao foram abertas nesta auditoria (ambiente sem conferencia visual do dono); Achado 1 foi
  confirmado por codigo e contraste calculado, nao por screenshot.
- Testes de contrato cobrem tokens/tabela/arquivo, nao a aplicacao dos tokens nas telas (origem dos Achados 1-3).
- Evidencia `evidence/logs/backend-live-bw/` ficou untracked por decisao desta auditoria: 146 KB de logs brutos
  com caminhos absolutos e falhas intermediarias do WIP do Frontend que nao existem em HEAD. O resumo auditavel
  esta em `evidence/backend-live-bw.md`; os gates foram re-executados em HEAD. Tratado como ruido, nao commitado.

## Correcoes obrigatorias (REPROVADO)

1. Frontend: corrigir `crates/editor-gpui/src/scene_inspector_components.rs:111-116`. Nao usar `design::INFO`
   como texto sobre `SURFACE`; usar token de tinta legivel (ex.: `TEXT_MUTED`/`TEXT_FAINT`, >= 4.5:1 em
   `SURFACE`) ou um `Tone` com glifo (`tag`/stamp). Adicionar teste de regressao que falhe com o valor atual
   (ex.: funcao pura que mapeia `FieldOrigin` para token/contraste e assert do contraste >= 4.5 contra `SURFACE`).
2. Frontend: corrigir `crates/editor-gpui/src/vfx_inspector.rs:126-130`. A borda de selecao deve ter >= 3:1
   sobre `ELEVATED`/`SURFACE` (ex.: `TEXT`/`ACCENT`/`BORDER_STRONG`) ou a selecao deve usar prefixo `>` +
   inversao; cobrir com teste puro do par escolhido.
3. Frontend: fechar AC-6 em `crates/editor-gpui/src/vfx_sidebar.rs:242-256` (adicionar stamp/glifo `[x]` ou
   `tag(..., Tone::Err)` nos cards de diagnostico) e em `crates/editor-gpui/src/scene_pending.rs:72` (glifo
   `[~]`/inversao para a linha de pending); adicionar teste que prove "estado nunca so por cor" nos helpers de
   `Tone`/stamp (hoje so a tabela de pares e testada).
4. Frontend: completar a auditoria de copy do AC-5: mover os textos de UI restantes para `design_copy.rs`
   (ou reduzir a literais de dado/rotulo curto) e corrigir `DESIGN.md:147`; estender `ui_copy` para falhar se
   uma tela usar literal de copy fora de `design_copy.rs`, ou ajustar o texto do doc/contrato com o Planner.
5. Frontend: atualizar `docs/design-interfaces.md` (titulo/intro e nota de supersessao apontando para a secao 9)
   para nao contradizer o mundo SCRIPTORIUM.
6. Recomendado (nao bloqueia sozinho): fechar as lacunas do Achado 7 (scanner de hex para 8 digitos/`rgb`
   numerico; verificar `cmap` do TTF no teste ou remover `unsafe`/fallback `'\0'` de `design_icons.rs`; corrigir
   comentarios "ink-blue" do Achado 8). No processo: separar commits RED/GREEN tambem no Frontend (Achado 6).

Depois das correcoes 1-5, rodar os gates da tabela e pedir re-auditoria. O Backend nao tem correcoes pendentes.
