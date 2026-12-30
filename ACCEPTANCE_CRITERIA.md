# ACCEPTANCE_CRITERIA: redesenho da interface da engine, direcao SCRIPTORIUM (tecno medieval P/B + ASCII art)

> Dono do plano: Planner / TDD Architect. Data: 2026-12-29. Branch: `eng/ui-tecno-medieval` (local, sem push).
> Escopo: interface da engine = crates/editor-gpui (Live View window, Sprite editor, VFX editor, Scene editor)
> + paleta/tema headless do Live View (crates/live) + docs de design. NAO entra: site/index.html, runtime/jogo,
> paleta de arte do projeto (pixels do sprite, framebuffer do jogo, preview de VFX, swatches continuam coloridos).
> Brief do dono: RCD + impeccable; estetica tecno medieval; apenas PRETO E BRANCO; ASCII art; regra texto-affordance
> na interface; pack de icones baixado/procurado.

## Criterios de aceitacao

### AC-1: Paleta da interface 100% acromatica (preto e branco)
- Dado: `crates/editor-gpui/src/design_tokens.rs` e `crates/live/src/palette.rs` (32 indices).
- Quando: rodo `cargo test -p editor-gpui` e `cargo test -p live`.
- Entao: todo token tem R == G == B (inclusive os 32 indices); nenhum hex cromatico em `design_tokens.rs`/`palette.rs`;
  hex batem com `contracts/ui-contracts.md` (secoes 2 e 3).
- Nivel: unit (integration tests em `crates/editor-gpui/tests/` e `crates/live/tests/`). Donos: Frontend (tokens) e Backend (palette).

### AC-2: Contraste AA nos pares de texto exigidos
- Dado: pares da tabela do contrato (secao 2) e o tema default do Live View.
- Quando: rodo os testes de contraste.
- Entao: todo par texto/fundo exigido da >= 4.5:1 (>= 5.5:1 para INK_TEXT em INK); `Theme::default().contrast_warnings()` vazio.
- Nivel: unit. Donos: Frontend (tokens) e Backend (tema).

### AC-3: ASCII art registrado e 7-bit
- Dado: `crates/editor-gpui/src/design_ascii.rs` expondo `BRAND_CARTOUCHE`, `WORDMARK`, `RULE_LIGHT`, `RULE_HEAVY`,
  `EMPTY_LIVE`, `EMPTY_SPRITE`, `EMPTY_VFX`, `EMPTY_SCENE`, `STAGE_CORNER`, `KEY_BRACKET_L`, `KEY_BRACKET_R`.
- Quando: rodo os testes de ASCII.
- Entao: todo byte em 0x20..=0x7E (sem Unicode, sem tab), linhas sem espaco a direita, largura/altura dentro dos
  limites do contrato (secao 5), e as artes sao usadas de fato nas telas (barra/estados vazios/palco).
- Nivel: unit. Dono: Frontend.

### AC-4: Pack de icones baixado, verificado e carregado
- Dado: `crates/editor-gpui/assets/fonts/rpgawesome-webfont.ttf` (RPG Awesome 0.0.2), `LICENSE-rpg-awesome.md`,
  `rpg-awesome.css`, `rpg-awesome-map.tsv` (496 linhas), `CREDITS.md`; `design_icons.rs` com enum `Icon`.
- Quando: rodo `cargo test -p editor-gpui` e confiro o sha256 do TTF.
- Entao: sha256 = `0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a`, tamanho 148988;
  todo `Icon` tem nome no TSV e glifo igual ao do TSV (>= 12 icones curados); `ICON_FONT_FAMILY == "rpg-awesome"` (nameID 1 do TTF; teste le o name table);
  o TTF e registrado com `add_fonts` antes de abrir a janela (window.rs e live_open.rs), com erro explicito se falhar;
  icones aparecem em pelo menos: barra de programa, transporte/acoes, rail, estados vazios e erro.
  Licenca creditada em `docs/licencas.md` e em `assets/fonts/CREDITS.md` (RPG Awesome; Game Icons CC BY 3.0).
- Nivel: unit (invariantes) + verificacao de arquivo. Dono: Frontend.

### AC-5: Regra texto-affordance aplicada a interface
- Dado: `crates/editor-gpui/src/design_copy.rs` com `BANNED_COPY` e a varredura de `crates/editor-gpui/src`.
- Quando: rodo os testes de copy e leio as telas.
- Entao: nenhuma frase de `BANNED_COPY` aparece em `.rs` de `crates/editor-gpui/src`; todo texto centralizado em
  `design_copy.rs` tem <= 28 chars, sem `.` final, sem "click/press/you/your"; estados vazios usam `EMPTY_*` + UMA acao
  primaria (sem paragrafo); dicas viraram keycap + verbo; fluxo do sprite virou 4 passos numerados com passo atual invertido;
  a regra escrita em `AGENTS.md` (secao de interface) e `DESIGN.md`.
- Nivel: unit (varredura) + inspecao. Dono: Frontend.

### AC-6: Paredes de estado coerentes em P/B (estado nunca so por cor)
- Dado: `badge`/`tag`/`status_dot`/`metric_cell`/stamps e as 4 superficies.
- Quando: leio o codigo e os estilos + testes de tokens de estado.
- Entao: OK `[+]`, ERROR `[x]`, WARN `[!]`, INFO `[i]`, CHANGE `[~]`, NEW `[*]`, LIVE `[>]`, PAUSED `[||]`,
  selecao por prefixo `>` + inversao; todo par fg/bg de estado do contrato (secao 6) >= 4.5:1; nenhum estado depende
  so de cor (toda funcao que pinta estado tambem emite glifo/stamp/inversao).
- Nivel: unit + inspecao. Donos: Frontend (widgets) e Backend (HUD/texto onde houver).

### AC-7: As 4 superficies redesenhadas sobre o novo sistema (modo Operate)
- Dado: Live View window, Sprite editor, VFX editor, Scene editor.
- Quando: compilo `cargo check -p editor-gpui --features gpui`, rodo as suites e o dono abre as janelas localmente.
- Entao: as 4 usam `design_tokens`/`design_shell`/`design_widgets` (nenhum hex solto novo); barra de programa com
  cartouche ASCII + icone; rails/papeis/footers P/B; canvas/estagio do jogo intactos (conteudo colorido); navegacao,
  layout e controles preservados (impeccable operate: o mundo nao troca a organizacao); atalhos de teclado e
  comportamento existentes preservados (testes de estado do editor-core/phase7/phase8 continuam passando).
- Nivel: compile + suites + inspecao local (GPUI nao tem screenshot automatico headless; registrado como limite).
  Donos: Frontend (editor-gpui).

### AC-8: Headless Live View e temas em P/B (crates/live)
- Dado: `LIVE_PALETTE` (32), `Theme::default()`, builtins `default`, `high_contrast`, `neon`, `engine live --out`.
- Quando: rodo `cargo test -p live`, `cargo test -p app --test phase8 --test phase5_runtime` e o comando headless.
- Entao: os 32 indices sao acromaticos e batem com o contrato; default/high_contrast/neon resolvem dentro da paleta P/B;
  `contrast_warnings()` vazio para o default; o PNG headless deterministico muda so na cor (mesmo layout/tamanho);
  fixtures/goldens que dependem da paleta sao regenerados pelo procedimento documentado (GEN_FIXTURE=1) e a mudanca e
  so de cor; nenhum teste quebrado por motivo alheio a paleta.
- Nivel: unit/integration. Dono: Backend.

### AC-9: Documentacao e licencas atualizadas
- `DESIGN.md` reescrito para SCRIPTORIUM (tokens P/B, tipografia mono, ASCII, icones, estado por glifo, regra de copy,
  acessibilidade, evidencia) mantendo o schema `<!-- impeccable:design-schema 1 -->`;
- `docs/design-interfaces.md` ganha secao "9. Scriptorium redesign (2026-12-29)" (direcao, tokens, ASCII, icones, copy, limites);
- `.impeccable/surfaces/editor-gpui.md` com direction contract novo (THESIS/OWN-WORLD/STORY/FIRST VIEWPORT/FINISH);
- `docs/licencas.md` com RPG Awesome/Game Icons; `AGENTS.md` com a regra de copy na secao de interface.
- Nivel: validacao documental (grep/link/contagem de tokens); Dono: Frontend (docs de UI) e Reviewer (estado).

### AC-10: Gates verdes e evidencia
- `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test` (workspace, default);
  `cargo test -p live`; `cargo test -p editor-gpui --features gpui`; `cargo check -p editor-gpui --features gpui`;
  `cargo xtask arch-check`; `cargo xtask token-budget`; `cargo tree -p app -e normal` sem GPUI (feature nao vaza).
- Evidencia em `evidence/frontend-ui-scriptorium.md` e `evidence/backend-live-bw.md` (RED, GREEN, REFACTOR, suite, limitacoes).
- `QA_REPORT.md` com APROVADO ou REPROVADO. Nivel: comandos reais. Donos: Backend, Frontend e Reviewer.

## Cenarios negativos (erro esperado)

| ID | Cenario | Resultado esperado | Criterio |
|---|---|---|---|
| N-1 | Token ou indice cromatico (ex.: `0xC84516` ou `#1F6B4A`) sobrevive | teste de acromaticidade falha | AC-1 |
| N-2 | Par de contraste abaixo de 4.5:1 (ex.: INK_FAINT #9E9E9E em INK_HOVER #1F1F1F = 6.15 ok; #7A7A7A em INK_HOVER falharia) | teste de contraste falha | AC-2 |
| N-3 | ASCII com caractere Unicode (─, │, acento, emoji) ou linha > limite | teste de ASCII falha | AC-3 |
| N-4 | Ionic nao registrada / ttf com hash errado / Icon fora do TSV | teste de icones falha; erro explicito no registro | AC-4 |
| N-5 | Frase de `BANNED_COPY` sobrevive em algum `.rs` (ex.: hint do sprite) | teste de copy falha | AC-5 |
| N-6 | Estado pintado so por cor (sem glifo/stamp/inversao) | revisao + teste de tokens de estado | AC-6 |
| N-7 | `cargo check -p editor-gpui --features gpui` quebra (ex.: `use gpui` em modulo puro) | compilacao falha; modulos puros nao podem importar gpui | AC-7 |
| N-8 | Teste/fixture que nao depende da cor quebrado | suite vermelha; regenerar so o que e cor | AC-8 |
| N-9 | `cargo tree -p app -e normal` puxa gpui | gate arch-check/tree falha | AC-10 |

## Cenarios extremos (bordas)

| ID | Cenario | Resultado esperado | Criterio |
|---|---|---|---|
| E-1 | Render 125% / janela 1366x768 | layout continua cabendo (sem mudar dimensoes/DPR logicas) | AC-7 |
| E-2 | `design_tokens.rs` passando de 300 linhas (R1) | dividir em mais de um modulo (tokens + contraste) | AC-10 |
| E-3 | `Icon` novo adicionado sem entrada no TSV | teste de icones falha | AC-4 |
| E-4 | Tema custom/builtin pedindo indice 20/22 (tints) | em P/B, ainda legivel e acromatico | AC-8 |
| E-5 | Fonte de icones falha ao registrar em Windows/Linux | erro explicito E150-like, nunca fallback silencioso | AC-4 |

## Requisitos nao-funcionais testaveis

| ID | Requisito | Como verificar |
|---|---|---|
| NF-1 | Nenhuma dependencia nova (fonte via include_bytes; sem crate de imagem) | `git diff Cargo.toml Cargo.lock` vazio em deps; revisao |
| NF-2 | API publica da engine/Luau intacta (R16) | `cargo xtask arch-check`, `token-budget` |
| NF-3 | Runtime do jogo sem GPUI | `cargo tree -p app -e normal` |
| NF-4 | Acessibilidade: contraste AA nos pares do contrato + estado por glifo | testes de contraste e estados |
| NF-5 | Arquivos <= 300 linhas (alvo 200) e um proposito por modulo (R1) | `cargo xtask arch-check` |

## Fora de escopo

- `site/**` (site publico), `demo.html`, marketing. Paleta de arte do projeto e render do jogo (coloridos por definicao).
- Novos recursos de UI, mudancas de layout/navegacao, mudancas de comportamento/atalhos (impeccable operate: o mundo
  nao troca a organizacao). Push, PR, release, pagina no ar: VERMELHO, so com OK do dono (ver `~/empresa/REGRAS.md`).

## Regra de mudanca

Nenhum criterio pode ser alterado, removido ou enfraquecido sem aprovacao explicita do Planner (e do dono, se mudar escopo).
