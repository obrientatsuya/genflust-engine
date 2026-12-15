# Design das interfaces — auditoria RCD (Linear + Zed)

Referência de princípios: **Revenue-Centric Design (RCD)** de Hélio Costa,
[repositório do skill](https://github.com/heliocosta-dev/revenue-centric-design)
([`SKILL.md`](https://github.com/heliocosta-dev/revenue-centric-design/blob/main/SKILL.md),
[`references/revenue-centric-design.md`](https://github.com/heliocosta-dev/revenue-centric-design/blob/main/references/revenue-centric-design.md),
[`references/dashboards-and-data-viz.md`](https://github.com/heliocosta-dev/revenue-centric-design/blob/main/references/dashboards-and-data-viz.md),
[`references/onboarding-and-activation.md`](https://github.com/heliocosta-dev/revenue-centric-design/blob/main/references/onboarding-and-activation.md),
[`references/product-strategy-and-features.md`](https://github.com/heliocosta-dev/revenue-centric-design/blob/main/references/product-strategy-and-features.md),
[`references/behavioral-science-toolkit.md`](https://github.com/heliocosta-dev/revenue-centric-design/blob/main/references/behavioral-science-toolkit.md)).
O playbook é feito para produtos SaaS; aqui ele foi adaptado para uma **ferramenta de
desenvolvimento de jogos**: o "valor" é chegar a `cycle: ok` e a um jogo reproduzível com
poucos tokens, não monetização. Não foram usados gatilhos de pricing/upsell nem dark patterns.

## Direção visual (Linear + Zed)

- **Linear:** chrome escuro denso, superfícies neutras em camadas (`BG 0x0D0D10`, `PANEL`,
  `SURFACE`, `ELEVATED`, bordas sutis), listas compactas na sidebar, badges de estado,
  menu de comandos (`Ctrl+K`) e **uma** ação primária contrastada por tela.
- **Zed:** painéis utilitários, canvas/preview dominante, inspetor de propriedades em rail
  estreito (`INSPECTOR_W = 292`), tipografia compacta e foco no conteúdo, sem molduras
  decorativas.
- **Tokens e componentes únicos:** `crates/editor-gpui/src/design.rs` define cores, largura
  da sidebar (`236`), `ButtonKind::{Primary, Secondary, Ghost}`, `badge`,
  `section_header`, `panel_card`, `kpi`, `field_row`, `divider` e `empty_state`. Nenhuma
  tela inventa cor/estilo paralelo; o render headless do Live View
  (`crates/live/src/render.rs`) usa a mesma semântica de papéis e o mesmo tema TOML.

## Mecanismos RCD aplicados

| Mecanismo (skill) | Tradução na engine | Onde / evidência |
|---|---|---|
| **"Make the dashboard answer 'what do I do now?'"** + **"Removing information creates room for direction"** (`revenue-centric-design.md`, `dashboards-and-data-viz.md`) | O topo do Live View mostra o foco acionável (streaks de check, testes ok/falha, ciclos/min, tarefas, erros) e o feed diz o próximo passo em vez de despejar dados. Diagnósticos não são só um número vermelho: cada issue VFX/asset traz `code: msg` e `fix:` ao lado. | `crates/live/src/{render,summary,metrics}.rs`; `crates/editor-gpui/src/vfx_sidebar.rs` (bloco Diagnósticos com `fix:`); `crates/live/tests/phase8.rs`; `crates/app/tests/phase8.rs` |
| **"A good dashboard informs at a glance" / F-pattern** (`dashboards-and-data-viz.md`) | KPI principal no topo-esquerdo (`FOCO AGORA` / `checks ... testes ...`), barra de status (`tema calm som`) no topo-direito, feed no centro e timeline na base; números arredondados com unidade e rótulo. | `crates/live/src/render.rs` (dashboard 640x360 PNG); `crates/live/src/render_draw.rs`; testes de pixels/dimensões em `crates/live/tests/phase8.rs` e `phase8::live_view_dashboard_*` |
| **"Never ship a blank dashboard"** + **empty state com próxima ação** (`onboarding-and-activation.md`) | `design::empty_state(title, next_action)` em toda lista vazia: workspace sem assets, sidebar sem `vfx/*.toml` aponta `examples/vfx/explosion.toml` e `engine edit vfx <nome>`; dashboard sem eventos diz `Nenhum evento ainda. Rode engine cycle...`; painel Task mostra `sem tarefa definida`. | `crates/editor-gpui/src/design.rs`, `workspace_view.rs`, `vfx_sidebar.rs`; `crates/live/src/render.rs`, `builtin_plugins.rs`; `crates/editor-gpui/src/design.rs` comentário "nunca tela morta" |
| **"Design attention hierarchy to direct behavior, not just organize info"** + **"Guide eye — don't give every option equal weight"** + **Hick's Law / cognitive load** (`product-strategy-and-features.md`, `behavioral-science-toolkit.md`) | Ações primárias usam preenchimento accent (`Salvar`, `▶ Disparar`, `Validar`/`Loop: on` quando ativo); secundárias superfície+borda; ghost não compete. Uma única ação primária por barra. Sidebar = lista/plano/dependências; centro = preview/canvas; direita = inspetor. Controles de emissor agrupam por contexto (forma/burst/contínuo/limites) e só a validação do `VfxSession` decide. | `crates/editor-gpui/src/design.rs` (`button`), `sprite_chrome.rs`, `vfx_chrome.rs`, `vfx_preview.rs`, `vfx_inspector*.rs`, `vfx_emitter_form.rs`, `vfx_emitter_limits.rs` |
| **"Set default — it's the most underrated lever"** (`behavioral-science-toolkit.md`) | Padrões seguros: Live View começa com tema `default`, som desligado, `calm` explícito; `--sound`/`--theme`/`--calm` são escolhas visíveis no resumo. VFX novo nasce de template válido; preview/repetição usam seed determinística; botões de emissão mostram estado atual (`burst`/`contínuo`/`loop`). | `crates/live/src/{theme,lib}.rs`, `crates/app/src/live_cmd.rs`; `crates/editor-core/src/vfx_session.rs`; `crates/editor-gpui/src/vfx_emitter_form.rs` |
| **"Use precise numbers, not round ones, to signal truth"** (`behavioral-science-toolkit.md`) | Contadores exatos e unidades: `partículas 12/512`, `descartadas 3`, `duração 0.35s`, `checks 2x`, `ciclos/min`, `tick`, `seq`, `hash`, dimensões/frames/delays do GIF, `limite` e `descarte`. Limites e truncamentos aparecem (`dropped`, `truncated`, `has_more`), nunca somem. | `vfx_preview.rs` (`summary`, "Como ler"), `vfx_sidebar.rs` (`cost_kpis`), `live/render.rs`, `live/timeline.rs` (`dropped`), `live/metrics.rs`, `app/record.rs` |
| **"If a number is red, is the fix button right beside it?" / "so what?" test** (`revenue-centric-design.md`, `dashboards-and-data-viz.md`) | Erros de CLI são ≤150 tokens com `code`, `file`, `line`, `msg`, `fix`, `docs`; `E160/E161` apontam VFX/campo/dependência; `E162` diz como corrigir plugin/gravação; `E165` sugere `.gif`; `E150` dá `--features editor`. No editor, issues aparecem na sidebar com `code`, `msg`, `fix` e o botão de salvar/forçar fica na mesma barra. | `docs/fase8.md` (tabela E160–E166), `crates/editor-gpui/src/vfx_sidebar.rs`, `crates/app/src/{record,live_cmd,edit_cmd}.rs`, `crates/editor-core/src/vfx_session.rs` |
| **"Measure changes; don't argue from opinion"** + **"Treat interface as data"** (`revenue-centric-design.md`) | O feedback visual é verificável: dashboard PNG determinístico, GIF determinístico byte a byte, tema com warnings estruturados, limites/efeitos/duração assertados em testes, contadores reconciliados com eventos reais (`task_done` rejeitado após erro), preview VFX = runtime. | `crates/live/tests/phase8.rs`, `crates/app/tests/phase8.rs` (`record_exports_...`, `live_view_dashboard_...`), `crates/editor-core/tests/vfx_editor.rs` |
| **"Retention is built, not requested" / perceived progress** (`revenue-centric-design.md`) | Progresso visível sem ruído: streaks/combos, histórico de eventos na timeline com evidência e eventos relacionados, undo/redo e estado de save/conflito, revisão de código/assets e lacunas explícitas no time-lapse. Sucesso é silencioso (R13), sem celebração que atrapalhe o fluxo. | `crates/live/src/{metrics,timeline,timelapse}.rs`; `crates/app/src/{live_scrub,playtest_trace}.rs`; `crates/editor-core/src/{vfx_history,vfx_session}.rs` |
| **"Better design wins even when tech is worse"** — erro humano + linguagem única (`revenue-centric-design.md`, `SKILL.md`) | Uma só linguagem semântica em CLI, GPUI, Live View e record: `ok/error/change/new` com **cor + ícone** (check/alert/pencil/plus; nunca só cor), papéis de painel/fx vindos do mesmo `spec.rs`, tema TOML com contraste validado, `--calm` (≤160ms sem shake), som opt-in e limite de vozes. | `crates/live/src/{spec,theme,sound,render}.rs`; `crates/editor-gpui/src/design.rs`; `crates/editor-gpui/src/inspector.rs` (`badge("ok"/"erro")`) |
| **"Find the leaks before you rebuild the bucket"** + **"Leave the over-used parts alone"** (`revenue-centric-design.md`) | A auditoria manteve o contrato existente (CLI/TOON/TOML, R13, `engine check`/`cycle`, PNG+TOML como fonte de verdade) e corrigiu atritos localizados: estados vazios, ação primária, feedback semântico, propriedades VFX agrupadas, limite visível, warnings de tema e erros com `fix`, em vez de redesenhar o fluxo de jogo. | `docs/fase8.md`; `docs/fase7.md`; `crates/editor-gpui/src/{view,workspace_view,edit_view}.rs`; `crates/app/tests/phase8.rs` |

## Auditoria por interface

### 1. Editor de sprites (GPUI)

- **Fluxo:** `Workspace` (assets) → `EditView` (canvas + timeline/camadas) → `Inspector` (propriedades,
  metadados, diagnósticos). Não há tela morta: workspace vazio aponta o próximo comando;
  asset selecionado abre direto no canvas com zoom/pan e preview 1x.
- **Hierarquia:** `sprite_chrome.rs` usa `Salvar` como primário, `Validar`/`Recarregar` secundários,
  undo/redo/ghost discretos; badge de estado (`ok`/`erro`/conflito) e KPI de pixels/frames no
  inspetor; menu `Ctrl+K` reúne comandos sem poluir a barra.
- **Números/limites:** dimensões, frame atual, zoom, histórico (limite 64 MiB, E157), conflito
  externo E154 e validação E153 são mostrados com rótulo e cor semântica; erros de save têm
  ação de recarregar/forçar ao lado.
- **Evidência:** `crates/editor-core/tests/{canvas,paint_tools,shapes,selection_move,layers_frames,palette_meta,persistence_tileset,shell}.rs`;
  `crates/app/tests/phase7.rs` e `phase7_runtime.rs`; `editor-gpui` compila com `--features editor`.

### 2. Editor de VFX (GPUI) — ENG-08-01..03

- **Fluxo:** `vfx_sidebar` (lista `vfx/*.toml`, plano de composição em ordem de delay,
  dependências, diagnósticos) → `vfx_preview` (canvas 640x360 com o mesmo motor do runtime,
  `▶ Disparar` primário, `+ passo` secundário, `Reset`/`Loop` ghost, badges de domínio/seed e
  "Como ler" com partículas/limite/descarte) → `vfx_inspector` + `vfx_inspector_extra`
  (emissores, curvas/keyframes, gradiente, tela, tween/easing, composição).
- **Ação primária óbvia:** testar o efeito (`▶ Disparar`) e salvar (`Salvar` no chrome) são as
  únicas ações com accent; `Salvar` mostra estado/erro de conflito, `Forçar` é ghost explícito.
- **Estados vazios:** sem efeitos, a sidebar mostra `Nenhum vfx/*.toml` + como copiar
  `examples/vfx/explosion.toml` e abrir com `engine edit vfx <nome>`.
- **Validação única:** nenhum controle faz parse/validação própria; todo setter passa pelo
  `VfxSession` (erro E160 restaura documento/preview exatos; undo/redo; conflito E154; issues
  E161 atualizadas). O custo (`Cost::dropped/saturated`) e o domínio (`presentation` vs
  `simulation`) ficam visíveis em KPI/badges, não escondidos.
- **Evidência:** `crates/editor-core/tests/vfx_editor.rs` (8), `crates/editor-gpui/src/lib.rs`
  (`open_vfx_state_validates_before_ui`), `phase8.rs` (com feature `editor`).

### 3. Live View — dashboard, painéis, timeline, tema e som — ENG-08-04..07

- **Dashboard:** `render_dashboard` (PNG 640x360, `--out`) replica a hierarquia RCD: header
  `GENFLUST / LIVE VIEW` + tarefa + tema/calm/som, coluna esquerda `FOCO AGORA` (KPI e painéis
  plugáveis com estado vazio e instrução), centro `FEED DE OBSERVACAO` (ícone + rótulo +
  categoria, faixa de cor por role, efeito ativo/limpo) e base `TIMELINE` (contagem total/check/
  dropped, barras por evento e legenda de cores). O dashboard fica fora do framebuffer do jogo
  (R9); `paint_border` usa só moldura 1px.
- **Feedback semântico:** `spec.rs` mapeia cada evento para categoria, role, ícone e duração;
  `--calm` limita a 160ms e remove shake; tema TOML leniente reporta campos inválidos mas
  mantém fallback legível/contraste; `high_contrast` disponível; som é opt-in (`--sound`) com
  um timbre por role, síntese determinística e limite de 4 vozes; desligar som não suprime o
  feedback visual.
- **Contadores:** métricas derivam de eventos reais (streaks, `cycles_per_minute`, tarefas
  concluídas/rejeitadas, erros) e aparecem no resumo estruturado (`metrics`, `timeline`,
  `panels`, `sound`, `theme`, `warnings`, `package`, `bot`).
- **Painéis/Fx plugáveis:** `api::Panel`/`api::Fx` são read-only sobre `ObservationEvent`;
  plugins do projeto declaram `[[live]]` (`panel`/`fx`/`theme`) e opcionais inválidos viram
  diagnóstico visível sem quebrar a sessão; obrigatório inválido = E162.
- **Timeline/time-lapse:** timeline limitada a 256 com descartados contados, filtro por
  categoria, paginação, zoom 0/1/2 agregando por tick/categoria e seleção com entidade/evidência
  e eventos relacionados. `SessionPackage`/`playback_plan` preservam ordem, velocidade e
  lacunas explícitas sem inventar pixels de outra revisão.
- **Evidência:** `crates/live/tests/phase8.rs` (8), `crates/live/tests/live_view.rs` (3),
  `phase8::live_view_dashboard_metrics_panels_plugins_sound_and_package`.

### 4. CLI, erros e reprodução — ENG-08-06..08

- **Saída estruturada (R12):** `engine live` devolve `Value` pelo Formatter (TOON por padrão),
  com `--budget` e truncamento contado; `engine live --out` só grava o PNG quando pedido.
- **Erros acionáveis (R13):** `code` estável + local + `fix` + `docs` (≤150 tokens); E150 sem
  feature `editor`, E151 arquivo inexistente antes de abrir janela, E160–E166 com correção
  objetiva. Falhas de plugin opcional aparecem como diagnóstico, não stack trace.
- **`engine record`:** flags explícitas (`--frames`, `--fps`, `--scale`, `--overlay`,
  `--select`, `--out`), limites documentados e validados antes de alocar; GIF nativo
  determinístico (mesmos bytes para mesma seed/opções); cancelamento não deixa parcial;
  MP4 opcional explica a dependência `ffmpeg` e sugere GIF.
- **Scrub/playtest:** `Scrubber` restaura por snapshot+replay conferindo hash e recusa versão
  incompatível (E166); `BotTrace` é somente leitura (não altera inputs/RNG/hash) e grava
  `out/playtest.trace.toon` com pontos/deaths/heatmap/hash e truncamento explícito.
- **Evidência:** `crates/app/tests/phase8.rs` (8), `crates/app/tests/phase7.rs` (E150/E151),
  `crates/app/src/record.rs` (testes de validação/cancelamento), `record_gif.rs` (roundtrip LZW).

## Checklist de aceite RCD

- [x] Cada tela tem **uma** ação primária evidente e ações secundárias não competem.
- [x] Todo estado vazio diz o que fazer agora; todo erro traz correção ao lado.
- [x] Números têm rótulo/unidade e limites/descarte/truncamento aparecem.
- [x] Cor nunca é o único sinal: role = cor + ícone; tema valida contraste; `--calm` e som opt-in.
- [x] Linguagem semântica única entre editor, Live View, CLI e record.
- [x] Decisões visuais verificadas por testes/dados (PNG/GIF determinísticos, contratos de
  duração/limite/paginação) em vez de opinião.
- [x] Contratos existentes preservados (TOON, TOML, R9/R12/R13, 43/60 funções Luau).
- [ ] Renderização GPUI em display real (manual, fora do CI headless); typography/fontes do
  dashboard são bitmap fixo 5x7 (`dashboard_font.rs`), não há auditoria de leitores de tela.
