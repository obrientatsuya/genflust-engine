# TEST_STRATEGY: redesenho SCRIPTORIUM da interface da engine

> Dono: Planner. Contrato: `contracts/ui-contracts.md`. Criterios: `ACCEPTANCE_CRITERIA.md`.
> Regra da equipe: teste antes do codigo (RED -> GREEN -> REFACTOR) com evidencia real. Sem travessao.

## 1. Onde cada teste roda (e por que)

| Suite | Comando | Roda com GPUI? | O que cobre |
|---|---|---|---|
| Contrato de UI (novo) | `cargo test -p editor-gpui` | NAO (default features) | tokens P/B, contraste, ASCII, icones (TSV/TTF), copy/afordance |
| Live/BW (novo + existentes) | `cargo test -p live` | NAO | paleta 32 acromatica, tema default, contraste, render headless |
| App (regressao) | `cargo test -p app --test phase5_runtime --test phase6_extra --test phase8` | NAO | HUD headless, temas, PNG deterministico |
| Editor com GPUI | `cargo test -p editor-gpui --features gpui` + `cargo check -p editor-gpui --features gpui` | SIM (compila gpui) | compila o codigo cfg(gpui) e os testes de estado existentes |
| Workspace | `cargo test` | NAO | regressao geral (goldens, contrato, etc.) |
| Gates | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo xtask arch-check`, `cargo xtask token-budget`, `cargo tree -p app -e normal` | NAO | R1..R21, orcamento de tokens, feature nao vaza |

Limite conhecido (ja documentado em `docs/design-interfaces.md` secao 5): janela GPUI nao tem screenshot automatico em CI headless.
A verificacao visual e local: `cargo run -p app --features editor -- live --window` (projeto de referencia Bomberman), `edit sprite tiles`,
`edit vfx explosion`, `edit scene level1`; o dono confere as 4 janelas. O que da para provar sem janela e provado por teste puro.

## 2. Seams (interfaces publicas testaveis) — Frontend (crates/editor-gpui)

Modulos PUROS, compilados SEM a feature gpui (ficam `pub mod` em lib.rs fora de `#[cfg(feature = "gpui")]`), para `cargo test -p editor-gpui` rodar no CI default:

- `design_tokens`: consts de cor + helpers `is_achromatic(u32) -> bool`, `contrast_ratio(fg: u32, bg: u32) -> f32`, tabela de pares exigidos.
  Testes em `crates/editor-gpui/tests/ui_tokens.rs`:
  - todo token da tabela do contrato e acromatico e igual ao hex do contrato;
  - contraste de cada par exigido >= 4.5 (INK_TEXT em INK >= 5.5);
  - nenhum literal `0x......` cromatico novo em `design_tokens.rs` (o teste le o proprio arquivo via `include_str!` e checa cada hex do arquivo).
- `design_ascii`: consts ASCII; testes em `ui_ascii.rs`: bytes 0x20..=0x7E, sem espaco a direita, limites de largura/altura do contrato, consts nao vazias.
- `design_icons`: `ICON_FONT_BYTES` (include_bytes), `ICON_FONT_FAMILY`, `ICON_FONT_SHA256` (const documental; teste confere
  len == 148988 e primeiros bytes 00 01 00 00), `Icon` enum com `glyph()/name()`, `icon_map() -> &'static [(&'static str, char)]` (do TSV em `include_str!`);
  testes em `ui_icons.rs`: TSV com 496 linhas e faixa U+E900..U+EAEE; todo `Icon` no mapa com glifo igual; contagem de `Icon` >= 12 e <= 40;
  todo nome do enum aparece em `icon_map`.
- `design_copy`: `BANNED_COPY: &[&str]`, textos de UI usados nos widgets; testes em `ui_copy.rs`:
  - nenhuma frase de `BANNED_COPY` aparece em nenhum `.rs` de `crates/editor-gpui/src` (varredura com `std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))`, recursiva);
  - todo texto exportado em `design_copy::TEXTS` tem <= 28 chars, nao termina em `.`, nao contem "click"/"press"/"you"/"your" (case-insensitive), so ASCII.
- `design.rs`, `design_shell.rs`, `design_widgets.rs` (cfg gpui): so compilam/rodam com `--features gpui`; a prova e compilacao +
  revisao + `design::` nao pode introduzir hex solto (teste de varredura acima ja pega qualquer hex novo fora de `design_tokens.rs`).

## 3. Seams — Backend (crates/live)

- `palette.rs`: `LIVE_PALETTE: [Rgba; 32]`. Testes em `crates/live/tests/ui_palette.rs` (novo):
  - 32 entradas acromaticas (r==g==b) e iguais a tabela do contrato (secao 3);
  - `Theme::default().contrast_warnings()` vazio;
  - builtin `default`, `high_contrast`, `neon` resolvem e usam indices da mesma paleta; `contrast_warnings` do default vazio.
- `render.rs` (headless `engine live --out`): PNG deterministico muda so na cor. Localizar testes/fixtures existentes que dependem de
  `live_palette()` (`crates/live/tests/phase8.rs`, `crates/live/tests/live_view.rs`, `crates/app/tests/phase8.rs`, `phase5_runtime.rs`,
  `phase6_extra.rs`; goldens em `crates/app/tests/fixtures/`). Procedimento: rodar, ver o que falha por hash de PNG; se for so cor,
  regenerar com o mecanismo oficial do repo (`GEN_FIXTURE=1`, ver `docs/estado.md`) e registrar no evidence que o diff e so de cor
  (tamanho/layout/dimensoes iguais).

## 4. O que NAO precisa de teste unitario artificial

- `DESIGN.md`, `docs/design-interfaces.md`, `.impeccable/surfaces/editor-gpui.md`, `docs/licencas.md`, `AGENTS.md`: validacao documental
  (grep dos tokens citados == contrato; link/credito de licenca; contagem de linhas) registrada no evidence.
- Downloads de asset (TTF/CSS): validacao por sha256 + tamanho + cabecalho TTF (teste de icones cobre).

## 5. Matriz criterio -> teste

| Criterio | Teste/verificacao |
|---|---|
| AC-1 | `ui_tokens.rs` (acromaticidade + hex == contrato) e `ui_palette.rs` |
| AC-2 | `ui_tokens.rs` (pares) e `ui_palette.rs` (contrast_warnings vazio) |
| AC-3 | `ui_ascii.rs` + revisao de uso nas telas |
| AC-4 | `ui_icons.rs` + sha256 do TTF + revisao do registro `add_fonts` em window.rs/live_open.rs |
| AC-5 | `ui_copy.rs` (varredura BANNED_COPY + limites) + revisao |
| AC-6 | `ui_tokens.rs` (pares de estado) + revisao de `design_widgets.rs` |
| AC-7 | `cargo check -p editor-gpui --features gpui` + `cargo test -p editor-gpui --features gpui` + suites de estado + inspecao local |
| AC-8 | `cargo test -p live` + `cargo test -p app --test phase8 --test phase5_runtime` + `engine live --out` |
| AC-9 | validacao documental (grep/contagem) |
| AC-10 | comandos da tabela secao 1, colados no evidence |

## 6. Modulos criticos (mutation testing)

Nao ha modulo de dinheiro/auth aqui. Modulos criticos desta mudanca: `design_tokens` (contraste/acromaticidade) e `palette` (indice contrato).
Mutation manual barata recomendada no AUDIT do Reviewer: trocar 1 hex token por vizinho cromatico e 1 par de contraste abaixo do limite e
confirmar que os testes falham (registrar em QA_REPORT); Stryker nao se aplica (Rust).

## 7. Regressao

- `cargo test` completo (workspace) verde, mais os gates da secao 1.
- Testes de estado do editor (`editor-core`, `phase7`, `phase8`) intocados e verdes.
- `cargo tree -p app -e normal` sem gpui.

## 8. Ordem (fatias verticais)

1. Frontend RED: criar `design_tokens.rs` com os valores ATUAIS (coloridos) + testes do contrato -> testes falham (AC-1/AC-2).
2. Frontend GREEN dos tokens: trocar para a tabela P/B do contrato -> testes passam. Idem para ascii, icons (baixar assets primeiro), copy.
3. Frontend: design.rs re-exporta os tokens; restyle design_shell/design_widgets; registrar fonte; 4 telas; docs; gates.
4. Backend RED: `crates/live/tests/ui_palette.rs` com contrato -> falha (paleta colorida atual).
5. Backend GREEN: palette.rs B/W; ajustar testes/fixtures dependentes de cor; gates.
6. Integracao: suite completa + gates; evidencias; Reviewer audita e escreve QA_REPORT.md.

Planner (este plano) nao escreve codigo de producao. Backend e Frontend nao mexem nos arquivos um do outro (contrato secao 8).
