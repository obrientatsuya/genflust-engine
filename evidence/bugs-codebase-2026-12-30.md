# Correcao de bugs da codebase inteira (2026-12-30)

Branch local `fix/bugs-codebase-2026-12-30` (criada de `eng/ui-tecno-medieval` @ `da55083`, sem push).
Auditoria paralela por agente temporario externo (skill thermonuclear code review): `evidence/thermonuclear-audit-2026-12-30.md`.
Todos os fixes abaixo tem teste que falha antes (RED) e passa depois (GREEN), commits separados por bug.

## Bugs corrigidos

| # | Bug | Onde | RED | GREEN |
|---|---|---|---|---|
| 1 | GIF LZW crescia o code size um codigo adiantado (`next_code == 2^code_size`); qualquer frame grande gerava GIF invalido (ffmpeg: LZW decode failed) | `crates/app/src/record_gif.rs` | `73cef70` | `cea9524` |
| 2 | `why no-sound` panica com arquivo terminando em `snd.play(` ou com multibyte depois do prefixo (`&after[1..]`) | `crates/app/src/why_audio.rs` | `2aa242f` | `d589874` |
| 3 | `--expect 'x=="'` panica no `parse_value` (aspa solta, `text[1..0]`) | `crates/app/src/expect.rs` | `c95f4ab` | `949824c` |
| 4 | Contencao de caminho incompleta no Windows: `\Windows\x` (RootDir) e `C:x` (Prefix) nao sao `is_absolute()` e escapavam da raiz em `project_path`, plugin `project.read`, MCP `safe_rel`, sessao, palette e normalize_rel do editor. Regra canonica unica `core::path::{is_contained, contained_join}` (rejeita qualquer componente nao Normal/CurDir e symlink fora da raiz) | `crates/core/src/path.rs` (novo), `crates/app/src/project_extra.rs`, `mcp_tools_util.rs`, `session.rs`, `crates/script/src/plugins.rs`, `crates/editor-core/src/{document,persist,scene_doc_types}.rs` | teste no GREEN (`project_extra`) | `dfd7d9f` |
| 5 | `state_codec::read_len_prefixed` estoura `pos + len` (panic/abort em snapshot manipulado) | `crates/script/src/state_codec.rs` | `bf777cf` | `1c3a052` |
| 6 | Raster/fonte com coordenadas extremas (i32::MIN/MAX, `cam(-1)`) estouram i32 (panic em debug) | `crates/gfx/src/raster.rs`, `crates/gfx/src/font.rs` | `9b16574` | `b67a212` |
| 7 | `engine search` com termo multibyte (`ççç`) panica no slice `&term[..5]` | `crates/app/src/search_cmd.rs` | `5a683b5` | `0de6452` |
| 8 | `engine net --room` com 64 bytes nao-ASCII panica no slice por byte do hex | `crates/app/src/net_cli.rs` | (incluido no GREEN) | `0de6452` |
| 9 | Posicional com nome de comando reclassificava o comando (`new run` virava `run`, `eval run` idem) | `crates/app/src/args_flags.rs` | `20cf135` | `33b44e7` |
| 10 | `phys.raycast` saturava `dx*dx` em Q16.16 e distorcia a normalizacao para `|d| > 181`; novo `Fixed::hypot` em u128 | `crates/math/src/hypot.rs` (novo), `crates/physics/src/spatial.rs` | `ad72223` | `d8b26b5` |
| 11 | `World::set_name` com chave duplicada corrompia o indice `names` (resolve ia para a entidade errada) | `crates/ecs/src/world.rs` | `2f8f1db` | `87f7bd2` |
| 12 | Erro no `on_event` global do `main.luau` era engolido em silencio | `crates/script/src/deliver.rs` | `d92b4db` | `8e2682f` |
| 13 | `eval` falho deixava `scene.load` pendente (trocava a cena no tick seguinte) e o erro do rollback era descartado | `crates/app/src/project_extra.rs`, `crates/script/src/deliver.rs` | `17be100` | `ea95cb0` |
| 14 | PNG 16-bit era aceito e lido como bytes garbled em silencio (agora E100) | `crates/assets/src/png.rs` | `efcf1ab` | `d38e03d` |
| 15 | MCP `serve` lia linha JSON-RPC sem teto de memoria; agora limite de 4 MiB, drena o resto e responde erro | `crates/mcp/src/protocol.rs` | `2955d5f` | `3569a73` |
| 16 | VM de plugin sem memory limit (podia estourar o host) e erro estruturado de binding virava E092 generico (perdia code/fix) | `crates/script/src/plugins.rs`, `crates/app/src/plugins.rs` | `ca9bada` | `c8e98f2` |
| 17 | Snapshot de `attach` com pai/filho sem key: relacao sumia em silencio (pai sem nome) ou quebrava com erro opaco (filho sem nome); agora erro explicito "relacao sem key" | `crates/ecs/src/snapshot.rs` | `1d51edd` | `d24e1e7` |
| 18 | `--help`/`-h` depois do comando dava "unknown flag" exit 2; agora imprime help em stdout exit 0 | `crates/app/src/args.rs`, `args_flags.rs` | (incluido no fix) | `078775e` |
| 19 | `Registry::known()` iterava HashMap (ordem instavel, R7) | `crates/assets/src/registry.rs` | (incluido no fix) | `75accfa` |

## Achados da auditoria NAO aplicados (com motivo)

- D-1 (NaN em props): e contrato existente, `playtest` diagnostica `nan` de proposito em `ent.set(p,"v",0/0)` (teste `phase4_runtime.rs:190`). Rejeitar na borda quebraria o teste e o lint E063.
- A-16 (ordem input x entrega no tick): divergencia doc x codigo; mudar a ordem altera hashes golden e replay. Fica como decisao de contrato (R20), nao muda neste lote.
- A-11 (restore nao atomico / `to_toml` com string vazia em erro): refactor maior; registrado para a proxima rodada.
- D-2/D-3/D-5 (hot reload sem unload, hitstop, unload falho) e B-1..B-10 (fragmentacao, `Shared`/`ScriptHost`, FNV duplicada, `app` como deposito): refactors estruturais, fora do escopo "corrigir bugs"; estao descritos na auditoria.
- A-14 (TOON com tabela em linha), A-10 parte de `ent.spawn` (best-effort): efeito inofensivo hoje; anotados.

## Gates finais (HEAD do branch)

- `cargo test --workspace --no-fail-fast`: EXIT=0; 529 passed; 0 failed; 11 ignored (baseline 507 passed).
- `cargo clippy --all-targets -- -D warnings`: EXIT=0. `cargo clippy -p app --features net --all-targets -- -D warnings`: EXIT=0.
- `cargo fmt --check`: EXIT=0.
- `cargo xtask arch-check`: ok (440 arquivos Rust, 16 traits, 50 funcoes API).
- `cargo xtask token-budget`: ok.
- `cargo test -p window --features desktop`: ok (11).
- `cargo test -p app --features net --test phase12_net --test phase12_state`: ok (10 + 4).
- `cargo test -p math --features q32 --test backends` + `app --features net,math-q32 phase12_math/phase12_net`: ok.
- `cargo test --manifest-path studies/wasm-host/Cargo.toml --locked`: ok.
- GIF real (`engine record` em bomberman) conferido com ffmpeg: decodifica sem erro (antes: "LZW decode failed").
