# Fase 8 — Editor de VFX + Live View completo

Status: **concluída em 2026-12-15** (ENG-08-01..ENG-08-08 e subtarefas).
Entrega verificável em testes Rust (`juice`, `editor-core`, `live`, `editor-gpui`,
`app`), fluxo CLI/TOML/PNG e exemplo `examples/vfx/explosion.toml`.

## Tasks e evidências

| Task | Entrega | Evidência |
|---|---|---|
| ENG-08-01 Editor de VFX | VFX como **parâmetro em TOML** (`vfx/<nome>.toml`, `schema = 1`): emissores `point/radial/cone/line/circle`, burst/contínuo, rate/duração/loop, vida/velocidade/gravidade/spin/rotação, limites (`MAX_EMITTERS = 4`, `MAX_COUNT = 256`, `MAX_RATE = 240`, `MAX_PARTICLES = 512`) e custo com `dropped` visível; `Juice::fx` prefere `vfx/<nome>.toml` aos builtins e executa o mesmo motor do preview; `engine edit vfx <nome>` exige `--features editor` (**E150**) e valida `vfx/<nome>.toml` antes da janela (**E151**); `engine check` valida VFX e dependências (**E160/E161**) | `crates/juice/src/{vfx_schema,vfx_validate,vfx_io,vfx_particle,vfx_runtime,vfx_preview}.rs`, `crates/editor-core/src/{vfx_session,vfx_edit,vfx_history,vfx_edit_fx}.rs`, `crates/editor-gpui/src/vfx_{view,chrome,sidebar,preview,widgets,emitter_form,emitter_limits}.rs`, `crates/editor-core/tests/vfx_editor.rs` (8), `crates/app/tests/phase8.rs`, `examples/vfx/explosion.toml` |
| ENG-08-02 Curvas, keyframes e gradiente | `Curve` com keyframes/tangentes, easing suportado (`linear/in/out/inout/outback`), interpolação determinística e clipping ao intervalo do efeito; propriedades `size/alpha/speed` editáveis com validação de tempo/valor e tempo duplicado seguindo regra explícita; `CurveProperty::range` e `curve_bounds` para o widget; gradiente **step only** com índices da paleta (0..31), até 8 cores, nunca cria cor fora da paleta; editor salva índices TOML, não hex | `crates/juice/src/curve.rs`, `crates/editor-core/src/{vfx_edit,vfx_session,vfx_edit_fx}.rs`, `crates/editor-gpui/src/vfx_inspector*.rs`, `vfx_editor.rs::curves_*`, `gradient_only_uses_palette_indices_and_supported_policy` |
| ENG-08-03 Tela, easing, tween, som e composição | `ScreenKind::{Shake,Flash,Hitstop,SlowMo}` com `TimeDomain::{Presentation,Simulation}` (tela/hitstop/slowmo afetam o domínio certo); `TweenSpec` limita propriedades (`x/y/hp/speed/scale`) e easings (`inout` etc.), validações **E160**; `SoundSpec` enfileira sons no mixer apenas com `audio` disponível; `composition_plan` ordena por delay (som, tela, emissores, tween); runtime `step_mode` reporta `hitstop`/`slowmo` no trace sem pular ticks de gameplay | `crates/juice/src/{vfx_schema,vfx_validate,vfx_runtime,ease}.rs`, `crates/juice/src/lib.rs`, `crates/script/src/{bind_juice,check}.rs`, `vfx_editor.rs::screen_profiles_tween_composition_and_dependencies_are_validated`, `phase8::hitstop_and_slowmo_are_simulation_domain_while_shake_does_not_skip_ticks` |
| ENG-08-04 Live View plugável | Contratos somente-leitura `Panel`/`Fx` em `api::observe` (`ObservationEvent` → `PanelLine`/`FxSignal`); crate `live` registra painéis/fx/temas builtin e plugins por `[[live]]` em `plugins/<nome>/plugin.toml` (`kind = panel\|fx\|theme`), com tema TOML leniente (campos inválidos/ausentes = fallback legível + warnings, contraste validado, fontes `bitmap_5x7/compact_3x5`, intensidade 0..3); plugin opcional inválido remove a ferramenta com diagnóstico, obrigatório falha **E162**; Live desligado não assina o barramento (`EventBus::subscriber_count() == 0`, custo zero) | `crates/api/src/observe.rs`, `crates/events/src/lib.rs`, `crates/live/src/{plugins,builtin_plugins,theme,spec}.rs`, `crates/live/tests/phase8.rs`, `phase8::live_view_dashboard_metrics_panels_plugins_sound_and_package` |
| ENG-08-05 Feedback semântico, contadores, som, calm/contraste e dashboard | Categorias estáveis com cor + ícone por role (ok=check, error=alert, change=pencil/new=plus) e linguagem única em feed/efeitos/painéis/timeline; efeitos ≤400ms (`--calm` ≤160ms, sem shake; moldura 1px nunca cobre o jogo); métricas reais: streaks de check/test, `cycles_per_minute`, `task_done` rejeitado após erro, contadores de erros; som chiptune opcional (`--sound`) com timbre por role, síntese determinística e limite `MAX_VOICES = 4`; dashboard PNG headless 640x360 com KPI acionável topo-esquerdo (F-pattern), estados vazios com próxima ação, timeline e tema/calm/som visíveis; `--out` grava o PNG | `crates/live/src/{spec,metrics,sound,summary,render,render_draw,dashboard_font}.rs`, `crates/app/src/live_cmd.rs`, `crates/live/tests/phase8.rs`, `crates/live/tests/live_view.rs`, `phase8::live_view_dashboard_metrics_panels_plugins_sound_and_package` |
| ENG-08-06 Timeline, scrub, trace do bot e limite de histórico | Timeline bounded `MAX_TIMELINE = 256` com contagem de descartados, filtro por categoria, paginação, zoom 0/1/2 (agrupamento por tick/categoria com contagem) e seleção com entidade/evidência e eventos relacionados; `Scrubber` grava hashes/inputs/snapshots (retenção configurável, `MAX_SCRUB_CHECKPOINTS = 64`) e restaura por replay até o tick com hash conferido, recusando mistura de versões (**E166**); `BotTrace` lê posição sem alterar inputs/RNG/hash, limita `MAX_TRACE_POINTS = 1024`, acumula deaths/heatmap 16px e hash determinístico; `engine playtest` grava `out/playtest.trace.toon` | `crates/live/src/timeline.rs`, `crates/app/src/{live_scrub,playtest_trace,playtest,playtest_repro}.rs`, `crates/live/tests/phase8.rs`, `phase8::{scrub_restores_exact_hash_and_rejects_version_mix,playtest_bot_trace_is_deterministic_read_only_and_written}` |
| ENG-08-07 Time-lapse por versões e lacunas | `SessionPackage` JSON (`out/live-session.json`) com `schema`, seed, revisão de código/assets, eventos ordenados, inputs, capturas com pixels+revisão+hash e snapshots; `engine live` grava snapshot final (`out/live-snapshot.toml`) e capturas das primeiras versões; `gaps` reporta snapshot ausente/artefato faltante; `playback_plan` preserva ordem real, junta capturas e snapshots sem duplicar tick, escala `hold_ms` por velocidade (`0 < speed ≤ 32`, inválido **E163**), marca captura incompleta/snapshot ausente como indisponível e **nunca reutiliza pixels de outra revisão** | `crates/live/src/{timelapse,timelapse_play}.rs`, `crates/live/tests/phase8.rs`, `phase8::live_view_dashboard_metrics_panels_plugins_sound_and_package` |
| ENG-08-08 `engine record` | Novo comando `engine record --frames N --fps F --scale S [--overlay] [--select K] --out arquivo.gif\|.mp4`: GIF89a nativo em Rust (paleta indexada 32 cores, LZW determinístico, delay em centésimos), timing por frame conforme 60Hz, overlay opcional, validação antes de simular (`frames 1..=3600`, `fps 1..=60`, `scale 1..=8`, `MAX_PIXELS = 64_000_000`, **E162**), cancelamento **E164** sem publicar parcial e limpando temporários, MP4 via `ffmpeg` externo opcional (`ENGINE_FFMPEG`) com ausência/falha **E165** e correção sugerida (GIF) | `crates/app/src/{record,record_gif,record_mp4}.rs`, `crates/app/src/{args,args_flags,dispatch,commands}.rs`, `phase8::record_exports_timed_gif_and_handles_mp4_limits`, `phase8::record_cancel_cleans_temp_and_example_vfx_is_valid` |

## Decisões e contratos públicos (ENG-08)

- **VFX TOML (`vfx/<nome>.toml`, `schema = 1`):** mesmos dados para runtime, `engine check`, preview do editor e composição. Campos principais: `seed`, `[curves.size|alpha|speed]` (`keys = [{t, value, [in], [out]}]`), `[gradient]` (`colors = [..]`, `policy = "step"`), `[[emitter]]` (`shape`, `burst`, `continuous`, `count`, `rate`, `duration`, `loop_emission`, `lifetime`, `speed`, `gravity`, `direction`, `spread`, `rotation`, `spin`, `radius`, `delay`, `texture`), `[screen]` (`kind`, `amplitude`, `duration`, `delay`), `[tween]` (`property`, `to`, `duration`, `ease`), `[[sound]]` (`name`, `volume`), todos validados por `VfxDoc::validate()`.
- **Determinismo do VFX:** seed fixa + hash por partícula; preview `VfxPreviewSim` usa o mesmo `Juice`/`step_mode` do runtime; mesmo TOML/seed produz partículas/cores/tela idênticos em 24+ frames; limite de partículas descarta excedente e expõe `Cost::dropped`/`saturated()` (custo visível, sem fallback silencioso).
- **Editor de VFX:** toda edição passa por `VfxSession::edit` (valida antes de alterar; preserva `before` exato em erro; grava histórico; recarrega preview; atualiza issues). Conflito externo no save usa revisão/hash do arquivo (**E154**) com `reload_external`/`ConflictPolicy::Overwrite`; salvar é atômico; template em memória só para novos efeitos nos testes (`open`), abrir efeito inexistente = **E151**.
- **Live View plugável:** `Panel` expõe `id/title/on_event/render` e `Fx` expõe `id/on_event/tick/active/reset` (≤5 métodos, leitura de `ObservationEvent`, nunca mundo/RNG/comandos). Plugins de projeto são declarativos no manifest (`[[live]]`) e entram no `LiveRegistry`; builtins cobrem `activity`/`task`. `LiveView` mantém feed ≤8, efeitos ≤8, timeline ≤256; observação não altera a simulação (R9).
- **Tema TOML:** `Theme::load_report` nunca falha por campo ruim: aplica fallback legível e devolve warnings exibidos no resumo (`theme: <nome>` + avisos), validando paleta 0..31, fonte suportada, intensidade e contraste mínimo; `high_contrast`/`accessible` embutido; `--calm` reduz duração/movimento; `--sound` é opt-in (sem som, visual continua).
- **Time-lapse:** revisão = `(code_hash, assets_hash)`; pacote serializa eventos/inputs/capturas/snapshots; `capture_for_revision` exige revisão exata; `playback_plan` marca lacunas/indisponibilidade em vez de inventar conteúdo; `speed` escala duração mantendo ordem.
- **Record:** opções validadas antes de montar/alocar; GIF é determinístico byte a byte para o mesmo seed/projeto/opções; overlay/select entram só quando pedidos; cancelamento limpa temporários e não publica artefato parcial; MP4 é opcional e falha com correção explícita (**E165**) sem impedir GIF/PNG.
- **Erros novos:** `E160` VFX inválido/faixa ou edição recusada; `E161` dependência VFX ausente (feature `audio`, textura, `juice.fx` inexistente); `E162` gravação inválida/limite ou plugin Live View obrigatório inválido; `E163` pacote/time-lapse inválido; `E164` gravação cancelada; `E165` codec MP4 ausente/falha; `E166` scrub com versão incompatível.
- **Design das interfaces:** decisões e auditoria RCD/Linear/Zed em [`docs/design-interfaces.md`](design-interfaces.md); tokens compartilhados em `crates/editor-gpui/src/design.rs` e render headless em `crates/live/src/render.rs`.
- **Sem API Luau nova:** `juice.fx` continua a mesma função; o TOML de VFX a alimenta. `llms.txt`/schema permanecem 43/60 funções; `engine record` é comando CLI novo documentado aqui e no dispatch.

## Aceite da fase (§9)

**Efeitos e visualização do trabalho usam dados e versões reproduzíveis.** Evidências:

- `vfx_editor::editor_saves_effect_that_runtime_reproduces_without_divergence`: edita → salva TOML → reabre → preview determinístico → runtime `Juice` com o mesmo TOML produz as mesmas partículas/cores/tela.
- `phase8::vfx_toml_drives_runtime_and_check_reports_dependencies`: `engine check`/`cycle` verdes com `vfx/boom.toml`, runtime determinístico por seed e som do TOML via mixer; E160/E161 para faixa/dependência/referência inválida.
- `phase8::live_view_dashboard_metrics_panels_plugins_sound_and_package`: `engine live --frames 2 --sound --out out/live.png` gera resumo com tema/métricas/timeline/painéis/som/bot/pacote, PNG 640x360, `out/live-session.json` sem lacunas e `out/live-snapshot.toml`; plugins opcionais/obrigatórios e tema parcial cobertos.
- `phase8::record_exports_timed_gif_and_handles_mp4_limits` e `record_cancel_cleans_temp_and_example_vfx_is_valid`: GIF com dimensões/frames/delays corretos, bytes idênticos entre execuções, overlay diferencia, limites/erros E162, MP4 sem codec E165 sem temporários, cancelamento E164 atômico; `examples/vfx/explosion.toml` carrega e valida.
- `crates/live/tests/phase8.rs` cobre categorias/ícones/calm/moldura, tema/fallback/warnings, métricas/combos, som/limite de vozes, plugins/registry, timeline paginação/filtro/zoom/evidência/limite, pacote/gaps/revisão/velocidade e dashboard PNG; `crates/app/tests/phase8.rs` cobre scrub/E166 e trace do bot determinístico/read-only.

## Limites declarados

- UI GPUI não é renderizada em display no CI headless: validada por compilação `--features editor`, testes de estado (`editor-core`/`editor-gpui`), `open_vfx_state` e fluxo CLI/TOML; o dashboard Live View tem render headless PNG testado por pixels/dimensões.
- `examples/vfx/explosion.toml` é um efeito de referência (arquivo TOML); para rodar num projeto copie-o para `vfx/explosion.toml` com `features = ["juice"]` (e `audio` se houver `[[sound]]`). O exemplo não inclui `[[sound]]`, então funciona só com `juice`.
- Live View headless grava resumo/PNG/pacote; não há player interativo de time-lapse nem painel em janela nesta fase (o `playback_plan` é o contrato testado).
- MP4 depende de `ffmpeg` no PATH ou `ENGINE_FFMPEG`; GIF é o caminho nativo sem dependência externa e não tem trilha de áudio.
- Scrub mantém snapshots em memória limitados por `max_checkpoints` (padrão constante 64); time-lapse limita capturas por execução (primeiras 8) e `engine record` tem os limites explícitos acima.
- Plugins Live View são manifestos declarativos (`[[live]]`) carregados por projeto; hot reload de plugin em runtime e FX customizados com lógica arbitrária ficam para a fase 9.

## Roteiro reproduzível

```bash
cargo test -p juice -p live -p editor-core
cargo test -p app --test phase8
cargo test -p app --features editor --test phase8
cargo test -p app --features editor --test phase7
cargo test --workspace
cargo check -p app --features editor
cargo tree -p app -e normal            # sem editor-core/GPUI
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
```

Smoke CLI (projeto com `features = ["juice"]` e `vfx/explosion.toml` copiado do exemplo):

```bash
engine check
engine cycle
engine live --frames 2 --sound --out out/live.png
engine record --frames 60 --fps 20 --scale 2 --out out/clip.gif
engine playtest --frames 20 --seed 42
engine edit vfx explosion              # build padrão: E150 com fix
cargo run -p app --features editor -- edit vfx explosion
```
