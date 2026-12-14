# Estado atual (handoff)

Atualizado: 2026-12-14. Leia antes de começar e atualize no fim da sessão.

## Onde estamos

- Fase 1 (núcleo executável) mergeada em `main` (`70f50c2`, 91/91 testes; CI Ubuntu + Windows + Fedora verde).
- Sessão 2026-12-12/13 (pós-#95): #21 coberto por suíte compartilhada (`crates/contract-suite`) rodando contra fakes e `SoftwareRenderer`/`Registry`; #50 com `core::Fixed` Q16.16 implementado/medido; #86 medido em `docs/medicoes.md`; erros de script com `file`/`line` reais; composition root em `app`; #83 com `luau-analyze` 0.750 vendorizado. 91/91 testes; PR #96 mergeada em `main` (`70f50c2`) com CI verde (Ubuntu/Windows/Fedora).
- Fase 2 iniciada em `eng/fase-2-input`: crate `input` com `InputState` (down/pressed/released/axis por tick), ações `[input]` no `engine.toml`, bindings Luau `input.*`, fase `input` no tick e no trace; `crates/window` com viewport escala inteira/letterbox, mouse lógico, foco, backend `winit`+`softbuffer` (`desktop`, `run --window`) e pacer 60 Hz com catch-up limitado/stats (amostra release: tick 0,10 ms, present 0,89 ms, 60,1 fps); `crates/events` com envelopes/assinantes e instrumentação de spawn/remoção/state/check/run/erro/asset; ciclo `ecs components ↔ world` removido com `component_access`; formats (`toon/json/text`, tabelas, JSONL) e `engine state` com filtros/`--full`; log JSONL opt-in (`run --log`, `engine log` com filtros); replay deterministico (`run --record` -> `inputs.toon`, `engine replay` com seed/hash); filmstrip em um PNG, ascii 64x18 e overlay de debug; profile/bench headless com hash estavel; diff de PNGs com bbox/percentual. 171/171 testes; PRs #126/#132/#138/#154/#155/#156/#157/#158/#164/#227/#661 mergeadas.
- Docs reconciliados no PR #93. `ENGINE_BACKLOG.toon` é o snapshot de planejamento de 2026-10-16, **não** o board.
- Board real: GitHub issues/Projects. Fase 1 fechada: #7/#11/#47/#50/#92 resolvidas. Fase 2 concluida: #97/#103 (epic/aceite), #98 (input), #127/#131 (log; causal adiada para msg/evt), #133/#139/#144/#149 (tasks), #159 (overlay). Fechadas nesta sessão: #8, #17, #21, #82, #83, #86, #99, #100, #101, #102, #105, #106, #107, #108, #109, #110, #111, #112, #113, #114, #116, #117, #118, #119, #120, #121, #122, #123, #124, #125, #7, #11, #47, #50, #92, #128, #129, #130, #133, #134, #135, #136, #137, #139, #140, #141, #142, #143, #144, #145, #146, #147, #148, #149, #150, #151, #152, #153, #159, #160, #161, #162, #163.
- Fase 1 fechada: #7/#11/#47/#50/#92 com evidencia; #47/#92 eram roll-ups e agora estao resolvidos. Migracao de componentes/`atan2` (fase 3) e buffers (fase 6) seguem documentadas nos ADRs 0005/0006.
- Fase 3 concluida (2026-12-14): Bomberman jogavel com cena TOML, presets, controladores, mensagens/eventos de proximo tick, attach/detach, troca de cena, `physics` (AABB/sweep/contatos), `engine test`/`cycle`/`new`/`snapshot`, Q16.16 em componentes/cena/snapshot/fisica e rollback completo. Issues #165-#226 fechadas; evidencias em `docs/fase3.md`. Arte final dispensada pelo dono; placeholders aceitos.
- Fase 1 fechada: #7/#11/#47/#50/#92 com evidencia; #47/#92 eram roll-ups e agora estao resolvidos. Migracao de componentes/`atan2` segue documentada no ADR 0005; ponte por buffers (fase 6) no ADR 0006.
- Fase 4 concluida (2026-12-14): schema Rust unico (`crates/schema`: `.d.luau`, docs, editor, `engine api`), check completo + lints E060-E066 + sugestoes/data graph, sessao local (`Session`/`LocalServer` JSONL loopback), hot reload/eval/`engine dev`, snapshot atomico com checksum/identidade/input/retencao, `engine rewind`, invariantes `invariants.toml`, `engine playtest`, crate `registry` (deps/versoes/features), plugins Luau (`plugin.toml`, add/rm/list/info, fs none|project, opcional/obrigatorio), `engine why`, golden matrix Linux+Windows, arch-check com R2/ciclos/API budget/CI e checkpoint Git isolado em `engine/auto`. Evidencias em `docs/fase4.md`; issues #228-#300 fechadas.
- Auditoria 2026-12-14 (fase 4): fase 4 fechada; fases 5-11 seguem abertas; `ENGINE_BACKLOG.toon` continua snapshot historico de planejamento.
- #19 implementado: traits de fronteira + fakes + `SoftwareRenderer`/`Registry` reais; #21 fechou o S04 com a mesma suíte nos dois lados.
- #17 fechado: `Project`/execução saíram de `cli` para `app` (composition root); `cli` só tem modelo de comando, config e formatação. `cargo xtask arch-check` agora falha se a direção de dependência (R4) for violada.
- #83 fechado: `engine check` roda o `luau-analyze` 0.750 vendorizado; `TypeError`/`SyntaxError` viram E052 com arquivo/linha; ausência = E026/E027. API `gfx`/`ent`/`rnd` entra como `any` até o `.d.luau` gerado pelo schema (R14).

## Decisões vigentes

- **TDD:** 1 issue = 1 teste que falha primeiro; implementação mínima; refactor; gates; PR com CI verde.
- **Matemática:** ponto fixo **Q16.16** (i32) (ADR 0005). `math::Fixed` é reexportado como `core::Fixed`; `Transform`, `Velocity`, `Collider`, sockets/hierarquia, cena, snapshot e física já usam `Fixed`. Conversão para Luau/render fica nas bordas; `atan2` segue fora do MVP.
- **Arquitetura:** `api` só contratos; `app` é a composition root; núcleo não importa backend/ferramenta (R3/R4).
- **Board:** GitHub é a fonte; `ENGINE_BACKLOG.toon` é histórico de planejamento.
- **Ferramentas:** `luau-analyze` 0.750 é vendorizado em `tools/luau-analyze/` (sidecar; VERSION + SHA256 + LICENSE). `LUAU_ANALYZE` sobrescreve; plataforma sem binário = E026 com correção.
- **Input:** ações em `engine.toml [input]` (nome `lower_snake_case` → teclas); `input.down/pressed/released/axis` resolve ação primeiro e cai na tecla crua; ação tem precedência. Eixos opostos = 0.
- **Janela:** `winit` + `softbuffer` atrás da feature Cargo `desktop` (X11 dlopen); `engine run --window` apresenta o framebuffer com escala inteira/letterbox. Build headless não compila a janela e `--window` responde E105 com a correção.
- **Pacing:** tick 60 Hz com acumulador, catch-up máximo 4 e gap >250 ms descartado (suspensão); `--vsync on|off` controla o limite de frame (softbuffer não tem vsync de hardware) e `--stats` imprime frames/ticks/dropped/tick_avg/present_avg/fps ao fechar.
- **Eventos:** barramento de observação com envelope (`kind/tick/origin/sequence/payload`), assinantes com fila limitada (descarta o mais antigo e conta) e publicação de `entity_spawned`/`entity_removed`/`state_changed`/`run_started`/`run_finished`/`check_ok`/`check_fail`/`error`/`missing_asset`; sem assinantes o custo é zero.
- **Controladores (fase 3):** `controllers/<module>.luau` retorna tabela com `load/update/on_message/on_event/unload` opcionais; um por entidade, ordem estável por ID; estado persistente via `ent.get/set` (escalar, serializável) e snapshot inclui props/collider/controlador/relação/sessão.
- **Gameplay:** `msg.send`/`evt.emit` enfileiram e entregam no início do próximo tick (nunca callback recursivo); payload escalar ≤16 campos e fila 4096 (E019). `ent.attach/detach` preserva o mundo por padrão, socket nomeado e ciclo = E017; `scene.load` valida em mundo separado, troca na barreira e invalida handles antigos (E030–E037).
- **Física:** crate `physics` integra `Velocity` em lote só para entidades com `Collider`, resolve AABB contra sólidos por eixo e publica `contact`; `phys.overlap/sweep` são consultas puras. `engine test` usa linguagem declarativa (`nome.campo op valor @frame N`, E120) e cenários `tests/*.luau` em projeto isolado.
- **Saída:** `--format toon|json|text` usa o mesmo `Value`/`Formatter`; `toon` é o padrão, `text` é humano. Tabelas de domínio ficam em `cli::tables`; `fmt-json::line` prepara JSONL append-only. `engine state` projeta entidades com filtros `tag:`/`name:`/`id:` e `--full`.
- **Schema (R14):** `SchemaRegistry::builtin()` é a fonte única de funções/componentes/payload; `engine api --emit` gera `d.luau`/docs/editor deterministicamente; `new` escreve `types/engine.d.luau`; `check` valida componentes de cena contra o schema e sugere correções.
- **Lints/check:** E060 alocação em update, E061 tabela/closure em draw, E062 update sem dt, E063 NaN literal, E064 global acidental, E066 função fora do schema (sugestão); typecheck E052 cobre `main.luau` + `controllers/`; runtime (NaN/leak/softlock/timeout) fica em `playtest`/invariantes.
- **Sessão/hot reload/eval:** protocolo JSONL v1 em loopback (`Session`/`LocalServer`/`request`), operações na fronteira do tick, pausa E138 e recuperação por reload/snapshot (`out/session.toml`); `Project::hot_reload` troca VM preservando mundo/props/RNG/filas e mantém VM antiga em falha; `engine eval`/`engine dev` em sandbox com orçamento, eval falho faz rollback por snapshot (E054).
- **Snapshot/rewind:** snapshot schema 1 inclui input down/frame + `code_hash`/`assets_hash`, envelope com checksum (E045) e escrita atômica; diretório aplica `[snapshot] keep`; `rewind` mantém checkpoints/inputs por tick (`[rewind] every/max_checkpoints`), restaura e replica inputs até o alvo (E131 fora da retenção), ramificação descarta futuro.
- **Invariantes/playtest:** `invariants.toml` com parser seguro próprio (`ent.count('tag')`, caminhos, from/to/every; máx 64; E124/E125) rodando em run/test/cycle/playtest; `engine playtest` gera inputs determinísticos, detecta crash/invariant/nan/entity_leak/softlock/timeout e grava repro `out/playtest.toon` reproduzível por `engine replay`.
- **Módulos/plugins/why:** `crates/registry` resolve capacidades/versões/features (E024/E025/E080/E081/E082); plugins em `plugins/<nome>/plugin.toml` (schema/version/api/requires/entry/fs/optional/l0), topologia E094/E095, permissão `fs none|project` via `project.read`, falha obrigatória E092/opcional desativada; CLI `engine plugin add|rm|list|info`; `engine why` cobre invisível/sem movimento/mensagem/evento/relação/áudio (causas ranqueadas + fix).
- **Determinismo/arquitetura/Git:** `Project::state_hash` canônico; fixture única `tests/fixtures/fase4_matrix.txt` (Linux+Windows, regen `GEN_FIXTURE=1`); `arch-check` valida R1/R2/R4/ciclos/membros/API≤60 e exclui `// @generated`; `cycle` cria checkpoint em `engine/auto` via index temporário (opt-out `[auto] checkpoint=false` ou `ENGINE_AUTO_CHECKPOINT=0`, só quando raiz do projeto é raiz Git, lock `.git/engine-auto.lock`, diagnóstico de conflito/branch ocupada).

## Próxima task

**Fase 3:** concluida; aceite em `docs/fase3.md` e `docs/evidencias.md`. Bomberman usa cena, presets, controladores, msg/evt, attach/detach, `physics`, `test`/`cycle`/`new`.
**Fase 4:** concluida; aceite em `docs/fase4.md` e `docs/evidencias.md` (schema/check+lints, why, sessão/hot reload/eval/dev, snapshots/rewind/invariantes/playtest, registry/plugins, goldens Linux+Windows, arch-check/checkpoint Git).
**Próxima:** fase 5 (contexto e Live View MVP: docs/exemplos gerados, `--budget`/delta, `map`/`status`/`resume`, `xtask token-budget` completo, MCP MVP, feed visual de reload/check/test, telemetria local opt-in).

## Gaps conhecidos

- `Project` agora vive em `app` e é o único lugar que instancia `SoftwareRenderer`/`Registry`/`ScriptHost`; `cli` não importa backends.
- `InputSource` tem implementação real (`crates/input`); `AudioSink` ainda só tem fake; replay implementado (captura por frame + `inputs.toon`).
- Snapshot completo (schema 1): entidades, props, collider, controlador, relações, sessão, filas em voo (por key), tick, frame_hash, cena e RNG. `engine snapshot save|restore` e `Project::snapshot/restore`; estado persistente de controlador vai em `ent.get/set`.
- Janela OS existe atrás da feature `desktop` (`run --window`); build padrão segue headless. Pacing/catch-up/suspensão implementados e medidos no Windows (`--stats`); falta amostra Linux. Replay usa a mesma captura de input.
- Barramento de eventos cobre spawn/remocao/state/run/check/erro/asset; `msg`/`evt` publicam `message`/`event` com origem causal no log (fase 3).
- Log JSONL: opt-in `run --log` grava `out/log.jsonl` (fila de 100k eventos); `engine log` filtra `kind:`/`tick:`; rotação em 1 MiB (`*.1`).
- Replay: `run --record` grava `out/inputs.jsonl` e converte para `out/inputs.toon`; `engine replay` reaplica por frame e falha com E108/E109.
- Visual: `filmstrip` captura frames selecionados em um mosaico PNG; `ascii` imprime 64x18 por luminancia (E110 para lista invalida).
- Overlay: `--overlay [--select N]` desenha grade/IDs/caixas/tick em run/screenshot/filmstrip/ascii; `--select` sozinho e E110.
- Medicao: `profile` mostra barrier/tick/raster/hash em ms; `bench` mostra fps/frame_ms. Timestamps so sao coletados quando o comando pede.
- Diff: `engine diff a.png b.png [--out]` compara RGB8, reporta percentual/bbox e destaca a regiao alterada; E111 para dimensoes diferentes.
- `engine state` cobre id/nome/tags/pos/vel/asset (e gen/lifecycle/controlador/props em `--full`); relações ainda não aparecem na projeção.
- `--format text` é humano; TOON continua a saída padrão para agente. JSONL de log ainda não grava em arquivo (helper `fmt-json::line` pronto).
- Script: `check` roda typecheck strict via `luau-analyze` 0.750 vendorizado (E052 com `file`/`line`) em `main.luau` + `controllers/` e lints estáticos E060-E066 com `fix`; `LocalUnused` do analisador não falha o check (E065 removido; lints de agente são E060-E066). Runtime/binding também apontam linha (`crates/script/tests/errors.rs`). `.d.luau` gerado usa sintaxe `declare` para luau-lsp (analyzer 0.750 não tem `--definitions`; `.luaurc` mantém globais).
- Fase 4 declarada: áudio só preparado em `why no-sound` (fase 6); sessão local exposta por API Rust (`Session`/`LocalServer`) sem wrapper MCP ainda (fase 5); plugins executam `init.luau` em sandbox com bindings e `project.read` (registro de tools L0/MCP na fase 5); snapshot cobre estado persistente do núcleo (`ent.get/set`/`scene.set`), não locais de topo do Luau; checkpoint Git só quando raiz do projeto = raiz Git.
- Medição do `check` com typecheck registrada (#86/#83, `docs/medicoes.md`: mediana 24,47 ms); ponte por buffers medida (#11/ADR 0006; implementacao na fase 6).
- `core::Fixed` Q16.16 tem golden hash cross-OS e agora cobre `Transform`/`Velocity`/cena/snapshot/fisica; restam apenas APIs de borda em f32 f64 (Luau/render).

## Verificar

```bash
cargo test --workspace
cargo test -p window --features desktop
cargo check -p app --features desktop
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
```

Smoke:

```bash
cd examples/bomberman
../../target/debug/engine.exe check
../../target/debug/engine.exe run --frames 200
../../target/debug/engine.exe test
../../target/debug/engine.exe cycle
../../target/debug/engine.exe screenshot --frames 30 --out out/smoke.png
../../target/debug/engine.exe replay out/plain20.toon
../../target/debug/engine.exe why invisible player
../../target/debug/engine.exe playtest --frames 120 --seed 42
../../target/debug/engine.exe rewind 10 --frames 60 --out out/rewound.toml
../../target/debug/engine.exe api --emit d.luau --out out/engine.d.luau
../../target/debug/engine.exe eval "return 1+1"
../../target/debug/engine.exe dev --frames 5
```

Janela (manual, requer a feature):

```bash
cargo run -p app --features desktop -- run --window
```

## Como continuar

1. Ler `AGENTS.md`, este doc e `docs/agentes.md`.
2. Rodar os gates acima.
3. Escolher uma issue; escrever o teste que falha; implementar; refactor; rodar gates.
4. Atualizar este doc (data, decisões, próxima task) e a issue.
5. PR com CI verde; não fechar pai com filho aberto (roll-up).
