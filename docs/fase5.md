# Fase 5 — Contexto e Live View MVP

Status: concluída em 2026-12-14. Entrega verificável por testes Rust e CLI
(`cargo test --workspace`, `cargo xtask arch-check`, `cargo xtask token-budget`).

## O que entrou (ENG-05-01 … ENG-05-08)

| Task | Entrega | Evidência principal |
|---|---|---|
| ENG-05-01 docs/exemplos/busca | `engine docs [módulo\|função\|componente\|plugins]` (L1, derivado do schema Rust), `engine examples [tema]` (L2) com catálogo executável `crates/app/src/context_data.rs`, `engine search "<intenção>"` (funções/componentes/exemplos + alias screen shake→`gfx.cam`); `docs`/`examples`/`search` também na tool MCP `docs`; todo exemplo roda com `engine test --expect` | `crates/app/src/{docs_cmd,context_data,search_cmd}.rs`, `tests/phase5_context.rs::docs_examples_search_are_derived_and_examples_are_executable` |
| ENG-05-02 orçamento e delta | `BudgetFormatter` global: `--budget N` (padrão 500; `map` 300, `resume` 400), `--full` desliga, `--page N` pagina; truncamento sempre pelo `Formatter` (R12) com `truncated/remaining/cursor/hint "+N itens (--full ou --page N)"`; `state --since last` em `out/state_last.json` (new/changed/removed) e `log --since last` com cursor `out/log.cursor` | `crates/app/src/budget.rs`, `state.rs`, `state_since.rs`, `log_read.rs`, `tests/phase5_context.rs::budget_truncates_paginates_and_since_returns_only_deltas` |
| ENG-05-03 map/status/resume | `engine map` (1 linha/arquivo: path, lines, exports); diário `out/session.jsonl` sem timestamps + fingerprint de arquivos; `engine status` em 1 linha (`ciclo N \| check ok\|fail\|- \| p/t testes \| tarefa: ...`); `engine resume` com tarefa atual, últimos ciclos, falhas abertas, arquivos alterados e próximo passo; tarefa via `engine.toml task`, `TASK.md` ou `ENGINE_TASK` | `crates/app/src/{map_cmd,journal,journal_files,journal_view}.rs`, `tests/phase5_context.rs::map_status_resume_and_optional_telemetry_track_the_session` |
| ENG-05-04 token-budget completo | `cargo xtask token-budget` compila/usa o binário real e mede em projeto temporário: `llms.txt` ≤3000, `cycle` ok ≤10 / fail ≤200, erro individual ≤150, `state` ≤500, `map` ≤300, `resume` ≤400, filmstrip 4 frames em 1 PNG; falha com contagem se estourar | `xtask/src/token_budget.rs` |
| ENG-05-05 MCP MVP | crate `mcp`: JSON-RPC 2.0 sobre stdio, `initialize/ping/tools/resources/prompts`, ≤8 tools (`cycle`, `observe`, `why`, `eval`, `docs`, `snapshot`, `art_todo`) com descrição <100 chars, `readOnlyHint` e `destructiveHint`, `budget` + `truncated: true` + `cursor`, resources `llms.txt/AGENTS.md/api` e L0 de plugins ativos, prompts `new-game`/`fix-failing-test`/`add-juice`; `engine mcp install claude-code\|cursor\|codex` (config + skill/rules, merge JSON preservando outros servidores); sessão persistente via `Session`/`Project` | `crates/mcp/`, `crates/app/src/{mcp_cmd,mcp_backend,mcp_tools,mcp_tools_extra,mcp_tools_util}.rs`, `tests/phase5_runtime.rs::mcp_serves_workflows_resources_budget_and_persistent_session`, `mcp_install_configures_agents_merges_and_validates`, `crates/mcp/tests/protocol.rs` |
| ENG-05-06 plugins no MCP/L0 | manifest aceita `[[tool]]` (name/description/category/entry) validado (E091) e só expõe tools/L0 de plugins ativos; `engine docs plugins` e `engine docs plugin <nome>`; `plugin.toml` L0 vira resource `plugin://<nome>/l0` | `crates/app/src/plugins_manifest.rs`, `mcp_backend.rs`, `docs_cmd.rs`, `tests/phase5_runtime.rs` (tool `hello.ping`), `tests/phase4_plugins.rs` |
| ENG-05-07 Live View MVP | crate `live`: assina `events::EventBus`, mapeia evento→cor semântica fixa (ok=11, error=8, change=10, new=12), efeitos ≤400ms, feed limitado, `--calm` (sem shake, ≤160ms), temas `default`/`neon`/`high_contrast` ou `.toml` (E145), moldura 1px que nunca cobre o jogo; `engine live [--theme] [--calm] [--frames]` mostra feed de check/test/reload/file_changed; `Project::hot_reload` publica `reload` | `crates/live/`, `crates/app/src/live_cmd.rs`, `crates/live/tests/live_view.rs`, `tests/phase5_runtime.rs::live_view_feeds_check_test_reload_and_respects_theme_and_calm` |
| ENG-05-08 telemetria local opt-in | `engine telemetry on\|off\|export`: `[telemetry] enabled` em `engine.toml` (padrão desligado), registra códigos de erro e ciclos por tarefa em `out/telemetry.jsonl`, export TOON determinístico (`errors[N]{code,count}`, `cycles[N]{task,cycles,ok,fail}`), nada enviado; `off` para de gravar; `export --out` grava arquivo | `crates/app/src/telemetry.rs`, `dispatch.rs`, `tests/phase5_context.rs` (seção telemetria) |

## Aceite da fase (ENGINE_VISION2 §9)

**Repetir as tarefas do jogo de referência com orçamento de contexto medido:**
o fluxo do agente passa a ser `engine map/status/resume` → `engine docs/examples/search`
→ editar → `engine cycle` → em falha `engine why`/`engine test`. Todos os comandos
respeitam `--budget`/`--full`/`--page` e o delta `--since last` evita reenviar
estado/log inteiros. Medição real (`cargo xtask token-budget`, 2026-12-14):

```text
token-budget: llms.txt ≈1711/3000 tokens
token-budget: filmstrip 4 frames → mosaico PNG (1114 bytes)
token-budget: cycle ok 3/10 tokens
token-budget: cycle fail 30/200 tokens
token-budget: state 413/500 tokens
token-budget: map 39/300 tokens
token-budget: resume 82/400 tokens
token-budget: error 42/150 tokens
token-budget: ok
```

- **Documentação sob demanda:** `engine docs`/`examples` saem do schema Rust e do
  catálogo versionado; os 4 exemplos (`movement`, `entities`, `message`,
  `collision`) rodam com `engine test --expect` no CI.
- **MCP = wrapper fino:** as tools chamam o mesmo core do `app` (check/test,
  `state::value`, `why::collect_value`, `docs_cmd`, `Project::eval/snapshot`,
  `filmstrip`), sem subprocesso e sem poluir stdout do JSON-RPC.
- **Live View não altera simulação (R9):** o crate só lê eventos e pinta a
  moldura; teste de contrato garante interior do framebuffer intacto e efeitos
  curtos; `engine live` observa projeto quebrado sem crashar (`check_fail`).
- **Observação on/off:** os testes existentes de determinismo/hash continuam
  verdes; o diário/telemetria só escrevem em `out/` e não entram no estado do jogo.

## Limites declarados (MVP)

- **Live View visual completo (fase 8):** o MVP entrega modelo de feed/efeitos,
  temas, `--calm`, moldura em framebuffer e `engine live` headless; painel
  lateral/timeline clicável/som/time-lapse completos ficam para a fase 8.
- **MCP:** transporte stdio JSON-RPC por linha; `eval`/`cycle` rodam no servidor
  e devolvem só o resumo; screenshots/filmstrip devolvem caminho do artefato
  (`out/mcp-shot.png`/`out/mcp-filmstrip.png`), não imagem inline no MVP.
  `engine mcp install` suporta `claude-code`, `cursor` e `codex`.
- **Plugins:** `[[tool]]` executa o entry Luau em sandbox via `eval` do projeto
  (mesmos bindings de jogo); `project.read` em tool de plugin fica para o
  contrato completo de tools da fase 9. L0 de plugins ativos já entra em
  resources/docs.
- **Delta:** `--since last` cobre `state` e `log` (outros comandos respondem
  E142 com correção). Baselines/cursor ficam em `out/` (descartáveis).
- **Telemetria:** arquivo local JSONL + export TOON; sem envio/rede por desenho.
- **Orçamento:** estimativa determinística bytes/4 (mesma do xtask, sem
  tokenizer) e o alvo de 300 tokens do filmstrip é aproximação de imagem (o
  teste verifica um único mosaico PNG).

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
../../target/debug/engine.exe map
../../target/debug/engine.exe status
../../target/debug/engine.exe resume
../../target/debug/engine.exe docs gfx.spr
../../target/debug/engine.exe examples collision
../../target/debug/engine.exe search "screen shake"
../../target/debug/engine.exe state --since last --budget 200
../../target/debug/engine.exe telemetry on
../../target/debug/engine.exe telemetry export
../../target/debug/engine.exe live --frames 2 --calm --theme neon
../../target/debug/engine.exe mcp install claude-code
```

Resultado observado localmente (2026-12-14): gates Rust verdes (fmt/clippy/
arch-check/token-budget; workspace + 11 desktop), `examples` com `--expect`
passando, MCP stdio testado com `initialize`, `tools/list`, `tools/call`,
`resources/read` e prompts, `engine live --frames 1 --calm --theme neon` com
`check_ok`/`test_pass` no feed e cor ok=11, e `xtask token-budget` com todos os
orçamentos dentro do alvo (valores acima).

## Complemento 2026-12-19 (ENG-05-03/08/11/12)

- **ENG-05-03 luau-lsp/tipos:** `engine new` gera `.luaurc` (strict + globals
  derivados do schema), `luau-lsp.json`, `.vscode/settings.json` e
  `types/engine.d.luau`; `engine api --emit luaurc|lsp` regenera os arquivos;
  plugins com `types.d.luau`/`engine.d.luau` são projetados para
  `types/plugins/<nome>.d.luau` no `engine plugin add`/`rm` e as definições
  entram no LSP. `engine check` detecta divergência de contrato (E053) e
  confere os bindings Luau instalados contra o `SchemaRegistry` (sem segundo
  cadastro manual).
- **ENG-05-08-S04 desinstalação MCP:** `engine mcp uninstall <agente>` remove
  somente o servidor `genflust` de `.mcp.json`/`.cursor/mcp.json` e a seção
  `[mcp_servers.genflust]` de `.codex/config.toml`, preservando outros
  servidores; remove skill/rules geradas apenas quando não modificadas e
  preserva `AGENTS.md` editado. `install` agora também mescla TOML do Codex e
  informa `created/updated/unchanged/preserved`.
- **ENG-05-11 benchmark de agente:** `cargo xtask agent-bench [--out doc]`
  executa três tarefas reais de CLI em projetos scratch
  (`diagnose-missing-art`, `fix-failing-test` com dois attempts,
  `inspect-state`), medindo chamadas e tokens (bytes/4) em TOON e JSON e
  publicando `docs/agent-bench.md` (TOON/JSON = 0,64 nos números atuais).
- **ENG-05-12 tarefas locais/kanban:** `engine board` lê Backlog.md
  (`backlog/tasks/*.md`) ou Markdown `BACKLOG.md`/`TASKS.md`, anexa o último
  resultado da sessão e exporta `--out out/kanban.md`; decisão de escopo e
  fluxo comunitário em `docs/fluxo-comunidade.md`.
- Evidências: `crates/app/tests/phase5_extra.rs`, `docs/agent-bench.md`,
  `docs/fase5.md` (este complemento), `crates/app/src/{lsp.rs,board.rs}`,
  `crates/mcp/src/install.rs`.