# Evidencias (fases 1 e 2)

Onde está a prova de cada item da fase 1. Rode `cargo test --workspace`; fixtures golden regeneram com `GEN_FIXTURE=1`.

Verificado em 2026-12-14: 192/192 testes verdes no working tree atual (192/192 no `main`), incluindo a fixture golden; `cargo fmt --check`, `clippy -D warnings`, `arch-check`, `token-budget`, `cargo test -p window --features desktop` (11/11) e `cargo check -p app --features desktop` verdes localmente (Windows) e na PR desta sessao (Ubuntu + Windows + Fedora).

| Item | Evidência |
|---|---|
| ENG-01-03 workspace/CI | `.github/workflows/ci.yml` (fmt/clippy/test/arch-check/token-budget, ubuntu+windows) — verde no main |
| ENG-01-04-S01 tipos/erros | `crates/api/src/error.rs` + uso em todos os crates; `cargo build -p api` isolado |
| ENG-01-04-S02 traits | `crates/api/src/contracts.rs` (4 traits, ≤5 métodos); fakes em `crates/api/tests/contracts.rs`; suíte compartilhada em `crates/contract-suite/src/lib.rs` |
| ENG-01-04-S04 substituição/falhas | `crates/api/tests/contracts.rs` (fakes + fakes que violam o contrato e são reprovados), `crates/gfx/tests/renderer_contract.rs` (`SoftwareRenderer` real), `crates/assets/tests/loader_contract.rs` (`Registry` real) — mesma suíte, mesmo contrato |
| ENG-01-04 composition root | `crates/app/src/lib.rs`/`project.rs`/`commands.rs` (único lugar com impls concretas); `crates/core/tests/tick_fakes.rs` (tick com passos falsos); `cargo xtask arch-check` agora valida a direção de dependência (R4), além de `cargo tree -p cli`/`-p core` |
| ENG-01-05-S01/S04 config/diagnóstico | `crates/cli/src/config.rs` (E020–E022 com `file`+`fix`); `crates/app/tests/cli.rs::missing_project_is_structured_error` |
| ENG-01-05-S02 caminhos | `crates/app/src/project.rs::project_path` (rejeita `..`/absoluto, E023); `crates/app/tests/evidence.rs::path_escape_is_rejected` |
| ENG-01-05-S03 capacidades | `crates/cli/src/config.rs` (E024/E025 com `fix`); `crates/app/tests/evidence.rs::unavailable_capability_is_structured_error`, `unknown_capability_is_rejected` |
| ENG-01-06 identidade geracional | `crates/ecs/tests/world.rs` (barrier, obsoleto, slot reutilizado, tags/nomes) |
| ENG-01-07-S01 SoA | `crates/ecs/src/soa.rs` (contiguidade, ordem estável, remoção O(1)); `world.rs::component_counts` |
| ENG-01-07-S04 serialização | `crates/ecs/src/snapshot.rs` (ordem canônica, transitório fora, roundtrip TOML) |
| ENG-01-07-S02/S03 componentes | `world.rs` (Transform/Sprite/Velocity; `sprite_requires_transform`) |
| ENG-01-08 barreiras | `world.rs::spawn_activates_at_barrier`, `kill_at_barrier...`, `kill_pending_cancels_spawn_at_barrier`, `invalid_batch_leaves_no_partial_state` |
| ENG-01-09 cena | `crates/core/src/scene.rs` (validate prévio, loader com local, mounts); `crates/app/tests/evidence.rs` (hello com cena) |
| ENG-01-10-S02 RNG | `crates/core/src/rng.rs` (mesma seed; `state_restore_resumes_sequence`) |
| ENG-01-10-S01/S04 trace/relógio | `crates/app/tests/evidence.rs::tick_trace_shows_fixed_phase_order` (`barrier,input,update,draw,raster,hash`); `crates/core/src/clock.rs` |
| ENG-01-11 VM Luau | `crates/app/tests/evidence.rs` (budget adversarial, require bloqueado, falha contida); `crates/script/src/lib.rs`; `crates/script/tests/errors.rs` (sintaxe, runtime e tipo de binding com `file`/`line` reais) |
| ENG-02-01-S01/S02 input | `crates/input/src/lib.rs` (down/pressed/released/axis por tick, fila na fronteira, ações → teclas), `crates/input/tests/input_contract.rs` (mesma suíte dos fakes); `engine.toml [input]` validado em `crates/cli/src/config.rs` (E028); bindings `input.*` em `crates/script/src/bindings.rs`; `crates/app/tests/input.rs` (ações `jump`/`right` chegam ao Luau) |
| ENG-02-02-S01 backend | `crates/window/src/desktop.rs` (winit 0.30 + softbuffer atrás da feature `desktop`; event loop, teclado→nomes canônicos, foco, resize, close); `engine run --window` em `crates/app/src/commands.rs`; build default sem a feature responde E105 |
| ENG-02-02-S02 escala/letterbox | `crates/window/src/lib.rs` (viewport com escala inteira/letterbox, `map_mouse`, `render_scaled` nearest); `crates/app/src/project.rs::window_buffer`; `crates/app/tests/window.rs` |
| ENG-02-02-S03/S04 pacing/suspensão | `crates/window/src/pacing.rs` (`Pacer` 60 Hz, catch-up 4, gap >250 ms, `FrameStats`/`--stats`, `--vsync on|off`, `--frames N`); amostra release 180 ticks: tick 0,10 ms, present 0,89 ms, fps 60,1 (`docs/medicoes.md`) |
| ENG-02-03-S01/S02/S04 eventos | `crates/events/src/lib.rs` (envelope kind/tick/origin/sequence/payload, assinantes com fila limitada, drop-oldest + contagem, `api::EventSink`); `crates/events` tests; `crates/app/tests/events.rs` (spawn/remoção e hash igual com/sem observador) |
| ENG-02-03-S03 instrumentação | `crates/app/src/observe.rs` publica `entity_spawned`/`entity_removed`/`state_changed`/`run_started`/`run_finished`/`error`/`missing_asset`; `commands::collect_check` publica `check_ok`/`check_fail`/`error`/`missing_asset`; teste `crates/app/tests/events.rs::observes_run_and_check_events` |
| ENG-02-04 formatos | `crates/fmt-text` (`--format text`), `crates/cli/src/tables.rs` (errors/missing/events/entities), `crates/cli/src/lib.rs::formatter`, `crates/app/src/main.rs` (`--format text`); TOON quoting/escapes em `crates/fmt-toon`; JSONL em `fmt-json::line` |
| ENG-02-05 state | `crates/app/src/state.rs` (projeção read-only, filtros tag/name/id, `--full`), `crates/cli/src/tables.rs::entities(_full)`, getters `World::name/tags`, testes `crates/app/tests/cli.rs::state_lists_entities_and_filters`/`state_invalid_filter_is_structured` |
| ENG-02-06 log JSONL | `crates/app/src/log.rs` (append-only `out/log.jsonl`, flush, rotação 1 MiB, filtros kind/tick, leitura), `run --log`/`engine log` em `commands.rs`, testes unitários + `log_writes_jsonl_and_reads_with_filter`/`log_missing_is_structured_error`; `fmt-json::line` |
| ENG-02-07 replay | `crates/input` (`InputEvent`, captura por frame), `crates/app/src/capture.rs` (JSONL -> TOON), `replay_format.rs` (encoder/decoder), `replay.rs` (`engine replay`, seed/hash), `run --record`; testes `crates/app/tests/replay.rs` (mesmo hash, E108/E109) |
| ENG-02-08 filmstrip/ascii | `crates/app/src/filmstrip.rs` (captura por frame + mosaico), `ascii.rs` (64x18 por luminância), `gfx::write_indexed_png`, getters `Project::framebuffer/palette`; testes `crates/app/tests/visual.rs` |
| ENG-02-09 overlay | `crates/app/src/overlay.rs` (grade/caixas/IDs/tick em comandos), `Project::set_overlay`, CLI `--overlay [--select N]` em run/screenshot/filmstrip/ascii; testes `crates/app/tests/overlay.rs` (pixels mudam, mundo nao) |
| ENG-02-09 profile/bench | `crates/app/src/profile.rs` (acumula ns por fase; tabela profile/bench), `Project::start_profiling/take_profile` e marcos `Instant` condicionais no `run_inner`; testes `crates/app/tests/profile.rs` (fases/hash e bench repetível) |
| ENG-02-10 diff | `crates/app/src/diff.rs` (changed/total/percent/bbox + PNG visual), `gfx::read_rgb/write_rgb_png`, `engine diff a.png b.png [--out]`; testes `crates/app/tests/diff.rs` (igual/diferente/E111) |
| ENG-E03 Bomberman | `examples/bomberman` (grid 13x11, bombas/explosoes, inimigos, power-ups, morte/reinicio, HUD), `crates/app/tests/bomberman.rs` (check, mesma seed = PNG, seed diferente muda, replay com input muda hash), ADR 0007 |
| Backlog import | 643 itens no `docs/arquivo/ENGINE_BACKLOG.toon`; 433 issues abertas (fases 4-11; fase 3 fechada); fase 11 com `scope:future`/Deferred; IDs e parentes criados a partir do backlog |
| ENG-02-01-S03/S04 input mouse/foco | `crates/window/src/lib.rs` (`Viewport::map_mouse`, `WindowInput::on_focus` limpa o `InputState`); testes de viewport/foco |
| ENG-01-17-S04 latência | `docs/medicoes.md` (30 amostras release: mediana 8,60 ms sem typecheck e 24,47 ms com o analisador) |
| ENG-01-12-S01/S02/S04 bindings | `crates/app/tests/evidence.rs::pending_kill_cancels_spawn_from_script`, `draw_cannot_mutate_world` (E016), `ent_pos_and_set_vel_roundtrip`, `pos_without_transform_is_error`, `set_vel_without_transform_is_error` |
| ENG-01-13 assets | `crates/assets/tests/registry.rs` (PNG real→paleta, corrompido=E100, placeholder estável/reusado) |
| ENG-01-14 raster | `crates/gfx/tests/golden.rs` (clear exato; retângulos clipping; fixture `fixtures/fase1.txt`) |
| ENG-01-15 sprites/fonte | `golden.rs` (flip/blit/fora da tela/sobreposição/empate estável; PNG vs LUT); `font.rs` (fallback de glifo desconhecido); `crates/app/tests/evidence.rs::camera_does_not_change_world_or_hash` |
| ENG-01-16 CLI/formatter | `crates/app/tests/cli.rs` (exit codes, stderr estruturado, artefatos); `crates/cli/tests/formats.rs` (roundtrip TOON↔JSON) |
| ENG-01-10-S03 matemática | `crates/core/src/math.rs` (Q16.16, saturação, sqrt, CORDIC) + `crates/core/tests/fixed.rs` (faixa, overflow, trig, golden hash); ADR 0005 revisado |
| ENG-01-02-S04 ponte | `crates/script/tests/bridge.rs` (roundtrip de buffer no CI + benchmark ignorado), `docs/medicoes.md` (FFI 63 ns/op, buffer 71,1 ns/op, copia 64 KiB), ADR 0006 |
| ENG-01-17-S01 typecheck | `crates/app/src/analyze.rs` (sidecar `luau-analyze` 0.750 vendorizado, `.luaurc` com globais, E052 com arquivo/linha); `crates/app/tests/cli.rs::script_type_error_is_detected_by_check`, `missing_analyzer_is_structured_error`; `tools/luau-analyze/` (VERSION/SHA256/LICENSE) |
| ENG-01-17-S02/S03 check | `crates/app/tests/cli.rs::check_ok_on_example`, `corrupt_asset_is_effective_error_not_silence`, `script_syntax_error_is_effective_error` |
| ENG-01-18 headless/screenshot | `crates/app/tests/evidence.rs::screenshot_png_dimensions_and_hash_fixture` (+ `crates/app/tests/fixtures/hello_f60_seed42.txt`); `crates/app/tests/cli.rs::screenshot_writes_artifacts_where_told` |

## Aceite da fase 1 (2026-12-14)

- **Ciclo de vida:** `cargo test -p ecs` 11/11 e `cargo test -p app --test evidence` 15/15.
- **Frame reproduzivel sem GPU:** `cargo test -p app --test determinism` 4/4 e `cargo test -p core --test fixed` 5/5 (+1 benchmark ignorado); fixture golden nos dois SOs.
- **Fluxo limpo:** em `examples/hello`, `engine check`, `engine run --frames 60 --seed 42` e `engine screenshot --frames 60 --seed 42 --out out/aceite-fase1.png` sairam 0; PNG de 1258 bytes.
- **Prototipos #7:** #8/#9/#10 fechados; #11 medido em `docs/medicoes.md` e decidido no ADR 0006 (FFI por chamada na fase 1/2; buffers na fase 6).
- **Cobertura:** 151/151 no workspace, 11/11 desktop; CI Ubuntu + Windows + Fedora na PR.

## Aceite da fase 2 (2026-12-14)

- **Inputs repetem estado/imagem:** `cargo test -p app --test replay recorded_inputs_replay_to_same_hash` (1/1) grava down/up em 3 frames, gera `inputs.toon` e `engine replay` reproduz o mesmo hash; `run_record_flags_write_and_replay_default_path` cobre o fluxo CLI.
- **Observação não altera gameplay:** `cargo test -p app --test events observation_does_not_change_the_frame_hash` (1/1) compara o hash com/sem assinante; `cargo test -p app --test determinism` passa 4/4.
- **Cobertura:** 150/150 no workspace, 11/11 em `cargo test -p window --features desktop`; fmt/clippy/arch-check/token-budget verdes.
- **Condicional:** trilha causal explicita fica para msg/evt (fase 3), pois nao ha eventos derivados no runtime da fase 2; `origin` + `sequence` preservam a ordem atual.

## Limites declarados

- **#53 (ambiente strict):** `require`/imports **não existem** na fase 1 (sandbox bloqueia; proposta). A rejeição é provada; suporte a módulos entra com os kits (fase 3+).
- **#60 (resolução de nomes):** placeholders são resolvidos uma vez e reusados (sem criação por frame); benchmark formal fica com o `engine profile` (fase 2).
- **#58:** cobre pendentes e ausência de Transform; consulta de posição (`ent.pos`) ainda não existe (#59).
- **#20 (troca de backend):** as traits de fronteira existem e a suíte roda nos dois lados; `Project` está em `app`, então trocar backend é mudar a composição do `app`, sem tocar `core`/`cli`.
- **#21 (suíte de contrato):** `AudioSink` só tem fake; `InputSource` tem implementação real (`crates/input`) e roda a mesma suíte.
- **#50 (Fixed):** o tipo Q16.16, testes e medicao existem; a migracao de `Transform`/`Velocity`/cena e `atan2` fica para a fase 3 e nao bloqueia o aceite de #50.
- **#83 (typecheck):** sintaxe/runtime/tipo de binding apontam `file`/`line`; `check` roda o `luau-analyze` 0.750 vendorizado e reporta `TypeError`/`SyntaxError` como E052. Lints (variável não usada etc.) ainda não falham o check. `LUAU_ANALYZE` sobrescreve o binário; plataformas não vendorizadas precisam dele. Os globais `gfx`/`ent`/`input`/`rnd` entram como `any` no `.luaurc`; assinaturas da API só serão typechecked quando o schema gerar `.d.luau` (R14).
- **#98 input:** `InputState` headless + bindings `input.*` e acoes `[input]`; backend desktop e `run --window` existem; replay coberto; falta amostra Linux de janela.
- **#110 eventos:** o barramento cobre spawn/remoção/state/run/check/erro/asset; o consumidor real (log/Live View) entra com #06.
- **#116 formatos:** `--format text` é humano e `toon` continua o padrão; `fmt-json::line` prepara JSONL, mas gravação/rotação de log ficam com #06.
- **#121 state:** projeção id/nome/tags/pos/vel/asset + gen/lifecycle em `--full`; controlador/relações ainda não existem no runtime. A consulta abre um projeto novo (build + load), não uma sessão viva.
- **#127 log:** `out/log.jsonl` opt-in, fila de 100k eventos e rotacao em 1 MiB; gravacao so headless (janela + `--log` retorna E107); trilha causal fica para msg/evt (fase 3).
- **#133 replay:** `run --record` grava JSONL incremental e converte para `inputs.toon`; `engine replay` reaplica antes de cada tick e exige seed/frames/hash iguais. A captura em janela compila via `FrameSource::finish`, mas o CI ainda nao abre janela; `engine record` de video (GIF/MP4) segue fora desta entrega.
- **#139 filmstrip/ascii:** `filmstrip` exige lista crescente de frames e grava um unico PNG; `ascii` usa grade fixa 64x18. A lista `--frames` com vírgula é exclusiva do filmstrip (E110 em outros comandos).
- **#144 profile/bench:** mede barrier/tick/raster/hash e o total headless; `profile` usa 120 frames e `bench` 300 por padrão. A medição liga timestamps só quando solicitada; não altera o hash.
- **#149 diff:** compara PNGs RGB8 e reporta percentual/bbox; `--out` pinta a regiao alterada em vermelho e o resto em cinza. Dimensoes diferentes retornam E111.

## Fase 3 (2026-12-14)

- **Bomberman:** examples/bomberman usa cena TOML, presets, 6 controladores, grid/physics, bombas/explosoes/power-ups, morte/reinicio e troca de cena. Roteiro completo em [fase3.md](fase3.md).
- **Check:** engine check -> check: ok (placeholders listados como missing_assets).
- **Test:** engine test -> 	est: ok (cinco cenarios Luau isolados). engine cycle -> cycle: ok.
- **Replay:** mesmo inputs.toon = mesmo hash; bomba muda o estado (ecbc9ae4b6c813a1 vs 8b3a1d5dbb50a121, 20 frames).
- **Visual:** screenshot --frames 30 --seed 42 gera PNG de 1604 bytes; seed diferente muda o mapa (teste omberman).
- **Contratos:** testes Rust cobrem controlador, mensagem/proximo tick, attach/detach/socket/ciclo/politica, fila/payload, cena e reinicio sem vazar entidades.
- **Onboarding:** engine new demo cria projeto; segunda chamada retorna E121; demo passa check/cycle.
- **Limitacao:** arte final humana (ART_TODO.md), um controlador por entidade e sem streaming de cenas.

- **GitNexus:** indice atualizado em 11e4dda (current). detect_changes --scope all = sem mudancas; auditoria do diff da fase contra ef809b0 = 64 arquivos, 345 simbolos, 85 fluxos, risco critical por amplitude (nao por simbolo isolado). impact de physics::step = 3 chamadores diretos (lower-bound); ScriptHost::new = 9 impactados (lower-bound); sync_controllers = 1 (LOW). Nenhum impacto HIGH/CRITICAL por simbolo. graph_integrity=unverified e isk=UNKNOWN foram tratados como incerteza, nao como seguranca; testes/gates cobrem o comportamento.

- **Physics/Bomberman:** Physics reutiliza buffers entre ticks e o app mantém uma instância no system; jogador/inimigos usam Velocity + physics::step (teste de 14 px/tick). Contato por frame, permutação de armazenamento, escopo/reentrância/limpeza de eventos e falha de scene.load cobertos em crates/physics/src/physics_tests.rs e crates/app/tests/fase3_events.rs.

## Fase 3: Q16.16, snapshot e MVP (2026-12-14)

- math::Fixed extraído para crates/math e reexportado por core; Transform/Velocity/Collider/cena/snapshot/física usam Q16.16. Testes core/tests/fixed.rs + cargo test --workspace verdes.
- engine snapshot save|restore e Project::snapshot/restore; schema 1 com mundo, props, collider, controlador, relação, sessão, filas por key, tick, frame_hash, cena e RNG. Teste pp/tests/snapshot.rs: roundtrip por arquivo/direto, fila entregue uma vez, RNG/tick/cena/sessão iguais após rollback.
- Escopo MVP testado: one_controller_per_entity_replaces_not_stacks; scene.load substitui cena, sem streaming/empilhamento.
- CI Linux fica adiado nesta rodada; arte final foi dispensada pelo dono — placeholders caixa+rótulo são aceitos.

- **GitNexus (Q16.16/snapshot):** detect-changes contra f3e5411 = 46 arquivos, 131 símbolos, 39 fluxos, critical por amplitude; sem partial após reindexar. impact: Velocity LOW (1), ProjectSnapshot LOW (2); Fixed/Transform UNKNOWN sem chamadores resolvidos (não lido como seguro), testes/gates cobrem.
- **Snapshot CLI:** engine snapshot save/restore no Bomberman em frame 10; restore devolve hash 243547cf2cb88c43 e filas/RNG/cena/tick coerentes.

## Fase 4 (2026-12-14)

- **Schema/contratos:** crate `schema` + `engine api [--emit api|d.luau|editor|docs] [--out]`; `new` gera `types/engine.d.luau`; `check` valida componentes de cena contra o schema. Evidência: `cargo test -p schema` (5/5) e `crates/app/tests/phase4_check.rs` (5/5).
- **Check/lints/sugestões:** E060–E066 com fix; typecheck `main.luau`+`controllers/`; data graph de todas as cenas/controllers/presets/sockets/plugins/invariantes; "did you mean" em preset/componente/controller/entidade/evento/mensagem/filtro. Evidência: `phase4_check` (lints + grafo + check de invariantes/plugins) e `phase4_why` (sugestões state/why).
- **Sessão/hot reload/eval/dev:** `Session`/`LocalServer`/`request` JSONL loopback com Hello/Tick/State/Eval/Reload/Snapshot/Shutdown, pausa E138, recuperação `out/session.toml`, eval com rollback E054, `engine dev` watcher e falha mantendo VM antiga. Evidência: `phase4_runtime::session_service_roundtrips_pause_and_recovers`, `hot_reload_preserves_world_and_failure_keeps_old_vm`, `eval_inspects_mutates_and_rolls_back_on_error`, `dev_cli_runs_headless_and_reports_ok`.
- **Snapshots/rewind:** checksum E045, identidade E046, input keys/frame, escrita atômica, retenção por diretório; rewind checkpoints+inputs com ramificação invalida futuro e E131 fora da retenção; CLI `rewind` 60→50 verificado. Evidência: `phase4_snapshot_git` (4/4), `phase4_runtime::rewind_restores_hash_and_branches_invalidate_future`, `goldens`.
- **Invariantes/playtest:** `invariants.toml` seguro (E124/E125, from/to/every, limite 64) e `engine playtest` (inputs determinísticos, crash/invariant/nan/leak/softlock/timeout, repro `out/playtest.toon` replay E050). Evidência: `phase4_runtime::invariants_fail_and_respect_schedule`, `playtest_detects_objective_symptoms_and_saves_repro`.
- **Registry/plugins:** `crates/registry` (4/4: ordem estável, feature flag, E080/E081/E082); plugins `plugin.toml` validado, dependências topológicas, fs none/project, opcional/obrigatório, `plugin add|rm|list|info`. Evidência: `phase4_plugins` (4/4), `check` com E094/E095/E096.
- **Why:** `why invisible/not-moving/no-message/no-event/relation/detached/no-sound` com causas/evidência/fix e sugestões. Evidência: `phase4_why` (3/3).
- **Determinismo/goldens:** `state_hash` canônico, continuação pós-restore idêntica, observação on/off não muda estado/hash, fixture `crates/app/tests/fixtures/fase4_matrix.txt` (7 casos: hello, Bomberman seeds/input, snapshot restore, rewind) e matriz de replay por seed. Evidência: `cargo test -p app --test goldens` (3/3); Linux fica com o job Ubuntu do CI usando o mesmo arquivo.
- **Arquitetura/CI/Git:** `xtask arch-check` valida R1/R2/R4/ciclos/membros/API (134 arquivos, 7 traits, 34 funções API), exclusão `@generated`; CI roda suítes de contrato/schema/registry; `cycle` cria checkpoint `engine/auto` isolado (index temporário, sem tocar HEAD/index do usuário, exclui `.env`/`out`/`notes.txt`), opt-out config/env, lock/conflito/sem-git diagnosticados. Evidência: `cargo xtask arch-check`, `phase4_snapshot_git::git_checkpoint_is_isolated_and_respects_policy`, `git_checkpoint_is_clear_without_git`.
- **Gates finais (Windows, 2026-12-14):** `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` ok; `cargo xtask arch-check` ok; `cargo xtask token-budget` ≈1548/3000; `cargo test --workspace` 236 passaram (0 falhas, 2 ignorados de benchmark); `cargo test -p window --features desktop` 11/11; `cargo check -p app --features desktop` ok; `llms.txt` atualizado (novas flags/comandos/erros).
- **GitNexus (fase 4):** `analyze --index-only` reindexou 2.971 nós/6.802 arestas/156 fluxos (current em `eng/fase-4`); `detect-changes --scope all` = 85 arquivos/718 símbolos/98 fluxos, `risk: unknown` e `partial` apenas porque `crates/core/src/lib.rs` só mudou reexports (sem símbolos mapeados); tratado como incerteza, não como segurança. Impact: `collect_check` LOW (4 impactados, 2 diretos, 3 fluxos); `ProjectSnapshot` ambíguo (Struct LOW 2 / Impl UNKNOWN); `graph_integrity: unverified`; comportamento coberto por testes/gates.
