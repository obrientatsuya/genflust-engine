# Task: Frontend / SCRIPTORIUM: redesign da interface da engine (P/B + ASCII art + icones + texto-affordance)

> Paper: Frontend TDD Engineer (skill `dev-frontend`). Repo: `C:/Users/Administrator/Documents/genflust-engine`, branch
> `eng/ui-tecno-medieval` (local; sem push). Leitura obrigatoria antes de agir, nesta ordem:
> 1. `C:/Users/Administrator/empresa/dev-team/AGENTS.md` (STRICT TDD PROTOCOL) e `dev-team/agents/frontend/AGENTS.md` (seu papel);
> 2. `genflust-engine/AGENTS.md` (regras duras R1..R21 do repo: <=300 linhas/arquivo, sem hex solto, sem dep nova, docs/handoff);
> 3. `IMPLEMENTATION_PLAN.md`, `ACCEPTANCE_CRITERIA.md`, `TEST_STRATEGY.md`, `contracts/ui-contracts.md` (na raiz do repo);
> 4. `DESIGN.md`, `docs/design-interfaces.md`, `PRODUCT.md`, `.impeccable/surfaces/editor-gpui.md`, `docs/licencas.md`.
> Skills: `tdd` (ciclo), `impeccable` (reference/mode-operate.md, reference/adapt.native.md, reference/craft-floor.md),
> `frontend-design`, `revenue-centric-design` (secao 3 do IMPLEMENTATION_PLAN), `accessibility-testing`.
> Contexto: Frontend tem 7 skills; o Backend (em paralelo) cuida so de `crates/live`. Voce cuida de `crates/editor-gpui` + docs de UI.
> Commits: pequenos, `git add` SO dos seus caminhos (NUNCA `git add -A`), na branch `eng/ui-tecno-medieval`. Sem push.

## Objetivo

Entregar a interface da engine na direcao SCRIPTORIUM (tecno medieval, apenas PRETO E BRANCO, ASCII art, icones RPG Awesome,
regra texto-affordance aplicada) com TDD: testes primeiro, RED provado, GREEN, REFACTOR, evidencia real.

## Passos (fatias verticais; teste antes do codigo em cada uma)

### 1. RED: modulos puros + testes de contrato (sem gpui)
Crie em `crates/editor-gpui/src/` (compilados SEM a feature gpui; `pub mod` em lib.rs fora de `#[cfg(feature = "gpui")]`):
- `design_tokens.rs`: consts com os valores P/B da tabela do contrato (secao 2; nomes legados mantidos), + `is_achromatic(u32) -> bool`,
  `contrast_ratio(fg: u32, bg: u32) -> f32`, `REQUIRED_PAIRS: &[(&str,&str,&str,f32)]` (fg, bg, nome, minimo).
- `design_ascii.rs`: consts da tabela do contrato (secao 5), 7-bit ASCII.
- `design_icons.rs`: `ICON_FONT_FAMILY`, `ICON_FONT_SHA256`, `ICON_FONT_BYTES` (include_bytes do TTF), `icon_map()` (include_str do TSV),
  enum `Icon` curado (>= 12, <= 40; sugestao no contrato) com `glyph() -> char` e `name() -> &'static str`.
- `design_copy.rs`: `BANNED_COPY` (lista exata do contrato secao 7), `TEXTS` (todos os textos de UI usados pelos widgets/telas), regras.
- Testes de integracao em `crates/editor-gpui/tests/`: `ui_tokens.rs`, `ui_ascii.rs`, `ui_icons.rs`, `ui_copy.rs` conforme `TEST_STRATEGY.md` secao 2.
- Primeiro rode com os valores COLORIDOS atuais (ou nem compile) para provar RED pelo motivo certo: teste de acromaticidade falhando
  com o hex antigo (ex.: `INK 0x132A46 -> R!=G`), contraste antigo, `BANNED_COPY` ainda presente nos `.rs`, etc. Salve a saida.

### 2. GREEN: tokens / ascii / icons / copy
- Aplique os valores do contrato em `design_tokens.rs`; rode `cargo test -p editor-gpui` ate passar.
- Baixe o pack (contrato secao 4; use `curl -sSL`):
  - `crates/editor-gpui/assets/fonts/rpgawesome-webfont.ttf` (confira `sha256sum`: `0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a`, 148988 bytes);
  - `crates/editor-gpui/assets/fonts/rpg-awesome.css` (fonte do mapa);
  - `crates/editor-gpui/assets/fonts/rpg-awesome-map.tsv` (gere com o parser de referencia do contrato: 496 linhas `nome<TAB>U+XXXX`);
  - `crates/editor-gpui/assets/fonts/LICENSE-rpg-awesome.md` (LICENSE.md do repo) e `CREDITS.md` (RPG Awesome by Daniela Howe e
    Ivan Montiel; fonte SIL OFL 1.1 / CSS MIT; iconografia derivada de Game Icons game-icons.net CC BY 3.0);
  - atualize `docs/licencas.md` com o credito.
- `design_ascii.rs` com as artes (desenho seu; limites do contrato; ASCII 7-bit; sem espaco a direita). Use de fato nas telas (passo 4).
- `design_copy.rs` com os textos finais (<=28 chars, sem `.` final, sem click/press/you/your, ASCII) e `BANNED_COPY`.
- `cargo test -p editor-gpui` verde.

### 3. Ligar o design system ao GPUI (cfg gpui)
- `design.rs`: passa a re-exportar os tokens de `design_tokens.rs` (mesmos nomes publicos que os 46 arquivos importam; nenhum hex literal sobra em `design.rs`
  nem em qualquer outro `.rs` de `src/` fora de `design_tokens.rs`); helpers gpui (`font_ui/font_display/font_mono`, `rgb(...)` usos) ficam.
- Registro da fonte: em `window.rs` e `live_open.rs`, antes de abrir a janela: `cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(design_icons::ICON_FONT_BYTES)])`;
  em erro, retorne erro explicito (estilo E150 ja existente; nunca silencioso - R18). `font_icon()` = `font_family(design_icons::ICON_FONT_FAMILY)`.
- `design_shell.rs`: `brand_mark` vira o cartouche ASCII (`BRAND_CARTOUCHE`) + glifo de icone; `app_bar` P/B (INK #000, INK_TEXT #FFF);
  `rail_header` com marcador ASCII (ex.: `[+]`/`>`); `rail_panel` INK_RAIL; `keycap_dark`/`keycap` com molduras ASCII `[ ... ]` (use KEY_BRACKET_*);
  `footer_bar` papel com hairline.
- `design_widgets.rs`: botoes (Primary = bloco invertido; Secondary = contorno 1px; Ghost; OnDark; OnDarkPrimary = branco/preto), cantos 0px,
  `panel_card` borda 1px preta/BORDER, `section_header` com regua ASCII + icone, `tag`/`badge` por glifo de estado (contrato secao 6: `[+] [x] [!] [i] [~] [*]`),
  `metric_strip/metric_cell`, `field_row`, `meter` (barra ASCII `[####----]` ou blocos invertidos), `status_dot` vira lampada ASCII (`(*)`, `(!)`),
  `divider` ASCII (`RULE_LIGHT`/`RULE_HEAVY`). `Tone` continua e cada tom emite glifo + par fg/bg do contrato.
- `cargo check -p editor-gpui --features gpui` e `cargo test -p editor-gpui --features gpui` verdes.

### 4. As 4 superficies (sem mudar layout/navegacao/controles/atalhos)
- `live_chrome.rs`, `live_view.rs`, `live_feed*.rs`, `live_timeline.rs`, `live_canvas.rs` (palco): barra com cartouche+icones; estagio escuro intacto
  (jogo colorido); timeline com regua de ticks ASCII; feed/rail P/B; estado LIVE/PAUSED por glifo (`[>]`/`[||]`); empty state `EMPTY_LIVE` + acao.
- `sprite_chrome.rs`, `sprite_setup*.rs`, `sprite_frames.rs`, `sprite_palette.rs` (swatches da paleta do artista ficam COLORIDOS: sao conteudo),
  `sprite_preview.rs`: barra/rail papel P/B, ferramentas com icone RPGAwesome + keycap; fluxo do sprite vira 4 passos numerados `[1]..[4]` com
  passo atual invertido; empty state `EMPTY_SPRITE` + acao; remover hints de `BANNED_COPY` (ex.: "Loop and fps come from...", "Uses the Name above...",
  "Creates assets/...", "Document matches disk...", "Ctrl+S saves. New / Import...").
- `vfx_chrome.rs`, `vfx_view.rs`, `vfx_preview.rs`, `vfx_sidebar.rs`, `vfx_inspector*.rs`: chrome P/B; preview/canvas coloridos intactos; empty `EMPTY_VFX` + acao.
- `scene_chrome.rs`, `scene_view.rs`, `scene_rail.rs`, `scene_stage.rs`, `scene_inspector*.rs`, `scene_pending.rs`: chrome P/B; palco colorido;
  `EMPTY_SCENE` + acao; remover frases da lista.
- Regra texto-affordance em cada tela: todo texto restante e curto (design_copy), affordance antes de frase; nao introduzir texto novo explicativo.
- Limites/DPR (`WINDOW_W/H`, `SIDEBAR_W`, `INSPECTOR_W`, `fitted_bounds`) inalterados.

### 5. Docs (dono: Frontend)
- `DESIGN.md`: reescrever para SCRIPTORIUM (mantendo `<!-- impeccable:design-schema 1 -->`): mundo visual P/B, tabela de tokens do contrato,
  tipografia mono, ASCII art, icones + licenca, estado por glifo, regra de copy, motion (sem cor), acessibilidade (contrastes), evidencia.
- `docs/design-interfaces.md`: adicionar secao `## 9. Scriptorium redesign (2026-12-29)` (direcao, tokens, ASCII, icones, copy, verificacao, limites).
- `.impeccable/surfaces/editor-gpui.md`: atualizar direction contract (THESIS/OWN-WORLD/STORY/FIRST VIEWPORT/FORM/FINISH) para SCRIPTORIUM.
- `AGENTS.md` (secao de interface/Luau/UI): adicionar a linha da regra texto-affordance valendo para a interface da engine.
- `docs/estado.md`: nao mexer (o Reviewer atualiza no fim).

### 6. Verificacao final (Gate verde) e evidencia
Rode e cole a saida real em `evidence/frontend-ui-scriptorium.md`:
```
cargo test -p editor-gpui
cargo check -p editor-gpui --features gpui
cargo test -p editor-gpui --features gpui
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
cargo tree -p app -e normal        (sem gpui)
```
E estruture a evidencia: Tarefa, testes criados/alterados, RED (comando + saida real antes da implementacao), GREEN, REFACTOR, resultado final, limitacoes
(ex.: verificacao visual das janelas fica para o dono local; registre os comandos para ele abrir).

## Proibido
- Implementar sem teste antes; enfraquecer/apagar teste para passar; alegar que passou sem rodar; push/PR/release.
- Hex solto fora de `design_tokens.rs`/`design_icons.rs`; cor cromatica em qualquer token de UI; usar caracteres Unicode/box-drawing no ASCII.
- Mexer em `crates/live/**` (e do Backend), `site/**`, runtime do jogo, paleta de arte, API Luau.
- `git add -A`; `cargo fmt` em arquivo que nao e seu (se o fmt global tocar `crates/live`, nao commite esses arquivos).
- Dependencia nova no Cargo.toml (fonte e `include_bytes!`).
