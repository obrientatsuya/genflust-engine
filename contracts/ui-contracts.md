# UI contract: SCRIPTORIUM (tecno-medieval, preto e branco, ASCII art)

> Contrato entre Frontend (crates/editor-gpui) e Backend (crates/live) para o redesign da interface da engine.
> Fonte da verdade dos tokens em codigo: `crates/editor-gpui/src/design_tokens.rs` (editor) e
> `crates/live/src/palette.rs` (headless, 32 indices). Este documento fixa os valores que os dois lados
> tem que obedecer. Sem travessao (U+2014/U+2013). UI copy em ingles ASCII.

## 1. Direcao visual (fixada pelo dono; o brief vence)

**SCRIPTORIUM**: um scriptorium medieval reconstruido como terminal monocromatico.
- **Preto e branco apenas**: todo token e acromatico (R == G == B). Zero cor cromatica na interface.
- **Papel e tinta**: shell preto puro com tinta branca; superficie de trabalho branca (vellum) com tinta preta.
- **ASCII art**: ornamento e estrutura em ASCII 7-bit imprimivel (0x20..=0x7E), monoespacado, sem box-drawing Unicode.
- **Icones**: fonte de icones medieval RPG Awesome 0.0.2 (familia interna do TTF `rpg-awesome`; o CSS do pack usa o alias `RPGAwesome`) carregada no GPUI via add_fonts.
- **Texto affordance**: todo texto na interface luta pela propria existencia; estado/acao que so se explica
  com frase ganha affordance antes (forma, glifo, icone, atalho, inversao, posicao). Texto explicativo e ultimo recurso.
- **Modo Operate (impeccable)**: o mundo visual so empresta tipo, paleta, densidade e UM gesto assinatura
  (o cartouche ASCII + glifos medievais nas barras e reguas). Layout, navegacao e controles continuam os de ferramenta.
- **Conteudo do jogo nao muda**: framebuffer do jogo, pixels do sprite, preview de VFX e swatches da paleta do
  artista continuam coloridos (sao o conteudo, nao a interface). Fundo da area de trabalho e cromo sao P/B.

## 2. Tokens do editor (crates/editor-gpui/src/design_tokens.rs)

Todos os consts legados de `design.rs` continuam exportados com os mesmos nomes (46 arquivos importam).
Valores novos (todos R==G==B):

| Token | Hex | Papel | Contraste minimo exigido |
|---|---|---|---|
| `INK` | `#000000` | barra de programa / shell | - |
| `INK_DEEP` | `#000000` | palco escuro, controles mais fundos | - |
| `INK_RAIL` | `#0D0D0D` | rail esquerdo | - |
| `INK_HOVER` | `#1F1F1F` | hover/selecao no rail ou shell | - |
| `INK_LINE` | `#2A2A2A` | hairline sobre preto | - |
| `INK_TEXT` | `#FFFFFF` | texto primario sobre shell | >= 5.5:1 em INK |
| `INK_MUTED` | `#C4C4C4` | texto secundario sobre shell | >= 4.5:1 em INK, INK_RAIL |
| `INK_FAINT` | `#9E9E9E` | meta texto sobre shell | >= 4.5:1 em INK, INK_RAIL, INK_HOVER |
| `BG` | `#FFFFFF` | chao de trabalho (papel) | - |
| `PANEL` | `#FFFFFF` | paineis, cells | - |
| `SURFACE` | `#F2F2F2` | inputs, controles quietos | - |
| `ELEVATED` | `#E6E6E6` | linhas selecionadas, stamp neutro | - |
| `HOVER` | `#EDEDED` | hover wash em papel | - |
| `BORDER` | `#BDBDBD` | hairline em papel (nao texto) | - |
| `BORDER_STRONG` | `#4D4D4D` | contorno de input/canvas | >= 3:1 em BG |
| `TEXT` | `#000000` | tinta principal | >= 4.5:1 em BG/PANEL/SURFACE |
| `TEXT_MUTED` | `#3D3D3D` | tinta secundaria | >= 4.5:1 em BG/PANEL/SURFACE |
| `TEXT_FAINT` | `#595959` | meta texto | >= 4.5:1 em BG/PANEL/SURFACE |
| `ACCENT` | `#000000` | acao primaria em papel (botao preto solido) | - |
| `ACCENT_HOVER` | `#1F1F1F` | hover da acao primaria | - |
| `ACCENT_TEXT` | `#FFFFFF` | texto sobre ACCENT | >= 4.5:1 em ACCENT/ACCENT_HOVER |
| `GOLD` | `#FFFFFF` | destaque sobre shell (acao primaria no escuro) | - |
| `GOLD_HOVER` | `#E6E6E6` | hover do destaque | - |
| `GOLD_TEXT` | `#000000` | texto sobre GOLD | >= 4.5:1 em GOLD/GOLD_HOVER |
| `MARKER` | `#FFFFFF` | brackets de selecao/click ring sobre palco escuro | >= 3:1 em INK_DEEP |
| `OK` | `#000000` | fg do estado ok (sobre OK_BG) | >= 4.5:1 em OK_BG |
| `OK_BG` | `#E6E6E6` | tint do estado ok | - |
| `ERR` | `#000000` | fg do estado erro (sobre ERR_BG) | >= 4.5:1 em ERR_BG |
| `ERR_BG` | `#D6D6D6` | tint do estado erro | - |
| `WARN` | `#000000` | fg do estado aviso (sobre WARN_BG) | >= 4.5:1 em WARN_BG |
| `WARN_BG` | `#BDBDBD` | tint do estado aviso | - |
| `INFO` | `#FFFFFF` | fg do estado info (sobre INFO_BG) | >= 4.5:1 em INFO_BG |
| `INFO_BG` | `#4D4D4D` | tint do estado info | - |
| `CHANGE` | `#000000` | fg do estado mudanca (sobre CHANGE_BG) | >= 4.5:1 em CHANGE_BG |
| `CHANGE_BG` | `#D9D9D9` | tint do estado mudanca | - |

Regras:
- Estado nunca e so cor: todo estado carrega glifo/stamp (secao 6) e/ou inversao.
- Novos tokens so com papel definido aqui; o ramp e o da tabela (nada de hex solto pelo codigo).
- Constantes de layout (`SIDEBAR_W` 212, `INSPECTOR_W` 286, `WINDOW_W` 1280, `WINDOW_H` 760) inalteradas.

## 3. Paleta headless de 32 indices (crates/live/src/palette.rs)

Mesmos papeis por indice (contrato de temas/plugins), valores acromaticos:

| idx | papel | hex | | idx | papel | hex |
|---|---|---|---|---|---|---|
| 0 | bg | `#FFFFFF` | | 16 | high contrast surface | `#E6E6E6` |
| 1 | surface | `#FFFFFF` | | 17 | surface alt 2 | `#F2F2F2` |
| 2 | surface alt | `#F2F2F2` | | 18 | surface alt 3 | `#E6E6E6` |
| 3 | elevated | `#E6E6E6` | | 19 | ok bg | `#E6E6E6` |
| 4 | border | `#BDBDBD` | | 20 | error bg | `#D6D6D6` |
| 5 | text | `#000000` | | 21 | change bg | `#D9D9D9` |
| 6 | muted | `#3D3D3D` | | 22 | info bg | `#4D4D4D` |
| 7 | faint | `#595959` | | 23 | muted on ink | `#C4C4C4` |
| 8 | error fg | `#000000` | | 24 | surface alt 4 | `#E6E6E6` |
| 9 | change fg | `#4D4D4D` | | 25 | border strong | `#4D4D4D` |
| 10 | body | `#000000` | | 26 | ok fg | `#000000` |
| 11 | ok fg | `#000000` | | 27 | change fg | `#4D4D4D` |
| 12 | new/info fg | `#3D3D3D` | | 28 | accent | `#000000` |
| 13 | body alt | `#1F1F1F` | | 29 | muted alt | `#3D3D3D` |
| 14 | frame | `#000000` | | 30 | error fg | `#000000` |
| 15 | deep ink | `#000000` | | 31 | info fg | `#3D3D3D` |

- `Theme::default()` (indices) nao muda; `contrast_warnings()` do default tem que ficar vazio (todos >= 4.5:1 contra bg 0).
- Temas builtin (`default`, `high_contrast`, `neon`) continuam aceitos; todos resolvem dentro da mesma paleta P/B.
- Tema custom TOML com cor colorida nao existe (indice); nada a mudar.

## 4. Icones (RPG Awesome)

- Fonte: `https://raw.githubusercontent.com/nagoshiashumari/Rpg-Awesome/master/fonts/rpgawesome-webfont.ttf`
  (sobrescrever com `master` ou tag `v0.0.2`). Tamanho 148988 bytes.
  **sha256: `0e6bb47167ac866f369332fb505de076e600604509ddd48d911e714635bcde9a`**
- Destino: `crates/editor-gpui/assets/fonts/rpgawesome-webfont.ttf` (via `include_bytes!`).
- Familia no GPUI: `rpg-awesome`, que e o nameID 1 (family) do name table do TTF; o alias `RPGAwesome` do CSS nao existe no arquivo e pedir por ele cai no fallback (glifos PUA somem). Const `ICON_FONT_FAMILY = "rpg-awesome"`, com teste que le o name table do TTF e falha se divergir. Registro: `cx.text_system().add_fonts(vec![Cow::Borrowed(ICON_FONT_BYTES)])`
  uma vez antes de abrir a janela (em `window.rs` e `live_open.rs`). Falha de registro = erro explicito (R18), nunca silencioso.
- Mapa de glifos: baixar `https://raw.githubusercontent.com/nagoshiashumari/Rpg-Awesome/master/css/rpg-awesome.css`
  para `crates/editor-gpui/assets/fonts/rpg-awesome.css` e gerar `assets/fonts/rpg-awesome-map.tsv`
  (`nome<TAB>codepoint hex`, 496 linhas). O CSS agrupa seletores: `.ra-a:before, .ra-b:before { content: "<char>"; }`,
  e o char e o proprio glifo PUA (faixa U+E900..U+EAEE). Parser de referencia (node):
  `/((?:\.ra-[a-z0-9-]+:before,?\s*)+)\{\s*content:\s*"([^"]+)";?\s*\}/g`, nome = match de `\.ra-([a-z0-9-]+):before`,
  codepoint = `ch.codePointAt(0)`.
- `design_icons.rs`: enum `Icon` curado (subconjunto) com `glyph() -> char`, `name() -> &'static str`;
  todo `Icon` existe no TSV e no TTF. Conjunto sugerido (todos existem no CSS; codepoints conferidos):
  `anvil` U+E909 (build/check), `sword` U+E946 / `broadsword` (ferramenta desenho), `shield` U+EA96,
  `scroll-unfurled` U+EA8F (docs), `book` U+E93A (inspector), `cog` U+E970 / `gear-hammer` / `gears` (commands/validar),
  `save` U+EA8D (salvar), `hourglass` U+EA09 (timeline/play), `key` U+EA16 / `three-keys` (atalhos),
  `torch` U+EAD1 / `candle-fire` (LIVE), `crossed-swords` U+E97D (steps), `rune-stone` U+EA89 (brand),
  `tower` U+EAD2 / `guarded-tower` (projeto/cena), `gem` U+E9E0 (assets), `quill-ink` U+EA75 (sprite/draw),
  `lantern-flame` (preview), `compass` (guides), `skull` U+EAA1 (erro), `ringing-bell` (eventos),
  `clockwork`, `locked-fortress`, `metal-gate` (extras tecno-medievais).
  O Frontend escolhe o subconjunto final (>= 12 icones, <= 40) e registra no evidence.
- Licencas: `LICENSE.md` do Rpg-Awesome (BSD-2-Clause do repo; cabecalho do CSS: fonte SIL OFL 1.1, CSS MIT;
  iconografia derivada de Game Icons, CC BY 3.0). Copiar para `crates/editor-gpui/assets/fonts/LICENSE-rpg-awesome.md`
  e creditar em `docs/licencas.md` (RPG Awesome by Daniela Howe e Ivan Montiel; Game Icons game-icons.net CC BY 3.0).

## 5. ASCII art (crates/editor-gpui/src/design_ascii.rs)

- Conjunto 7-bit imprimivel apenas (`0x20..=0x7E`; sem tab, sem Unicode, sem acento).
- Registro de constantes (nomes fixos; desenho livre do Frontend, dentro dos limites):

| Const | Uso | Limite |
|---|---|---|
| `BRAND_CARTOUCHE` | marca na barra de programa (1 linha) | <= 64 col x 1 linha |
| `WORDMARK` | banner ASCII para estados vazios / abertura (multilinha) | <= 64 col x 10 linhas |
| `RULE_LIGHT` / `RULE_HEAVY` | divisorias nas reguas | <= 80 col x 1 linha |
| `EMPTY_LIVE`, `EMPTY_SPRITE`, `EMPTY_VFX`, `EMPTY_SCENE` | arte de estado vazio por superficie | <= 48 col x 8 linhas |
| `STAGE_CORNER` | marca de canto do palco | 1..=3 col x 1 linha |
| `KEY_BRACKET_L` / `KEY_BRACKET_R` | moldura do keycap | 1 col cada |

- Regras: nenhuma linha com espaco a direita; toda linha com largura <= limite; o ASCII nunca cobre o
  framebuffer do jogo nem pixels do canvas; toda funcao/const e pura (testavel sem GPUI).

## 6. Codificacao de estado (glifos; estado nunca so por cor)

| Estado | Glifo/stamp | Token fg/bg |
|---|---|---|
| OK | `[+]` | `OK` em `OK_BG` |
| ERROR | `[x]` | `ERR` em `ERR_BG` |
| WARN | `[!]` | `WARN` em `WARN_BG` |
| INFO | `[i]` | `INFO` em `INFO_BG` |
| CHANGE | `[~]` | `CHANGE` em `CHANGE_BG` |
| NEW | `[*]` | `INFO` em `INFO_BG` |
| LIVE | `[>]` | invertido: `ACCENT_TEXT` em `ACCENT` |
| PAUSED | `[||]` | `TEXT` em `SURFACE` com borda `BORDER_STRONG` |
| Selected row | `>` prefixo + inversao | `ACCENT_TEXT` em `ACCENT` |
| Disabled | glifo ausente + `TEXT_FAINT` | sem inversao |

## 7. Regra de texto-affordance (aplica-se a interface da engine TAMBEM)

Regra do dono (de `docs/templates/AGENTS.game.md`), agora valendo para a UI da engine:
todo texto na tela luta pela propria existencia; se estado/acao so se explica com texto, dar uma
affordance primeiro (forma, icone, atalho, inversao, posicao, glifo de estado); frase explicativa e ultimo recurso.

- `design_copy.rs` centraliza o texto de UI e a lista `BANNED_COPY` (frases que DEVEM sumir do crawler de UI):
  - "Loop and fps come from the animation metadata."
  - "Uses the Name above; choose a fresh name before importing."
  - "Creates assets/<name>.png + sidecar TOML."
  - "Document matches disk. Edits stay staged until Save."
  - "Ctrl+S saves. New / Import creates a sprite or imports PSD/PNG."
  - "This project runs from main.luau."
  - "Click an entity in the scene or the game."
  - "Select an entity in the outliner or stage."
  - "Select a tick above to inspect the event."
  - "Run a command or edit a file. Actions appear here."
  - "No actions yet. File edits, checks and trace events appear here."
  - "Waiting for the agent"
  - "Click/drag stage to select and move"
  - "320x180 scene space | click to select, drag to move Transform"
  - "Live preview | runtime Juice engine | same seed, same pixels"
  - "DRAW -> FRAMES -> PLAY -> SAVE"
  - "Drop PSD/PNG to import"
  - "1x" (vira glyph/affordance ou funde no rotulo da preview)
- Substituicoes: estado vazio = ASCII (`EMPTY_*`) + UMA acao primaria; dica de atalho = keycap + verbo curto
  (`[Ctrl+S] Save`); estado de documento = glifo `[+]`/`[~]` no chip de status; fluxo do sprite = 4 passos
  `[1]` `[2]` `[3]` `[4]` com passo atual invertido (sem frase).
- Limites testaveis: todo texto de UI em `design_copy.rs` com <= 28 chars, sem `.` final, sem palavra
  "click", "press", "you", "your"; `BANNED_COPY` nao aparece em nenhum `.rs` de `crates/editor-gpui/src` (teste
  varre o diretorio em tempo de teste).
- A regra tambem vai para `AGENTS.md` (secao de interface) e `DESIGN.md`.

## 8. Handoff entre os dois lados

- Frontend: `crates/editor-gpui/**` (design_tokens/ascii/icons/copy, design.rs, design_shell.rs, design_widgets.rs,
  window.rs, live_open.rs, *_chrome.rs, telas), `crates/editor-gpui/assets/fonts/**`, `DESIGN.md`,
  `docs/design-interfaces.md` (secao 9), `.impeccable/surfaces/editor-gpui.md`, `docs/licencas.md`, `AGENTS.md` (linha da regra de copy).
- Backend: `crates/live/src/palette.rs`, testes em `crates/live/tests/**`, ajuste de testes/fixtures que dependem
  da paleta (`crates/app/tests/phase5_runtime.rs`, `phase6_extra.rs`, `phase8.rs` se necessario), nada em editor-gpui.
- Ninguem mexe no que e do outro. Contrato divergente: para e avisa o Planner.

## 9. Icone da marca e titulos de janela (asset do dono, 29/12/2026)

- Asset: `crates/editor-gpui/assets/brand/icone_ascii.ico`, desenhado e fornecido pelo dono (arte ASCII P/B,
  tecnico-medieval). 45.512 bytes, 7 imagens (16 a 256 px, 32 bpp), sha256
  `2f1dc3c5cdf4a1a092dca8b47955415a93599b8f70bef9a6d6337590309d35a1`.
- Modulo `crates/editor-gpui/src/design_brand.rs` (compilado sem gpui na parte pura): `BRAND_ICON_BYTES`
  (`include_bytes!`), `BRAND_ICON_SHA256`, `BRAND_ICON_LEN`, `is_valid_ico`, `icon_file_path()` (grava o ICO
  embutido uma vez em `%TEMP%/genflust-brand-<sha12>.ico`) e `apply_window_icon(&gpui::Window)`.
- Janela (Windows): `apply_window_icon` pega o HWND via `raw_window_handle::HasWindowHandle`,
  `LoadImageW(LR_LOADFROMFILE)` nos tamanhos `SM_CXICON/SM_CXSMALL` e envia `WM_SETICON` BIG e SMALL.
  Fora do Windows e no-op (GPUI 0.2.2 nao expoe icone de janela). Semantica: best-effort cosmetico; falha nao
  bloqueia a janela (o texto/icones do design system ja tem erro explicito proprio).
- Titulos nativos (`TitlebarOptions.title`): `Genflust: Live View`, `Genflust: Sprite editor`,
  `Genflust: VFX editor`, `Genflust: Scene editor`.
- Exe: `crates/app/icon.rc` (`1 ICON ... icone_ascii.ico`) compilado por `crates/app/build.rs` com
  `embed-resource` (so quando `CARGO_CFG_TARGET_OS=windows`; a crate ja estava no Cargo.lock como dependencia do
  gpui). Da o icone do `engine.exe` no Explorer/taskbar. `raw-window-handle` 0.6 tambem ja estava no lock (dep do gpui).
- Testes: `crates/editor-gpui/tests/ui_brand.rs` (ICO valido, materializacao idempotente, wiring de
  `apply_window_icon` + `TitlebarOptions` em `window.rs`/`live_open.rs`, titulos por superficie, arquivos do
  recurso do exe).
