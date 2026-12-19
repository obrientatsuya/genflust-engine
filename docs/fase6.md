# Fase 6 — Juice, kits e performance medida

Status: concluída em 2026-12-14. Entrega verificável em testes Rust, CLI e
`cargo xtask perf-budget` (manual/self-hosted).

## O que entrou

| Task | Entrega | Evidência |
|---|---|---|
| ENG-06-01 juice opcional | crate `juice`: `shake`, `hitstop`, `tween`, `squash`, `burst`, `fx` em Rust (batch/determinístico), partículas sem entidades, shake aplicado aos comandos e hitstop na fronteira do tick; sem RNG da simulação | `crates/juice`, `crates/script/src/bind_juice.rs`, `crates/schema/src/functions_juice.rs`, `tests/phase6.rs::juice_and_audio_are_optional_capabilities` |
| ENG-06-02 áudio opcional | crate `audio` com `Mixer` (`AudioSink`, sem dispositivo obrigatório), `snd.play(nome,[vol])`, contrato de volume 0..1/mute/stop; sem `features=["audio"]` responde E146 com correção; `why no-sound` diferencia ausência de capacidade de mixer ativo | `crates/audio`, `crates/script/src/bind_audio.rs`, `src/project_extra.rs::played_sounds`, `tests/phase6.rs` |
| ENG-06-03 sidecars TOML | `assets::AssetMeta` carrega `<stem>.toml` (frames/fps/pivot/hitbox/tags/`[[animation]]`) ao lado do PNG; sidecar inválido/orfão = E148; `engine assets [--full]` lista nome/tamanho/frames/tags/pivô/hitbox/animações | `crates/assets/src/meta.rs`, `src/assets_cmd.rs`, `check.rs`, `tests/phase6.rs` (seção assets) |
| ENG-06-04 art todo | `engine art todo` lista pendências + sprites ausentes; `engine art todo <nome> [16x16] [frames] [desc]` registra seção determinística em `ART_TODO.md`, idempotente e sem gerar pixels | `src/art_cmd.rs`, `tests/phase6.rs` |
| ENG-06-05 kits e scaffold | `engine new <nome> --template platformer|topdown|shmup|puzzle` gera projeto com cena/controlador/kit executável; `engine new --template none` mantém o mínimo; `engine scaffold system|entity|controller|scene <nome>` gera Luau/TOML com TODO/tipos, sem sobrescrever | `src/templates.rs`, `src/scaffold_cmd.rs`, `src/newcmd.rs`, `tests/phase6.rs::templates_and_scaffold_generate_valid_projects` |
| ENG-06-06 buffer e GC | `ecs::PositionBuffer` SoA contíguo reutilizado (raw+x+y) para tooling/bridge; `ScriptHost::gc_step` roda passo incremental de 4 KiB no fim do frame | `crates/ecs/src/bridge.rs`, `crates/script/src/eval.rs::gc_step`, `tests/phase6.rs::gc_budget_and_position_buffer_keep_observable_state_stable` |
| ENG-06-07 perf-budget | `cargo xtask perf-budget --machine <nome>` lê `perf/baselines.toml`, roda `engine bench` no `examples/hello` e falha se fps <95% do baseline; nunca no CI compartilhado | `xtask/src/perf_budget.rs`, `perf/baselines.toml`, `.github/workflows/perf-budget.yml` |

## Aceite da fase (§9)

**Um kit melhora o jogo de referência sem obrigar outros projetos a carregar
suas capacidades:** templates são dados/código gerados apenas no projeto que
escolhe `--template`; `juice`/`audio` só existem com `features = [...]`, e sem
elas o binding devolve E146 em vez de ativar um módulo silenciosamente (R18).
Os quatro templates (`platformer`, `topdown`, `shmup`, `puzzle`) passam
`engine check` + `engine cycle` nos testes; `topdown`/`shmup` exercitam juice
opcional. O jogo de referência continua carregando só `window/live` quando
compilado desktop.

## Medições e limites

- `cargo xtask perf-budget --machine dev-windows` local (debug):
  `engine bench` ≈4050 fps, baseline declarado 1000, piso 950 → ok. Números
  locais não são baseline de CI; o workflow é manual/self-hosted.
- `engine bench --frames 300` é o mesmo caminho determinístico da fase 2;
  `perf-budget` é a guarda de regressão de 5%.
- GC roda passo incremental de 4 KiB por frame; a pausa do GC não é um
  contrato de p99 medido neste MVP (perfil dedicado fica para a fase 8/9).
- **Áudio:** `Mixer` em memória é o backend de referência desta fase; um
  backend de dispositivo (ALSA/WASAPI) continua opcional e não é exigido para
  rodar/testar. `snd.play` valida nome/volume e respeita mute/stop.
- **VFX:** `juice.fx` tem efeitos embutidos (`explosion`, `hit`, `dust`); VFX
  TOML do editor e timeline entram na fase 7.
- **Kits:** templates são built-in no binário; plugins Luau oficiais em
  `kits/` com registry completo podem reutilizar a mesma estrutura, mas não
  são carregados por projetos que não os habilitam.
- **Bridge:** `PositionBuffer` é reutilizado e testado, mas `ent.pos` continua
  FFI por chamada; a decisão de mover o hot path para buffer fica condicionada
  a perfil do jogo de referência (ADR 0006/R19).

## Roteiro reproduzível (smoke)

```bash
cargo test --workspace
cargo test -p window --features desktop
cargo check -p app --features desktop
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
cargo xtask perf-budget --machine dev-windows
```

```bash
cd examples/bomberman
../../target/debug/engine.exe assets --full
../../target/debug/engine.exe art todo
../../target/debug/engine.exe scaffold controller enemy_ai
../../target/debug/engine.exe new demo --template platformer
cd demo && ../../target/debug/engine.exe cycle
```

Resultado observado localmente (2026-12-14): workspace tests verdes; `phase6`
4/4; `phase4_why`/`evidence` preservados; `perf-budget` ok; `engine assets`
expõe sidecar; `engine art todo`/`scaffold`/`new --template` geram arquivos e
`engine cycle: ok`.

## Complemento 2026-12-19 (ENG-06-01/02/03/04/05/06/07/08/09/10/14/16/17)

- **ENG-06-01 buffer de comandos:** `ecs::CommandBuffer` (registros fixos de
  24 bytes, duas fases) valida tamanho/versão/opcode/reservados e handles
  vivos antes de mutar; lote malformado ou obsoleto devolve E172 sem corromper
  o mundo. `PositionBuffer` continua a leitura SoA; ADR 0006 revisado.
- **ENG-06-02 memória/GC:** `[script] memory_limit_kib` (padrão 65536 KiB,
  mínimo 512 KiB) aplica limite de heap Luau; estouro vira E171 com fix e o
  projeto recupera após corrigir o script. `gc_step` 4 KiB e `PositionBuffer`
  reutilizado seguem cobertos.
- **ENG-06-03 perf-budget/report:** `perf/baselines.toml` declara
  `warmup_frames`, `sample_frames`, `profile`, `hardware`, `tier`;
  `cargo xtask perf-budget --machine <nome>` roda warm-up + 2 amostras e
  reporta spread/fps/piso; `--report [--out docs/perf-report.md]` mede boot,
  tamanho do binário release e RSS idle contra 100 ms/5 MB/30 MB. Perfil
  `low-end` declarado com baseline conservadora.
- **ENG-06-04 física:** `SpatialHash` incremental (células 32 px) usado por
  `Physics::step`, `can_sweep` e `query_overlaps`; `raycast_all`/`raycast`
  ordenam por distância e empate por handle; `phys.raycast`/`phys.tile_solid`
  no contrato; `Physics::set_broadphase(false)` permite medir/desligar a
  capacidade e projetos sem colisores/velocity pulam o system.
- **ENG-06-05 animação:** `Registry::reload_metadata` recarrega sidecars
  atomicamente no `Project::hot_reload`, limpa crops em cache e rejeita
  metadados inválidos mantendo o registro/VM anterior (sem frame fora do
  atlas quando a animação encolhe).
- **ENG-06-06/07 tilemap e navegação:** `TileMap` ganhou `solid` opcional
  validado, `Registry::tile_solid` responde colisão opcional sem physics no
  render; `NavGrid` implementa A* determinístico com orçamento (`nav.path`,
  `nav.path_many`, E153/E173) e roundtrip TOML preservado.
- **ENG-06-08 áudio:** `Mixer` com canais fixos `sfx|music|voice`, pool de 64
  slots pré-alocado (sem alloc em `play`), saturação por canal com
  diagnóstico E146; componente `audio_source` (schema/cena/ECS/snapshot),
  preset `speaker` e `snd.play_source(e)`; attach/detach preservam
  sound/volume/channel.
- **ENG-06-09/10 juice:** `juice.trail` e `juice.number` (tipos/limites/
  snapshot/decorate), pool de partículas pré-alocado com teste de 0 alocações
  em regime estável e composição/ordem/clipping golden em framebuffer.
- **ENG-06-14 kits:** `kits/gameplay` com controllers Luau de inventário,
  equipamento, câmera e diálogo usando attach/detach/mensagens/escalares,
  documentação de composição/limites em `kits/gameplay/docs/README.md` e teste
  integrado com plugin habilitado.
- **ENG-06-16/17 Luau nativo e raster:** feature Cargo `luau-jit` opt-in
  (`script/luau-jit`, `app/luau-jit`) com fallback interpretado determinístico
  e benchmark em `crates/script/tests/luau_jit.rs`; raster com clipping
  prévio, `fill_rect`, fast path de sprite opaco e LUT de paleta, com teste de
  equivalência e benchmark `crates/gfx/tests/raster_opt.rs`.
- Evidências: `crates/app/tests/{phase6_extra,phase6_world,phase6_render}.rs`,
  `crates/assets/tests/tilemap_nav.rs`, `crates/audio/tests/mixer.rs`,
  `crates/juice/tests/alloc_budget.rs`, `crates/gfx/tests/raster_opt.rs`,
  `crates/script/tests/luau_jit.rs`, `kits/gameplay/`, `docs/medicoes.md`.
### Fronteira do hot path (#385)

- Callbacks Luau `update(dt)`/`draw()` não devem alocar por frame (lints
  E060/E061 no `check`); controladores usam as mesmas regras.
- Systems Rust trabalham em buffers reutilizados entre ticks:
  `PositionBuffer`, `CommandBuffer`, `Physics` (spatial hash/candidatos),
  pool do `Juice` (partículas/trails/numbers) e pool fixo do `Mixer`.
- A API pública continua `ent.*`/`gfx.*`/`juice.*`/`snd.*`; FFI por chamada
  permanece no caminho de script até `engine profile` justificar migrar uma
  operação quente para buffer (ADR 0006/R19). GC incremental de 4 KiB roda no
  fim do frame.