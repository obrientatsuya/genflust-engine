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
