# Fase 4 — Contratos, diagnóstico e módulos

Status: concluída em 2026-12-14. Entrega verificável em testes Rust e CLI
(`cargo test --workspace`, `cargo xtask arch-check`, `cargo xtask token-budget`).

## O que entrou (ENG-04-01 … ENG-04-14)

| Task | Entrega | Evidência principal |
|---|---|---|
| ENG-04-01 schema público | crate `schema` (fonte única R14): componentes, funções, payload, versões `scene/snapshot/plugin=1`, `Version`/`VersionReq`; `engine api [--emit api|d\.luau|editor|docs] [--out]`; `engine new` gera `types/engine.d.luau`; `check` valida componentes de cena contra o schema | `crates/schema`, `crates/app/tests/phase4_check.rs::api_emits_deterministic_contracts_from_single_schema`, `new_generates_types_and_clean_project_cycles` |
| ENG-04-02 check + lints | valida todas as cenas/controllers/sockets/parents/presets/plugins/invariantes; sugestões "did you mean" (preset, componente, controller, entidade, evento, mensagem, filtro); lints estáticos E060–E066 com `fix`; typecheck Luau em `main.luau` + `controllers/`; runtime separado em `playtest`/invariantes | `crates/app/src/{analyze,lints,datagraph,suggest,state}.rs`, `tests/phase4_check.rs::check_catches_agent_lints_with_fix`, `check_validates_data_graph_and_suggests_names` |
| ENG-04-03 sessão local | protocolo JSONL versionado (`Hello/Tick/State/Eval/Reload/Snapshot/Shutdown`), transporte loopback `127.0.0.1`, operações na fronteira de tick, pausa E138 e retomada por reload/snapshot; `Session::recover_from`; `LocalServer`/`request` exportados | `crates/app/src/session.rs`, `session_wire.rs`, `tests/phase4_runtime.rs::session_service_roundtrips_pause_and_recovers` |
| ENG-04-04 hot reload + eval + dev | `Project::hot_reload` compila em VM nova preservando mundo/RNG/props/tick/filas e mantém VM antiga em falha; `Project::eval`/`engine eval` em VM sandbox com orçamento e rollback por snapshot (E054); watcher polling e `engine dev [--frames] [--timeout]` pausa/recupera falha de script | `crates/script/src/{eval,plugins}.rs`, `crates/app/src/{devcmd,evalcmd}.rs`, `tests/phase4_runtime.rs::hot_reload_preserves_world_and_failure_keeps_old_vm`, `eval_inspects_mutates_and_rolls_back_on_error` |
| ENG-04-05 snapshots | schema 1 completo agora inclui input down/frame e identidade de código/assets; envelope com `format`, `schema`, `checksum` (E045), identidade divergente E046; escrita atômica `.tmp`+rename+fsync; `snapshot save` em diretório aplica retenção `[snapshot] keep` | `crates/app/src/{snapshot,snapshotcmd,fingerprint}.rs`, `tests/phase4_snapshot_git.rs` |
| ENG-04-06 rewind | checkpoints periódicos (`[rewind] every`/`max_checkpoints`), log de inputs por tick, `rewind_back` restaura checkpoint e reproduz até o alvo; ramificação invalida checkpoints/inputs futuros; retenção estourada = E131; CLI `engine rewind <frames>` | `crates/app/src/{rewind,rewindcmd}.rs`, `tests/phase4_runtime.rs::rewind_restores_hash_and_branches_invalidate_future` |
| ENG-04-07 invariantes | `invariants.toml [[invariant]] expr` com parser seguro próprio (sem Luau): caminhos (`player.hp`, `pos.x`, `vel.y`, `count.tag`, `tick`), `ent.count('tag')`, aritmética/comparação/lógica; agenda `from/to/every`; custo máx 64 invariantes/240 chars (E124); violação E125 integrada a `run/test/cycle/playtest` | `crates/app/src/{invariants,invariants_expr,invariants_parse}.rs`, `tests/phase4_runtime.rs::invariants_fail_and_respect_schedule` |
| ENG-04-08 playtest | `engine playtest [--frames N] [--seed S] [--timeout MS]`: política de inputs determinística pelas ações do `engine.toml`, sintomas objetivos `crash/invariant/nan/entity_leak/softlock/timeout`, resumo limitado, repro reduzido em `out/playtest.toon` reproduzível por `engine replay`; limites em `[playtest]` | `crates/app/src/playtest.rs`, `tests/phase4_runtime.rs::playtest_detects_objective_symptoms_and_saves_repro` |
| ENG-04-09 registry Rust | crate `registry`: módulos base + capacidades feature-gated, versões/requires com `VersionReq`, ordem topológica estável, erros E024/E025/E080/E081/E082; integrado a `Project::build` (`engine.toml features`); backends substituíveis cobertos pela suíte de contrato compartilhada | `crates/registry`, `crates/contract-suite`, `crates/app/tests/phase4_plugins.rs` (diagnósticos de dependência) |
| ENG-04-10 host Luau | `plugins/<nome>/plugin.toml` (schema/name/version/api/requires/entry/fs/optional/l0) validado (E090–E096); dependências topológicas com diagnóstico de ausente E094 e ciclo E095; `fs = none|project` mediado por `project.read` (E023/E093); falha obrigatória pausa com diagnóstico E092, opcional desativa em `disabled_plugins`; CLI `engine plugin add|rm|list|info`; `[plugins] enabled` | `crates/app/src/{plugins,plugins_manifest,plugincmd}.rs`, `crates/script/src/plugins.rs`, `tests/phase4_plugins.rs` |
| ENG-04-11 why | `engine why <pergunta>` com causas ranqueadas/evidência/fix: `invisible`, `not-moving`, `no-message`, `no-event`, `relation/detached`, `no-sound` (diagnóstico de áudio preparado); sugestões de entidade/evento/mensagem | `crates/app/src/{why,why_view,why_comm,why_audio}.rs`, `tests/phase4_why.rs` |
| ENG-04-12 determinismo | `Project::state_hash` canônico (snapshot TOML determinístico); fixture compartilhada `tests/fixtures/fase4_matrix.txt` (hello, Bomberman seeds/input, snapshot restore, rewind); matriz de replay gravada/reproduzida por seed | `crates/app/tests/goldens.rs`, `tests/fixtures/fase4_matrix.txt` |
| ENG-04-13 arch-check | `xtask` dividido; R1 ≤300 (alvo 200), R2 traits ≤5 métodos, R4 direção + ciclos + membros do workspace, orçamento de API pública (≤60, atual 34), exclusão `// @generated`; CI ganhou passo explícito das suítes de contrato/schema/registry | `xtask/src/{arch,arch_deps}.rs`, `.github/workflows/ci.yml` |
| ENG-04-14 checkpoint Git | após `cycle: ok` cria commit em `engine/auto` sem trocar branch/HEAD nem tocar index do usuário (temp `GIT_INDEX_FILE`/`commit-tree`/`update-ref`); só caminhos de projeto (exclui `out/`, `.env` etc.); detecta conflito (`MERGE_HEAD`/rebase), branch ocupada/lock, projeto dentro de repo maior; opt-out `[auto] checkpoint=false` ou `ENGINE_AUTO_CHECKPOINT=0`; sem Git é silencioso e não falha | `crates/app/src/gitcheckpoint.rs`, `tests/phase4_snapshot_git.rs::git_checkpoint_is_isolated_and_respects_policy` |

## Aceite da fase (ENGINE_VISION2 §9)

- **Dependência ausente/cíclica:** registry E080/E081/E082 (`crates/registry`), plugin E094/E095 no check/runtime (`phase4_plugins`).
- **Destino removido:** `GameBus` mantém `message_dropped` e `engine why no-message <alvo>` diagnostica com sugestão (`phase4_why`).
- **Snapshot reproduz a continuação:** `canonical_state_hash_changes_with_state_and_restore_continues` compara execução contínua vs restore + 10 frames (mundo/props/RNG/sessão/filas/input) e hash/estado canônico idênticos; observação on/off não muda hash.
- **Golden Linux+Windows:** mesmo arquivo `fase4_matrix.txt` é lido no job matriz Ubuntu+Windows do CI (o Windows foi verificado localmente; Linux é arbitrado pelo CI); `GEN_FIXTURE=1 cargo test -p app --test goldens` regenera e o diff é revisado.

## Golden update policy (ENG-04-12-S04)

1. Só regenere com `GEN_FIXTURE=1 cargo test -p app --test goldens`.
2. Revise o diff do arquivo `crates/app/tests/fixtures/fase4_matrix.txt`; mudança sem alteração justificada de simulação/render é regressão.
3. Commite o MESMO arquivo para Linux e Windows; nunca aceite valor diferente por SO (R7). Se um caso novo for crítico, adicione em `KEYS`/`scenario` e regenere.

## Exclusões e limites declarados

- **Schema/`.d.luau`:** o arquivo gerado usa sintaxe `declare` (consumida por luau-lsp/definitions); o `luau-analyze` 0.750 vendorizado não tem `--definitions`, então o typecheck do `check` mantém os globais em `.luaurc` e valida tipos/sintaxe de `main.luau` + `controllers/*.luau`. `engine api`/schema continuam fonte única de funções, componentes, docs e metadados de editor.
- **Snapshot/estado de script:** estado persistente é o contrato do núcleo (mundo, componentes, props `ent.get/set`, relações, sessão, filas, RNG, input, tick/cena); variáveis `local` de topo do Luau são transitórias e não entram no snapshot (use `ent.get/set`/`scene.set`). `hot_reload` preserva mundo/props/RNG/tick/filas; controladores são recriados a partir das props persistidas.
- **Sessão local:** o serviço é exposto pela API Rust do crate `app` (`Session`, `LocalServer`, `request`) e testado em loopback; `engine mcp`/wrappers de outras linguagens entram na fase 5/9.
- **Plugins MVP:** o host executa `init.luau` em sandbox com bindings da engine e `project.read` mediado; registro de tools/MCP e docs L0 incorporadas ficam para a fase 5. Falha opcional é registrada em `Project::disabled_plugins` (diagnóstico via `plugin list`/API).
- **Áudio:** `why no-sound` prepara o diagnóstico (capacidade ausente, registro de `snd.play`, volume/canal); o backend de áudio continua para a fase 6 (`AudioSink` só fake).
- **Git:** checkpoint automático só atua quando a raiz do projeto é a raiz de um repositório Git (protege monorepos como este repo ao rodar `examples/`); branch `engine/auto` nunca é tocada se estiver checked out; lock em `.git/engine-auto.lock`.
- **Linux local:** esta sessão rodou em Windows; a matriz Linux/Ubuntu+Windows do CI executa a mesma suíte e a mesma fixture.

## Roteiro reproduzível (smoke)

```bash
cargo test --workspace
cargo test -p window --features desktop
cargo check -p app --features desktop
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
```

```bash
cd examples/bomberman
../../target/debug/engine.exe check
../../target/debug/engine.exe why invisible player
../../target/debug/engine.exe why not-moving enemy1
../../target/debug/engine.exe why no-sound hit
../../target/debug/engine.exe playtest --frames 120 --seed 42
../../target/debug/engine.exe rewind 10 --frames 60 --out out/rewound.toml
../../target/debug/engine.exe api --emit d.luau --out out/engine.d.luau
../../target/debug/engine.exe eval "return ent.each('player')[1]"
../../target/debug/engine.exe dev --frames 5
```

Resultado observado localmente (2026-12-14): `check: ok`; `playtest` sem sintomas
(`frames,seed,inputs,entities,hash`); `rewind` de 60→50 com hash igual à execução
direta no frame 50 (`rewind[1]{from,to,hash,checkpoints}: 60,50,05e1133e64673530,11`);
`api --emit` determinístico; `dev: ok`; gates Rust verdes
(236 testes de workspace + 11 desktop; clippy/fmt/arch-check/token-budget ok,
arch-check: 134 arquivos Rust, 7 traits, 34 funções API, 0 gerados excluídos;
llms.txt ≈1548/3000 tokens).
