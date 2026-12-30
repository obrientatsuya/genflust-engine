# IMPLEMENTATION_PLAN: redesenho da interface da engine, direcao SCRIPTORIUM (tecno medieval P/B + ASCII art)

> Dono do plano: Planner / TDD Architect. Data: 2026-12-29. Repo: genflust-engine (branch local `eng/ui-tecno-medieval`,
> sem push). Equipe: Planner (feito), Frontend TDD Engineer (`tasks/frontend-task.md`), Backend TDD Engineer
> (`tasks/backend-task.md`), QA / Independent Reviewer (depois das evidencias). Criterios: `ACCEPTANCE_CRITERIA.md`.
> Estrategia de testes: `TEST_STRATEGY.md`. Contrato: `contracts/ui-contracts.md`.

## 1. Objetivo

Refazer a interface da engine na direcao **SCRIPTORIUM**: estetica tecno-medieval estritamente **preto e branco**, com
**ASCII art** e uma **fonte de icones medieval** (RPG Awesome), aplicando a **regra de texto-affordance** tambem a interface
e usando as skills **Revenue Centric Design** e **impeccable** (modo Operate) para as decisoes de produto e de craft.

Brief do dono (29/12/2026, textual): "refaca a interface usando a skill do revenue centric design e a impecable ui, vamos
usar a estetica tecno medieval apenas na cor PRETO E BRANCO, com ascii art, utilize a regra de texto affordance na
interface mesmo, baixe ou procure algum pack de icones, planeja isso ai e delega".

## 2. Escopo

Dentro:
- `crates/editor-gpui` (Live View window, Sprite editor, VFX editor, Scene editor) e seu design system.
- `crates/live` paleta headless de 32 indices + tema default (HUD `engine live --out`).
- Pack de icones (baixar RPG Awesome TTF + CSS/mapa + licenca) em `crates/editor-gpui/assets/fonts/`.
- Docs: `DESIGN.md`, `docs/design-interfaces.md` (secao 9), `.impeccable/surfaces/editor-gpui.md`, `docs/licencas.md`, `AGENTS.md` (regra de copy).

Fora (nao tocar):
- `site/**`, `demo.html`, marketing; runtime/jogo; paleta de arte do projeto e o conteudo colorido (pixels do sprite, framebuffer,
  preview de VFX, swatches da paleta do artista).
- Layout/navegacao/controles/comportamento/atalhos (modo Operate do impeccable: o mundo empresta tipo, paleta, densidade e UM gesto
  assinatura; nunca a organizacao). API da engine/Luau intacta (R16). Nenhuma dependencia nova (fonte via `include_bytes!`).
- Push, PR, release, publicacao: VERMELHO, so com OK do dono (`~/empresa/REGRAS.md`).

## 3. Direcao visual e decisoes de design (o brief vence)

**SCRIPTORIUM** = scriptorium medieval como terminal monocromatico: shell preto puro com tinta branca; superficie de trabalho
branca (vellum) com tinta preta; hairlines cinza; tipografia monoespacada (Consolas/Menlo/DejaVu Mono) como voz principal e
Bahnschrift so em caixa alta curta; ASCII art 7-bit como ornamento/estrutura; fonte de icones RPGAwesome nas acoes e estados;
zero cor cromatica em qualquer token.

Decisoes de produto (Revenue Centric Design, Richard @richardrx, destilado por Helio Costa; atribuicao obrigatoria):
- **"Never ship a blank dashboard" / estado vazio com proxima acao**: todo estado vazio (`EMPTY_LIVE/SPRITE/VFX/SCENE`) leva
  ASCII art + UMA acao primaria clicavel; sem paragrafo de instrucao. (RCD onboarding-and-activation)
- **"Design the attention hierarchy to direct behavior"**: a hierarquia visual passa a ter UM foco por tela (o objeto de trabalho:
  jogo/canvas/preview/cena); a acao primaria e um bloco invertido unico (preto sobre branco ou branco sobre preto). (RCD product-strategy-and-features)
- **"Removing information creates room for direction" / "every extra indicator slows the scan"**: cortar chrome e texto que
  nao ajuda a agir; metric strip so com dado real; remover as frases de dica listadas em `BANNED_COPY`. (RCD dashboards-and-data-viz)
- **"Value first" / caminho mais curto ate o primeiro resultado**: o fluxo do sprite vira 4 passos numerados `[1] [2] [3] [4]`
  com o passo atual invertido (affordance de progresso, sem frase); a primeira tela do Live View ja mostra o jogo (valor) e nao um tutorial.
- **"Default is the decision you made for the user"**: default = tema P/B, ferramenta inicial selecionada, Save visivel com estado.
- Limite de uso do RCD respeitado: nada de aposta/cassino/jogo de azar.

Decisoes de craft (impeccable, modo Operate + adapt.native; v4.13.22 instalada no Frontend):
- **Craft floor**: contraste AA verificado por teste; foco/teclado e estados visiveis; sem becos sem saida; sem controle web-shaped
  em app nativo; tipografia e densidade consistentes.
- **World so empresta 4 coisas**: tipo (mono + icone), paleta (ramp acromatico), densidade (linhas 1px, cantos 0px, reguas ASCII)
  e UM gesto assinatura: **o cartouche ASCII + glifos RPGAwesome nas barras e reguas** (ex.: barra de programa = `+--[ GENFLUST ]--+`
  em ASCII + icone do papel; timeline = regua de ticks ASCII; palco = marcas `+` de canto).
- **adapt.native**: manter controles e comportamentos nativos do GPUI ja existentes; `reference/craft-floor.md` lido antes de editar;
  `reference/mode-operate.md` e `reference/adapt.native.md` aplicados; `DESIGN.md` e brief da superficie atualizados no fim.
- Sem rolagem de mundo novo do impeccable: o brief do dono fixou a direcao (tecno medieval P/B ASCII) e "the brief wins".

Regra de texto-affordance (regra do dono; hoje em `docs/templates/AGENTS.game.md` e `crates/app/src/newcmd.rs`), agora aplicada a interface:
- "Todo texto na tela luta pela propria existencia"; estado/acao que so se explica com frase ganha affordance antes
  (icone, glifo de estado `[+] [x] [!] [i] [~] [*]`, inversao, keycap `[Ctrl+S]`, posicao, ASCII art).
- `BANNED_COPY` no contrato secao 7; textos centralizados em `design_copy.rs` com limites testaveis; a regra vai tambem para
  `AGENTS.md` (secao de interface) e `DESIGN.md`.

Pack de icones: **RPG Awesome 0.0.2** (496 icones medievais/fantasia em fonte TTF, 149 KB; repo nagoshiashumari/Rpg-Awesome, 957 estrelas;
LICENSE BSD-2 do repo, fonte SIL OFL 1.1, CSS MIT, iconografia derivada de Game Icons CC BY 3.0). Escolhido porque e uma FONTE (entra no GPUI
via `text_system().add_fonts` + `font_family("RPGAwesome")`, sem asset pipeline de SVG/imagem, funciona em Windows/Linux, 1 arquivo pequeno)
e tem o vocabulario exato tecno-medieval (sword, anvil, shield, rune-stone, scroll-unfurled, cog, hourglass, save, torch, key...).
URL, sha256, familia e parser do mapa: `contracts/ui-contracts.md` secao 4. Alternativas descartadas: game-icons.net (4k SVGs, precisaria
renderer/asset source no GPUI e subset manual), Lucide (linha moderna sem tema medieval), Kenney (pixel art; sem repo GitHub confirmado).

## 4. Arquitetura testavel (seams)

- **Modulos puros no editor-gpui (rodam em `cargo test -p editor-gpui` sem gpui)**: `design_tokens` (cores P/B, contraste),
  `design_ascii` (ASCII art), `design_icons` (fonte + enum Icon + mapa), `design_copy` (textos + BANNED_COPY). Ficam `pub mod` em lib.rs
  FORA de `#[cfg(feature = "gpui")]`; integracao via `crates/editor-gpui/tests/ui_*.rs`.
- **Codigo GPUI (cfg gpui)** consome os modulos puros; `design.rs` re-exporta os tokens antigos (mesmos nomes, 46 arquivos importam).
- **Backend**: `crates/live/src/palette.rs` (32 indices) + testes `crates/live/tests/ui_palette.rs`; seams: `LIVE_PALETTE`, `Theme::default()`,
  `contrast_warnings()`.
- Regra de arquivo do repo (R1: <= 300 linhas, alvo 200): `design_tokens.rs` pode passar de 200 com a tabela+contraste; se estourar 300,
  dividir (`design_tokens.rs` + `design_contrast.rs`). Modulos novos sem `use gpui` (senao quebram o build default/CI - N-7).
- `window.rs` e `live_open.rs` registram a fonte antes de abrir a janela (unico ponto que toca gpui para o pack).

## 5. Riscos

| Risco | Prob. | Impacto | Mitigacao | Dono |
|---|---|---|---|---|
| Token/indice cromatico esquecido (hex solto em tela) | media | alto (AC-1) | teste varre hex de design_tokens.rs/palette.rs; grep de `rgb(0x` fora dos tokens na revisao | Frontend/Reviewer |
| Contraste cair abaixo de 4.5 em par usado | media | alto | testes de contraste por par; tabela fechada no contrato | Frontend/Backend |
| Modulo puro importar `gpui` e quebrar `cargo test` default | media | medio | seam exige `pub mod` sem cfg; `cargo test -p editor-gpui` no RED | Frontend |
| `add_fonts` falhar (assinatura/plataforma) | baixa | medio | testar local; erro explicito; fallback visual = glifos ASCII continuam legiveis (nao silencioso: loga/erro) | Frontend |
| Arquivo passar de 300 linhas (R1) | media | medio | dividir modulos; `cargo xtask arch-check` | Frontend |
| Goldens de PNG/fixture quebrarem (cor muda) | alta | baixo | regenerar so o que muda por cor com `GEN_FIXTURE=1`; documentar diff | Backend |
| Copy mudar rotulo testado por teste de estado (strings em testes de UI?) | media | medio | rodar `cargo test` completo; ajustar teste so se a string virou contrato novo | Frontend |
| Spread por 46 arquivos que importam design:: | media | medio | manter nomes dos consts (re-export); mudar valores + widgets; telas consomem tokens | Frontend |
| Escopo vazar para site/jogo/paleta de arte | baixa | medio | AC fora-de-escopo; revisar diff | Reviewer |
| Agente sem contexto do mundo visual antigo | baixa | baixo | DESIGN.md + contrato + .impeccable/surfaces/editor-gpui.md atualizados no plano | Planner |

## 6. Ordem e tarefas

| # | Tarefa | Executor | Testes esperados | Arquivo |
|---|---|---|---|---|
| 1 | Design tokens P/B + contraste + ascii + icons (baixar pack) + copy: RED->GREEN | Frontend | `tests/ui_tokens.rs`, `ui_ascii.rs`, `ui_icons.rs`, `ui_copy.rs` | `tasks/frontend-task.md` |
| 2 | Restyle design.rs/shell/widgets + registro da fonte + 4 superficies + docs | Frontend | compile `--features gpui` + suites + revisao | `tasks/frontend-task.md` |
| 3 | Paleta 32 P/B + tema default + fixtures de cor | Backend | `crates/live/tests/ui_palette.rs` + `cargo test -p live` + app phase8 | `tasks/backend-task.md` |
| 4 | Integracao e gates | Frontend + Backend | `cargo test`, `fmt`, `clippy`, `arch-check`, `token-budget`, `cargo tree` | evidencias |
| 5 | Auditoria independente | Reviewer | `QA_REPORT.md` APROVADO/REPROVADO | `QA_REPORT.md` |

Backend e Frontend rodam em paralelo em crates diferentes (editor-gpui x live). Ninguem mexe nos arquivos do outro.
Regras de git para os dois: commits pequenos, **apenas dos proprios arquivos** (`git add <pastas suas>`; NUNCA `git add -A`),
na branch `eng/ui-tecno-medieval`; se `index.lock` estiver ocupado, espere e repita; **sem push**.

## 7. RDCs citados (atribuicao)

Principios do Revenue Centric Design de Richard (@richardrx), destilado por Helio Costa (github.com/heliocosta-dev/revenue-centric-design):
"Never ship a blank dashboard", "Design the attention hierarchy to direct behavior", "Removing information creates room for direction",
"Value first, ask later", "Default is the decision you made for the user". Impeccable (pbakaus/impeccable, Apache-2.0): modo Operate,
adapt.native, craft-floor, o mundo empresta so tipo/paleta/densidade/um gesto assinatura.

## 8. Definicao de pronto

- [ ] AC-1..AC-10 satisfeitos com evidencia real (comandos + saida) em `evidence/`.
- [ ] Testes escritos antes do codigo (RED comprovado pelo motivo certo).
- [ ] Suites e gates da secao 1 do TEST_STRATEGY verdes.
- [ ] `QA_REPORT.md` com APROVADO.
- [ ] Nada publicado/pushado; `site/**`, runtime e paleta de arte intocados.
