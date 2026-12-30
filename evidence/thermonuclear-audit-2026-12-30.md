# Auditoria thermonuclear, genflust-engine (2026-12-30)

Veredito: a base e deterministicamente sadia no essencial (ponto fixo Q16.16, RNG semeado, BTreeMap nas saidas, sem relogio na simulacao, unsafe pequeno e isolado) e o R1 e cumprido no `src/` (435 arquivos, nenhum passa de 300 linhas). O problema esta nas fronteiras: validacao de caminho incompleta no Windows (sandbox de plugin e `project_path`), panics por slicing/overflow em entrada de CLI/arquivo/script (state_codec, raster/fonte, unicode), e rollback/restore nao atomicos (`scene.load` pendente sobrevive a `eval` falho, `restore` ignora erro, `on_event` engole excecao). Estruturalmente o R1 foi comprado por fragmentacao mecanica (46 `#[path = ...]`, 90 arquivos entre 250 e 300 linhas, 398 `pub(crate)`, ScriptHost com 3 construtores de 10 a 12 parametros). Nao encontrei corrupcao de memoria remota: pak, STUN/TURN, RTP/RTCP e wire decoders validam limites. Ordem de ataque: fechar caminhos de arquivo/CLI/rollback, depois desfragmentar `script` e `app`.

## Metodo e escopo

- Li os 3 rubrics obrigatorios (`dev-team/skills/thermonuclear-code-review/SKILL.md`, `thermo-nuclear-review.md`, `thermos-orchestrator.md`) e apliquei as duas passes sobre a codebase inteira, sintetizando na ordem do thermos (achados primeiro, deduplicados).
- Li tambem `Cargo.toml` (28 membros), `AGENTS.md` (R1..R21, arquitetura, tick), `DESIGN.md`, `contracts/ui-contracts.md`, `docs/estado.md` e `QA_REPORT.md`.
- HEAD auditado: `cea9524`, branch `fix/bugs-codebase-2026-12-30` (que e `da55083` + 2 commits do agente principal em `crates/app/src/record_gif.rs`: correcao do code size do LZW do GIF; `git diff --stat da55083..HEAD` toca so esse arquivo). A task dizia `eng/ui-tecno-medieval` (HEAD ~ `da55083`), mas a arvore de trabalho ja estava na branch de correcao; os numeros de linha valem para `cea9524`.
- Tamanho: 538 arquivos `.rs` (~92.845 linhas); 435 fontes em `crates/*/src` + `xtask/src` (72.334 linhas) e 102 arquivos de teste. Tambem olhei `xtask/`, `examples/`, `tools/` (lista) e os docs que o codigo afirma.
- Comandos (somente leitura): `git log/show/diff --stat`, `find`+`wc -l`, `grep -rn` de `unwrap/expect/panic!/unreachable!/todo!`, `unsafe`, `HashMap/HashSet`, casts `as u16/u32/u8`, indexacao e slicing `[..]`, `let _ =`, `.ok()`, `unwrap_or_default()`, `expect("poisoned")`, `#[path = ...]`, `allow(clippy::too_many_arguments)`, `pub(crate)`, e leitura direta com `sed -n`/`read` dos modulos criticos.
- Leitura profunda (linha a linha): `script` (todas as `bind_*`, `deliver`, `controllers`, `eval`, `plugins`, `source`, `state`, `state_codec`, `errors`, `controller_state`), `ecs` (`world`, `relations`, `reset`, `soa`, `snapshot`, `command_buffer`), `gfx` (`raster`, `framebuffer`, `font`, `palette`), `assets` (`registry`, `registry_maps`, `atlas`, `pak_assets_read`, `png`, `animation`), `pak` (`index`, `reader`, `format`), `physics` (`lib`, `spatial`), `math` (`lib`, `ops`), `core` (`game_bus`, `rng`, `tick`, `clock`), `mcp` (`protocol`, `lib`, `tools`, `install`), `app` (`args`, `args_flags`, `args_net`, `snapshot`, `snapshot_validate`, `project`, `project_extra`, `project_run`, `project_mount`, `replay_format`, `expect`, `invariants_expr`, `lints`, `lints_api`, `lints_tokens`, `live_feed`, `record_gif`, `net_cli`, `why_audio`, `mcp_clients`, `mcp_backend`, `state_since`, `check`, `fingerprint`), `cli` (`config`, `config_misc`), `fmt-toon`, `editor-core` (`import_psd`, `import`, `document`, `scene_doc_values`), `juice` (`vfx_io`, `lib`), `net` (`stun`, `turn_wire`, `rtp`, `rtcp_codec`, `stun_ice`, `ice_mesh`, `player_frame`, `wire_codec`), `input`, `xtask/src/arch_deps.rs`.
- Fora do escopo/ignorados: `target/`, `.git/`, `.gitnexus/`, `.claude/`, `.github/`, `node_modules/`, `out/`, `studies/`, `evidence/logs/`, binarios e fontes vendorizadas (`.ttf`, `.ico`, `luau-analyze`). Renderizacao GPUI em si (o rubric manda so logica pura).
- Somente leitura: nenhum `cargo build/test/clippy/fmt`, nenhuma escrita no repo; a unica escrita foi este arquivo.

## Pass A: bugs de corretude e seguranca

Ordem: Critico, Alto, Medio, Baixo. Confianca: alta = derivavel por leitura direta; media = depende de semantica de lib/SO; hipotese = marcada como tal.

### A-1 (Alto, confianca alta): validacao de caminho aceita root-relative/prefix-relative no Windows e escapa da raiz

- Evidencia: `crates/script/src/plugins.rs:117-127`

```rust
let rel_path = Path::new(&rel);
if rel_path.is_absolute()
    || rel_path.components().any(|c| matches!(c, std::path::Component::ParentDir))
{ return Err(...); }
let path = root.join(rel_path);
```

  Mesmo padrao em `crates/app/src/project_extra.rs:14-19` (`project_path`) e `crates/app/src/plugins_manifest.rs:190` / `crates/app/src/plugins_pak.rs:147` (`manifest.entry.contains("..") || manifest.entry.starts_with('/')`).
- Por que e bug: no Windows `Path::is_absolute()` exige prefixo + raiz. `\Windows\win.ini` (componente `RootDir`) nao e absoluto; `C:foo` (componente `Prefix`) tambem nao. Nenhum dos dois e `ParentDir`. `root.join("\\Windows\\win.ini")` substitui tudo menos o prefixo (vira `C:\Windows\win.ini`) e `root.join("C:foo")` substitui o caminho inteiro. Resultado: um plugin com `fs = "project"` (ou qualquer Luau via `scene.load("/x.toml")`, `engine.toml` com `palette = "\\..."`) le arquivo fora da raiz do projeto; `project.read` foi feito exatamente para ser a barreira de sandbox do plugin. No Unix a checagem funciona. No Windows o projeto e desenvolvido, entao o furo e o do ambiente real.
- Correcao: uma unica funcao canonica `contained_join(root, rel) -> Result<PathBuf, EngineError>` que rejeita qualquer componente diferente de `Normal | CurDir` (inclui `RootDir`, `Prefix`, `ParentDir`) e, como defesa extra, canonicaliza o resultado e exige `starts_with(root_canonical)` (symlink). Usar em `plugins.rs::install_project`, `project_path`, `plugins_manifest`/`plugins_pak` (entry da tool e entry do plugin).
- Teste TDD que deveria existir primeiro: em `crates/script` (ou `app`), projeto temporario e plugin `fs = project`: `project.read("\\Windows\\win.ini")`, `project.read("C:foo")`, `project.read("/etc/passwd")` devem devolver E023; e `project_path(root, "\\x")` deve ser Err.

### A-2 (Alto, confianca alta): VM de plugin sem limite de memoria, com bindings completos do mundo e `pending_scene` compartilhado

- Evidencia: `crates/script/src/plugins.rs:46-63`

```rust
let lua = Lua::new();
lua.sandbox(true)...
crate::bindings::install(&lua, Shared { ... pending_scene: host.pending_scene.clone(), ... })
```

  Nao ha `lua.set_memory_limit(...)` no caminho do plugin; `main.luau` chama em `crates/script/src/source.rs:149` e `eval` em `crates/script/src/eval.rs:51`. O erro do binding do plugin cai em `plugin_err(plugin_name, "E092", format!("falha ao carregar plugin ...: {first}"))` (linhas 88-100) porque o `last_error` do plugin e um `Arc` novo, descartado com a VM.
- Por que e bug: (1) plugin pode alocar sem teto ate estourar o host (o resto do projeto tem 64 MiB por padrao, E171); (2) plugin recebe `ent`, `msg`, `evt`, `scene`, `gfx`, `phys`, `juice`, `snd` sobre os mesmos `Arc<Mutex<...>>` do jogo, entao `scene.load(...)` de um plugin que em seguida falha continua pendente e troca a cena no proximo tick; (3) erro estruturado de binding (ex.: E020 em `ent.new(tag, 0/0)`) chega ao host como E092 generico, perdendo `code`/`fix` (R13).
- Correcao: um unico `install_sandbox(lua, shared, budget, memory_limit)` usado por `main`, `eval` e plugin; `lua.set_memory_limit(host.memory_limit)` no plugin; compartilhar `last_error`; decidir se plugin recebe bindings de mundo (se sim, snapshot/rollback do pending_scene como em A-3; se nao, negar E-codes).
- TDD: plugin com loop alocando tabela ate estourar: erro E171/E092, processo vivo; plugin que chama `scene.load("x")` e da erro nao muda a cena no tick seguinte; plugin que chama `ent.new("a", 0/0)` propaga E020.

### A-3 (Alto, confianca alta): `eval` falho deixa `scene.load` pendente e descarta erro do rollback

- Evidencia: `crates/app/src/project_extra.rs:73-75`

```rust
Err(err) => {
    let _ = self.restore(&backup);
    Err(err)
}
```

  e `crates/app/src/project_run.rs:29-32`: `if let Some(name) = self.host.take_pending_scene() { self.apply_scene(&name)?; ... }`; o `pending_scene` e um `Arc<Mutex<Option<String>>>` criado no `ScriptHost` (`crates/script/src/source.rs:157`) e clonado para a VM de `eval` (`crates/script/src/eval.rs:59`).
- Por que e bug: `pending_scene` nao entra no snapshot/backup. `engine eval "scene.load('outra'); error('x')"` retorna erro, `restore(backup)` restaura mundo/RNG/filas/controladores, mas o pedido de troca de cena sobrevive e o proximo `run_frames` troca a cena, exatamente a "mutacao parcial" que o docstring jura evitar (`project_extra.rs:60-61`). Alem disso o `Result` do restore e engolido: se o restore falhar, o erro real some e o estado fica meio restaurado (R18).
- Correcao: `backup` deve guardar/limpar `pending_scene` (ex.: `self.host.take_pending_scene()` antes de iniciar o eval e restaurar o valor original no rollback), e `self.restore(&backup)?` (ou propagar como erro composto mantendo o erro do eval no `msg`).
- TDD: `eval("scene.load('outra'); error('x')")` seguido de `run_frames(1)` mantem `project.scene`; teste de que falha do restore e reportada.

### A-4 (Medio, confianca alta): `state_codec::read_len_prefixed` estoura `self.pos + len` e panic em snapshot manipulado

- Evidencia: `crates/script/src/state_codec.rs:114-118`

```rust
if self.pos + len > self.bytes.len() {
    return Err(bad("string truncada no estado", "regenere o snapshot"));
}
let s = String::from_utf8(self.bytes[self.pos..self.pos + len].to_vec())
```

- Input que dispara: snapshot TOML direto (o formato antigo sem envelope e aceito sem checksum em `crates/app/src/snapshot.rs:275-280`) com `version = 2`, `controller_states = { player = "S18446744073709551615:x" }`, rodando `engine snapshot restore`/`rewind`/`playtest`. Em debug `pos + len` panica por overflow; em release o add faz wrap, passa do teste e `bytes[26..25]` panica (slice start > end). `release` usa `panic = "abort"` (Cargo.toml), entao o processo morre em vez de devolver E180.
- Correcao: `let end = self.pos.checked_add(len).filter(|e| *e <= self.bytes.len()).ok_or_else(...)?;` e `get(self.pos..end)`, mais um teto de tamanho do estado (ex.: 1 MiB) no decode.
- TDD: `StateValue::decode("S18446744073709551615:x")`, `decode("K18446744073709551615:x")`, `decode("S5:ab")` retornam E180, sem panic; e `restore_file` com esse TOML retorna E180.

### A-5 (Medio, confianca alta): aritmetica i32 do raster e da fonte estoura com coordenadas extremas vindas do Luau (panic em debug)

- Evidencia: `crates/gfx/src/raster.rs:40,43,58,65,70` (`x - self.cam_x`, `y - self.cam_y`), `raster.rs:117-119`

```rust
let px0 = (-x).max(0);
let px1 = (fb.width as i32 - x).min(sw);
```

  e `crates/gfx/src/font.rs:35-39` (`fb.set(cx + col as i32, y + row, color)` e `cx += 6`).
- Inputs: `gfx.spr("player", -2147483648, 0)` (`(-x)` overflows), `gfx.cam(-1, 0); gfx.spr("player", 2147483647, 0)` (`x - cam_x`), `gfx.text("AB", 2147483647, 0, 1)` (`cx += 6`). O perfil dev so seta `opt-level = 1` (`Cargo.toml`), entao `overflow-checks` esta ligado: script ou copy-paste hostil derruba `engine run`, `live`, `record` e o editor. Em release o wrap salva por acidente em parte dos casos (o resultado do clip fica dependente de wrap).
- Correcao: `saturating_sub` na camera; em `spr`, calcular clip em `i64` (ou `saturating_neg` + early-out quando `x <= -sw` ou `x >= fb.width`) antes do loop; `draw_text` com `saturating_add` e retorno antecipado quando `cx` sai do framebuffer.
- TDD: `Raster::exec` com `Cam { x: -1 }` + `Spr { x: i32::MAX }` e `Spr { x: i32::MIN }` nao panica e nao escreve; `draw_text(fb, "AB", i32::MAX, 0, 1)` nao panica.

### A-6 (Medio, confianca alta): CLI panica com entrada Unicode/malformada em quatro pontos de slice de `&str`

- Evidencia e inputs:
  1. `crates/app/src/net_cli.rs:44`: `u8::from_str_radix(&text[i * 2..i * 2 + 2], 16)` depois de `text.len() != 64` (bytes). `engine net --room "aé0000...0"` (64 bytes, `é` ocupa 1..3) panica no i=0: indice 2 nao e fronteira de char.
  2. `crates/app/src/search_cmd.rs:94`: `if term.len() >= 5 { let stem = &term[..5]; ... }`. `engine search ççç` (6 bytes, fronteiras 0,2,4,6) panica: 5 nao e fronteira.
  3. `crates/app/src/expect.rs:97-100`: `if text.starts_with('"') && text.ends_with('"') { return Actual::Str(text[1..text.len() - 1]...) }`. Para `text == "\""` (uma aspa so), `text[1..0]` panica. Input: `engine test --expect 'player.name=="'`.
  4. `crates/app/src/why_audio.rs:173-179`: `let after = &rest[pos + "snd.play(".len()..]; ... rest = &after[1..];`. Se o arquivo termina em `snd.play(` (`after` vazio), `&after[1..]` panica (byte index 1 out of bounds); se o char seguinte e multibyte (`snd.play(é`), `&after[1..]` panica por fronteira. Input: `main.luau` terminando com `snd.play(` e `engine why no-sound`.
- Por que e bug: slicing de `&str` por byte panica mesmo em release e `panic = "abort"` mata o processo; R13 manda erro estruturado com `code`/`fix`, e o rubric cita unicode no terminal explicitamente.
- Correcao: `net_cli`: validar `text.is_ascii()` antes e usar `text.as_bytes().chunks_exact(2)`; `search_cmd`: `term.char_indices().nth(5)` (ou `get(..5)`); `expect.rs`: exigir `text.len() >= 2` para remover aspas; `why_audio`: `rest = &after[after.chars().next().map_or(0, char::len_utf8)..]` (ou `get(1..).unwrap_or("")`).
- TDD: um teste por entrada acima esperando `Err`/exit 2 sem panic.

### A-7 (Medio, confianca alta): posicional que coincide com nome de comando sobrescreve o comando no parser de args

- Evidencia: `crates/app/src/args_flags.rs:139-145`

```rust
"run" | "state" | ... | "net" => {
    *command = Some(arg)
}
```

- Inputs: `engine new run` (deveria criar projeto `run`) vira `Command::Run` e executa o projeto corrente; `engine eval run` (codigo Luau `run`) vira `Command::Run` e falha com "eval requires Luau code"; `engine snapshot save run`, `engine docs why`, `engine search state` idem. O nome do comando e aceito em qualquer posicao, e o ultimo vence.
- Por que e bug: o parser nao distingue comando de posicional; flags como `--filter`/`--out` nao sofrem disso porque `next_value` consome o token. Viola a CLI como contrato (flags globais, R13/exit codes).
- Correcao: armazenar o comando somente quando `command.is_none()` (ou tratar argv[0] como comando, como `--help` ja faz em `crates/app/src/args.rs:10-24`); posicional depois do comando nunca reclassifica.
- TDD: `parse(["new","run"]) == Command::New, name = Some("run")`; `parse(["eval","run"]) == Command::Eval, eval_code = Some("run")`; `parse(["snapshot","save","run"])` mantem Snapshot.

### A-8 (Medio, confianca alta): `raycast_all` satura `dx*dx` em Q16.16 e normaliza a direcao errada quando `|dx|` ou `|dy|` > ~181

- Evidencia: `crates/physics/src/spatial.rs:168-172`

```rust
let len = (dx * dx + dy * dy).sqrt();
...
let ndx = dx / len;
let ndy = dy / len;
```

- Por que e bug: `Fixed::mul` satura para `Fixed::MAX` quando o raw ao quadrado estoura i32 (`crates/math/src/ops.rs:20-30`). Para `dx = 1000` (raw 6.55e7), `dx*dx` satura e `len = sqrt(32767.99) ≈ 181.0`; `ndx = 1000/181 ≈ 5.52`. O teste de alcance de `ray_aabb` compara `t` (na espaco do raio normalizado) com `max_dist`, entao o alcance efetivo vira `ndx * max_dist ≈ 55` em vez de 10. Input: `phys.raycast(0, 0, 1000, 0, 10)` com solido em x=50 acerta (deveria errar; 50 > 10); idem `(300, 0, 100)` com alvo em 150. O resultado muda com a magnitude do vetor direcao, que deveria ser irrelevante.
- Correcao: comprimento em inteiro largo (`u64` Q16: soma dos quadrados em `u128`/`u64` e `isqrt`, ou `hypot` fixo com escala) e depois `ndx = dx / len`; teste com direcoes de magnitudes diferentes apontando para o mesmo alvo.
- TDD: direcao `(1000,0)` e `(1,0)` com `max_dist = 10` e alvo em 50 dao o mesmo resultado (nenhum hit); direcao `(200,0)` com `max_dist = 10` e alvo em 8 da hit em 8; direcao `(3,4)` com `max_dist = 10` alcanca alvo a 10.

### A-9 (Medio, confianca alta): snapshot de `attach` com entidade sem key perde a relacao em silencio ou quebra o restore inteiro

- Evidencia: `crates/ecs/src/snapshot.rs:156-161` (snapshot)

```rust
parent: slot.attach.and_then(|a| self.slots.get(a.parent.index() as usize).and_then(|s| s.name.clone())),
relation_offset: slot.attach.map(|a| [a.offset_x, a.offset_y]),
```

  e `snapshot.rs:117-131` (restore)

```rust
let (Some(parent_key), Some(offset)) = (entity.parent.as_ref(), entity.relation_offset) else { continue; };
let child = world.resolve(&entity.key).ok_or_else(|| format!("entidade {} ausente", entity.key))?;
```

- Por que e bug: entidades criadas em runtime por `ent.new`/`ent.spawn` nao tem key (`bind_ent.rs:17-24`, `set_name` so e chamado para cena/snapshot), e `ent.attach` so exige slot ativo e `Transform` (`relations.rs:27-40`). Caso (a): filho sem nome sob pai nomeado (ex.: projetil de `ent.new("bullet")` com `ent.attach(b, player)`): `snapshot()` grava `key = ""`, `parent = Some("player")`; `restore()` faz `world.resolve("") = None` e falha E043 "entidade ausente". Ou seja, um estado valido de jogo nao sobrevive a `engine snapshot restore`, `rewind` nem rollback de rede, e a falha e total. Caso (b): pai sem nome: `parent = None` mas `relation_offset = Some`, o restore cai no `continue` e a relacao some sem erro algum (hierarquia muda depois do restore).
- Correcao: nao silenciar: ou exigir key no `World::snapshot`/`GameBus::snapshot` (erro E041 explicito, como `game_bus.rs:219-231` ja faz para filas), ou serializar attach por posicao/ordem de slot validada; e trocar o par `Option<String>` + `Option<[Fixed;2]>` por um unico `Option<ParentRef>` (ver B-5).
- TDD: `ent.new("b", 0, 0)` + `ent.attach(b, player)` com player nomeado: `snapshot()` seguido de `restore()` devolve E041 explicito (ou restaura integro); pai sem key tambem erro explicito, nunca `continue` mudo.

### A-10 (Medio, confianca alta): `on_event` global do Luau engole erro, e `ent.spawn` de preset ignora erros de componente

- Evidencia: `crates/script/src/deliver.rs:198-206`

```rust
fn call_global<A: mlua::IntoLuaMulti>(&self, name: &str, args: A) {
    ...
    let _ = func.call::<()>(args);
}
```

  e `crates/script/src/bind_ent.rs:40-51` (`let _ = world.add_transform(...)`, `let _ = world.add_sprite(...)`, `let _ = world.add_collider(...)`).
- Por que e bug: um erro ou estouro de orcamento dentro de `function on_event(name, payload)` em `main.luau` e descartado; a simulacao continua e nenhum diagnostico sai (R13/R18). Em `ent.spawn`, um preset que tenta adicionar componente que ja existe (ex.: Transform duplicado) falha em silencio e aplica o preset pela metade.
- Correcao: `call_global` devolve `Result<(), EngineError>` e propaga via `self.take_error("main.luau", e)`; em `ent.spawn`, propagar `add_*` com `map_err(|e| s.fail(ecs::to_engine_error(e, id)))` (ou documentar por que e best-effort e emitir observacao).
- TDD: `function on_event() error("boom") end` + `evt.emit("x")` faz `run_frames(1)` retornar erro E050 com linha; `ent.spawn` de preset sobre entidade com Transform nao duplica nem engole.

### A-11 (Medio, confianca media): `restore` muta o projeto antes de concluir e `to_toml` vira string vazia em erro de serializacao

- Evidencia: `crates/app/src/snapshot.rs:155-183` (`*self.world.lock() = world;` na 155, `*self.bus...` na 156, clock/frame_hash/input nas 157-170, e `restore_controllers(...)` so na 180, que comeca com `instances.clear(); modules.clear()` em `controller_state.rs:48-49`); `crates/app/src/snapshot.rs:296` e `crates/ecs/src/snapshot.rs:60`:

```rust
toml::to_string_pretty(self).unwrap_or_else(|_| String::new())
```

- Por que e bug: (1) `validate::controller_states` valida a presenca e o decode antes (bom), mas `restore_controllers` ainda pode falhar depois do swap: `module_table(&config.module)` carrega/compila o Luau do controlador (arquivo ausente, erro de sintaxe) ou `to_table` falha; nesse ponto o mundo novo ja esta publicado, o RNG/input/clock foram trocados e os controladores foram limpos: estado parcial com erro retornado. (2) `to_toml` engolindo o erro grava snapshot com payload vazio e checksum FNV coerente sobre o vazio (`save_snapshot` calcula o checksum depois), que so falha na hora do restore; `state_hash` tambem passaria a hashear o vazio. R18 proibe fallback silencioso.
- Correcao: montar tudo que pode falhar (modulos carregados, tabelas `self`, `GameBus::restore`) em estruturas locais antes de qualquer swap e so entao publicar; `to_toml` devolve `Result<String, EngineError>` e `save_snapshot`/`state_hash`/`ecs::Snapshot::to_toml` propagam.
- TDD: projeto com controlador cuja config aponta para modulo com erro de sintaxe: `restore` retorna erro e `state_hash()` do projeto nao muda; `to_toml` com valor nao serializavel retorna Err (nao string vazia).

### A-12 (Medio, confianca media/hipotese): PNG 16-bit e aceito e lido como bytes errados em `load_png`

- Evidencia: `crates/assets/src/png.rs:28-60`: `bpp` vem so de `info.color_type` (`Rgba => 4`, `Rgb => 3`); nao ha checagem de `info.bit_depth`, e o laco faz `let o = i * bpp; raw[o + 3]`.
- Por que e bug (hipotese parcial: confirmar `Transformations` default do `png 0.18`): sem expansao para 8 bits, um PNG RGBA 16-bit tem `buffer_size = w*h*8` bytes; o codigo le 4 bytes por pixel, tratando os 16 bits por canal como dois pixels e ignorando a segunda metade da imagem. Nao ha erro: o sprite fica garbled silenciosamente, apesar da mensagem de erro dizer "use PNG 8-bit RGB ou RGBA".
- Correcao: rejeitar `info.bit_depth != png::BitDepth::Eight` com E100 (e `ColorType` fora de Rgb/Rgba), com `at(path)`.
- TDD: PNG 16-bit RGBA em `load_png` retorna E100.

### A-13 (Baixo, confianca alta): `World::set_name` corrompe o indice `names` quando rejeita chave duplicada

- Evidencia: `crates/ecs/src/world.rs:168-178`

```rust
if let Some(prev) = self.slots[index].name.take() { self.names.remove(&prev); }
if self.names.insert(name.to_string(), entity.index()).is_some() {
    return Err(ComponentError::DuplicateKey(name.to_string()));
}
self.slots[index].name = Some(name.to_string());
```

- Por que e bug: `insert` substitui o mapeamento antigo antes de checar `.is_some()`; ao retornar `DuplicateKey`, `names[name]` aponta para a entidade nova, o slot antigo continua com `name` e a entidade nova ficou sem nome (o `take` ja removeu). `resolve(name)` passa a devolver outra entidade. Hoje os chamadores (`scene_mount.rs:87`, `Snapshot::restore`) abortam a montagem no primeiro erro, entao o impacto e latente, mas e invariante de biblioteca quebrada (e facilira bug futuro).
- Correcao: checar `names.contains_key(name)` antes de qualquer mutacao; remover o nome antigo apenas depois de validar; ou usar `hash_map::Entry` com `or_insert` so depois do ok.
- TDD: `w.set_name(a, "x")`; `w.set_name(b, "x").is_err()`; `w.resolve("x") == Some(a)`; `w.name(b)` continua o valor anterior.

### A-14 (Baixo, confianca media): `fmt_toon` so tem `debug_assert!` para tabela aninhada em linha e em release imprime `(tabela)`

- Evidencia: `crates/fmt-toon/src/lib.rs:86-93` e `132`:

```rust
debug_assert!(row.iter().all(|c| !matches!(c, Value::Table { .. } | Value::Map(_))), ...);
...
Value::Map(_) | Value::Table { .. } => String::from("(tabela)"),
```

- Por que e bug: R12 (saida estruturada so pelo encoder) e R18: em release, um produtor que coloque tabela dentro de linha perde o dado e emite `(tabela)` sem erro. `Value::Table`/`Value::Map` sao tipos folgados para linhas.
- Correcao: `render_table` retorna `Result<(), EngineError>` (ou `Value::Table` aceita `Vec<Vec<Value>>` e valida tipos na construcao); `Formatter::format` nao pode falhar, entao validar no construtor de `Value` (tipo de linha escalar).
- TDD: `Value::table(fields, vec![vec![Value::table(...)]])` falha na construcao ou `format` devolve erro, nunca `(tabela)`.

### A-15 (Baixo, confianca alta): MCP `serve` le linha sem teto de tamanho

- Evidencia: `crates/mcp/src/protocol.rs:19-26` (`let mut line = String::new(); loop { line.clear(); input.read_line(&mut line)... }`).
- Por que e bug: um cliente que escreva bytes sem `\n` cresce `line` ate a memoria acabar; o servidor MCP e stdio local mas o protocolo aceita cliente arbitrario (e um agente podendo gerar saida errada). Nao ha erro JSON-RPC para linha gigante.
- Correcao: ler com `Read::take(MAX_LINE)` ou `read_until` em buffer limitado (ex.: 4 MiB); acima disso responder `-32600`/`-32700` e drenar ate o `\n`.
- TDD: linha de 2 MiB sem newline retorna erro JSON-RPC e o servidor continua atendendo a proxima linha valida.

### A-16 (Baixo, confianca alta): ordem do tick diverge do contrato documentado (input antes da entrega de mensagens)

- Evidencia: `crates/app/src/project_mount.rs:124-135`: `tick.set_input(...)` e depois `tick.set_deliver(...)`; `crates/core/src/tick.rs:71-95` executa `input` -> `deliver` -> `update` -> `systems` -> `draw`. `AGENTS.md` secao 3: "1) aplicar mudancas estruturais... -> 2) entregar mensagens/eventos do tick anterior -> 3) input -> 4) Luau update(dt)...".
- Por que e bug: `on_message`/`on_event` dos controladores chamam `input.down()` e passam a ver o estado do frame novo (com as bordas recem-aplicadas por `begin_frame`) em vez do estado anterior, como manda o contrato de replay. E divergencia entre doc e codigo; o rubric trata doc contraditorio como achado.
- Correcao: trocar os setters (deliver antes de input) e fixar a ordem com teste; ou, se a ordem nova e a desejada, atualizar `AGENTS.md` e o contrato de replay junto (R20).
- TDD: controlador com `on_message` registra `input.down("jump")`; com `queue_input("jump", true)` no mesmo tick, `on_message` deve ver o valor anterior (false) segundo o contrato.

### A-17 (Baixo, confianca media): `engine run --help` devolve "unknown flag" exit 2; o help so existe como primeiro argumento

- Evidencia: `crates/app/src/args.rs:10-24` (o banner/help so olha `argv.first()`), `crates/app/src/args_flags.rs:290-294` (`other if other.starts_with("--") => usage_error("unknown flag")`).
- Por que e bug: o commit `da55083` fixa `--help/help/-h` = banner+uso, exit 0; qualquer `engine <cmd> --help` ainda sai 2 com "unknown flag", e `engine --format json --help` tambem (help nao e primeiro). E inconsistencia de CLI que o agente MCP/CLI vai bater.
- Correcao: tratar `--help`/`-h` em qualquer posicao do parser (antes de reportar unknown flag) e testar; ou congelar o comportamento no doc se for intencional.
- TDD: `parse(["run", "--help"])` imprime help em stdout e retorna `ExitCode::SUCCESS`.

## Pass A: quebras, determinismo e erros silenciosos

- D-1 (Baixo/Medio, confianca alta): float nao finito entra em props e payload. `crates/script/src/bindings.rs:172` (`mlua::Value::Number(v) => Some(PropValue::Float(*v))`) nao rejeita NaN/inf; `crates/core/src/game_bus.rs:250-283` (`validate`) valida nome, tamanho de payload e tamanho de texto, mas nao `PropValue::Float.is_finite()`. `ent.set(e, "x", 0/0)` grava NaN no estado; `state_codec` grava os bits (`F` + `to_bits`, `state_codec.rs:52-58`) e o decode rejeita nao finito (`state_codec.rs:173-180`), entao o snapshot salvo nao restaura; `state_hash` (TOML do snapshot) muda de representacao. Correcao: rejeitar nao finito em `prop()` com E020 (como `Shared::fixed` faz) e em `validate`; teste TDD: `ent.set(e,"x",0/0)` devolve E020.
- D-2 (Medio, hipotese): hot reload nao chama `unload` nos controladores antigos e perde o estado `self`. `crates/app/src/project_extra.rs:32-48`: `hot_reload` troca `self.host = Rc::new(new_host)` (VM nova com `instances`/`modules` vazios, `source.rs:157-235`) e chama `sync_controllers()`, que cria todos os controladores de novo (`new` + `load`) nos `Instances` da VM nova; os `Instance` da VM antiga sao descartados com o `Rc` sem `unload`. AGENTS secao 3: "`unload` 1x na remocao/substituicao"; "Hot reload preserva dados compativeis". O estado em `ent.get/set` sobrevive (vive no `World`), o estado em `self` nao. Hipótese: confirmar se e aceito pelo contrato de fase 4 ou se e bug.
- D-3 (Baixo, hipotese): `run_inner` no hitstop/slowmo faz `self.clock.advance(); continue;` (`crates/app/src/project_run.rs:55-62`), pulando `tick.frame` (update/draw), raster, `frame_hash`, `capture.flush`, `gc_step`, invariantes e `rewind_after_tick`. `frame_hash` fica igual ao tick anterior durante o hitstop e o replay/rewind nao gravam nada nesses ticks. Se for intencional (presentation), documentar no contrato de replay; senao, isolar so o update de simulacao.
- D-4 (Baixo, confianca alta): `Registry::known()` devolve iteracao de `HashMap` (`crates/assets/src/registry.rs:160-162`: `self.names.keys().map(...)`) e nao tem chamador hoje (grep). E um iterador de ordem instavel exposto numa API publica do crate; o primeiro uso em saida/`check`/TOON viola R7. Remover ou ordenar como `names()` (linhas 168-172) ja faz.
- D-5 (Baixo, confianca alta): troca de cena com falha de `unload` deixa o mundo antigo sem controladores. `crates/app/src/project_run.rs:186-188` (`self.host.sync_controllers(&[])?;`): `unload_index` remove a instancia ANTES de chamar `unload` (`crates/script/src/controllers.rs:104-116`), entao o erro volta, `apply_scene` aborta antes de limpar o mundo, mas todas as instancias ja foram removidas e os `self` se perderam; no tick seguinte `run_inner` chama `sync_controllers()` e recria tudo do zero (`new` + `load` de novo). O erro de unload nao e retomado.
- Erros silenciosos (R18) restantes, menores: `crates/assets/src/png.rs:28` `output_buffer_size().unwrap_or(1 << 26)` (fallback magico de 64 MiB); `crates/assets/src/registry.rs:192` `entries.flatten()` ignora erro de entrada do diretorio; `crates/script/src/eval.rs:206,218` `to_str().map(...).unwrap_or_default()` (string UTF-8 invalida vira vazia no resultado do eval); `crates/app/src/check.rs:220-226` cadeia `.ok()` engole erro de `EngineConfig::load`/`Palette::load` ao montar a paleta de `asset_errors`; `crates/app/src/why_audio.rs:169-171` arquivo ilegivel e pulado; `crates/script/src/plugins.rs:140` `let _ = lua.globals().set("plugin_name", plugin)`; `crates/ecs/src/command_buffer.rs:213` `.unwrap_or([0; 8])` num slice de tamanho fixo (inofensivo, mas esconde invariante).
- R9 (observacao nao altera simulacao): conferido `in_draw` + `guard_draw` em todas as mutacoes de mundo (`bind_ent`, `bind_game`, `bind_juice`, `bind_audio`, `input.queue`); `snd.play` tambem e guardado; nao achei leitura que muta. `engine state/why/log` leem por lock.
- R10 (handle obsoleto): `slot()`/`slot_mut()` conferem geracao e `Removed` (`ecs/src/world.rs:275-289`); `EntityId::from_raw` sempre passa por `with_entity`/`active_slot`. Ok.
- R11 (filas): cap 4096 no `GameBus` de projeto (`project.rs:120`), cap 1024 default no crate, `validate` 16 campos/32/128 chars, entrega no proximo tick por ordem de emissao, destino morto gera observacao `message_dropped` (`deliver.rs:20-30`). O unico descarte mudo e `observe` acima do cap (diagnostico, `game_bus.rs:102-110`).
- R7 (determinismo): sem `Instant`/`SystemTime` na simulacao (so `profile`/`window`/rede); `HashMap` so para lookup (exceto D-4); `sort_unstable` em `apply_hierarchy` com chave `(depth, index)` total (deterministico); `lua_to_api` ordena chaves; `state_codec` ordena chaves (`state.rs:59-60`); `serde_json::Map` default e BTreeMap. OK.

## Pass B: qualidade estrutural e code-judo

Prioridade do rubric: regressoes estruturais, simplificacao dramatica, spaghetti, fronteiras/tipos, tamanho de arquivo, modularidade, legibilidade.

### B-1 (alta prioridade): o R1 foi comprado por fragmentacao mecanica, nao por coesao

- Numeros: 435 arquivos fonte, 72.334 linhas (media 166). 90 arquivos na faixa 250..300 (empacotados no orcamento), 46 declaracoes `#[path = "..."]` para pendurar arquivos extras dentro de um modulo "pai" mantido abaixo de 300 linhas, 398 itens `pub(crate)`. Exemplos: `crates/app/src/project.rs:4-8` pendura `project_extra.rs`, `project_pak.rs`, `project_run.rs`; `crates/app/src/args_flags.rs:9` pendura `args_net.rs`; `crates/app/src/snapshot.rs:15` pendura `snapshot_validate.rs`; `crates/app/src/plugins.rs:11-15` pendura `plugins_manifest.rs`, `plugins_native.rs`, `plugins_pak.rs`; `crates/net/src/ice.rs:9-16` pendura `ice_types`, `ice_handle`, `ice_mesh`, `ice_ops`; `crates/app/src/log.rs:113` (`log_read.rs`), `crates/app/src/journal.rs:12,220`, `crates/app/src/live_feed.rs:8`, `crates/app/src/native_host.rs:46`, `crates/app/src/state.rs:62`, `crates/app/src/session.rs:12`, `crates/cli/src/config.rs` + `config_misc.rs`, `crates/script/src/source.rs` + `bind_*`.
- Por que e problema estrutural: `#[path]` e chave de orcamento, nao fronteira. Os "modulos" resultantes nao podem existir sem o pai, compartilham campos privados por `pub(crate)` e o leitor nao enxerga a fronteira. O custo aparece em `app`: 112 arquivos planos em `src/` sem diretorios, tudo com acesso mutuo. O `xtask arch-check` valida so `src/` (`xtask/src/arch_deps.rs:18-24,32-34,64`): os 102 arquivos de teste ficam fora, e 17 passam de 300 linhas (ate 970 em `crates/app/tests/phase12_net.rs`, 884 em `crates/net/tests/phase12_net.rs`).
- Remedio concreto: manter R1, mas trocar o criterio de "arquivo" para "modulo" e aceitar diretorios (`mod run;` com `run/mod.rs` e subarquivos) em vez de `#[path]`; transformar os pares `x.rs`+`x_extra.rs` em diretorios reais; quebrar `app/src` em subdiretorios por area (`cli/`, `project/`, `mcp/`, `net/`, `live/`, `record/`, `check/`). E aplicar R1 a `tests/` ou aceitar explicitamente a excecao no `AGENTS.md` (hoje o texto nao a declara).

### B-2 (alta prioridade, code-judo): `ScriptHost` tem 3 construtores de 10 a 12 parametros, `Shared` com 12 campos `Arc<Mutex<...>>` e 134 `.expect("poisoned")`

- Evidencia: `crates/script/src/lib.rs:78,106,139` (`new`, `new_with_limit`, `new_with_source_limit`), `crates/script/src/source.rs:131-145` (`construct` com 12 parametros e `#[allow(clippy::too_many_arguments)]`), `crates/script/src/bindings.rs:23-41` (`Shared` com `world`, `rng`, `commands`, `registry`, `input`, `last_error`, `in_draw`, `bus`, `pending_scene`, `current`, `juice`, `audio`), 134 ocorrencias de `.lock().expect("poisoned")` em `crates/*/src` (15 em `project_run.rs`, 12 em `snapshot.rs`, 9 em `deliver.rs`, 9 em `bindings.rs`, 9 em `bind_juice.rs`, 9 em `bind_game.rs`, 7 em `bind_ent.rs`), 20 `#[allow(clippy::too_many_arguments)]` no repo (7 em `render_draw.rs`, 4 em `script/src/lib.rs`+`source.rs`, etc.).
- Code-judo: (1) `struct ScriptDeps { world, rng, commands, registry, input, in_draw, bus, juice, audio, memory_limit }` com `ScriptHost::new(deps, source)` (1 construtor, 0 `allow`); os 3 atuais viram chamadas de `ScriptDeps::dir(...)`/`ScriptDeps::source(...)`. (2) Um newtype `Locked<T>` com `fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R` que trata poisoning com `unwrap_or_else(PoisonError::into_inner)` (poisoning e puramente interno aqui: a VM e single-thread, o mutex e para `Arc` compartilhado com closures `'static`; `expect("poisoned")` nao protege invariante nenhuma, so transforma panic alheio em abort). Isso apaga ~100 linhas de boilerplate e 134 `expect`, e o mesmo vale para `app` (`project_run.rs`, `snapshot.rs`).
- Efeito: menos parametros, sem `allow(too_many_arguments)`, um so ponto para A-2/A-3 (shared de pending_scene/last_error).

### B-3 (alta prioridade): 12 copias da mesma FNV-1a e helpers duplicados

- Evidencia: `fnv1a` reimplementada em `crates/app/src/fingerprint.rs:6`, `crates/app/src/build_pack.rs:110`, `crates/app/src/journal_files.rs:96`, `crates/app/src/live_feed_scan.rs:136`, `crates/assets/src/meta_io.rs:9`, `crates/juice/src/vfx_io.rs:93`, `crates/pak/src/format.rs:100`; e inline (`0xcbf29ce484222325`) em `crates/app/src/build_cmd.rs:187,226`, `crates/app/src/mcp_clients.rs:106`, `crates/app/src/project_pak.rs:215`, `crates/assets/src/registry_maps`? nao, em `crates/gfx/src/palette.rs:198`, `crates/gfx/src/export.rs:16`, `crates/api/src/sprite.rs:52`, `crates/editor-core/src/scene_doc_types.rs:207`. Mesmo padrao: `first_string` duas vezes (`crates/app/src/why_audio.rs:93` e `crates/editor-core/src/document.rs:247`); `require`/`require_audio` (`script/src/bind_juice.rs:119-128`, `script/src/bind_audio.rs:55-67`); `to_toml(self) -> String` duplicado (`app/src/snapshot.rs:295-297`, `ecs/src/snapshot.rs:59-61`).
- Remedio: uma funcao canonica `fnv1a(bytes: &[u8]) -> u64` num lugar baixo (`api::hash` ou mini-crate `hash`), reexportada; `canonical_toml<T: Serialize>(v) -> Result<String, EngineError>` unico (e ja resolve A-11); `first_string` em modulo compartilhado de parse de Luau (`editor-core` ou um `luau_text` minusculo). O `xtask` tambem pode falhar em `0xcbf29ce484222325` duplicado em `src/`.

### B-4 (alta prioridade): `app` e deposito, nao composition root; `live`/`editor-gpui` tambem concentram

- Evidencia: `crates/app` tem 158 arquivos e ~30k linhas (19.300 em `src`, 112 arquivos planos), incluindo: encoder GIF LZW (`crates/app/src/record_gif.rs:66-133`), tokenizer/linter Luau caseiro (`crates/app/src/lints.rs`, `lints_tokens.rs`, `lints_api.rs`), parser de invariantes (`invariants_parse.rs`, `invariants_expr.rs`), runtime P2P/DHT/ICE (`net_p2p.rs`, `net_p2p_discover.rs`, `net_p2p_ice.rs`, `net_runtime.rs`, `net_adapter.rs`, `net_cli.rs`), git checkpoint (`gitcheckpoint.rs`), backend MCP inteiro (`mcp_backend.rs`, `mcp_clients.rs`, `mcp_workflow.rs`), feed do Live (`live_feed.rs`, `live_diff.rs`, `live_window.rs`, `live_cmd.rs`), `replay_format`, `record_mp4` (spawn de ffmpeg), `analyze` (spawn de luau-analyze). `AGENTS.md` secao 2 diz: "`app` = composition root"; "Ferramentas: `cli`, `fmt-toon`, `fmt-json`, `agent`, `profiler`, `live`, `window`, `mcp`, `editor-*`. Sem logica de jogo;".
- Por que e problema: `app` virou o lugar onde tudo que nao tem crate cai; isso infla o crate e cria acoplamento por acesso `pub(crate)` (ver B-1), e o teste de "tree sem GPUI" sozinho nao mede fronteira. `record_gif` (encoder de formato) e `lints` (analise de Luau) sao candidatos diretos a crates proprios (`fmt-gif`/`record`, `luau-lint`) sem tocar runtime.
- Remedio: mover para modulos/crates por coesao: `crates/fmt-gif` (GIF puro, testado sozinho), `crates/luau-lint` (ou usar o `luau-analyze` vendorizado para AST), `crates/invariants` (parser+eval), `crates/app/src/net/` (submodulo), `crates/app/src/mcp/` (backend), `crates/app/src/live/` (feed/diff). `app` fica so com orquestracao/CLI dispatch. Se o custo de crate novo for indesejado (R "modulo interno primeiro"), subdiretorios com `mod.rs` ja dao a fronteira e reduzem o `pub(crate)` global.

### B-5 (media prioridade, tipo/fronteira): estado duplicado em `World.names` + `Slot.name`, e `parent` + `relation_offset` como duas `Option` independentes

- Evidencia: `crates/ecs/src/world.rs:73` (`names: HashMap<String, u32>`) e `world.rs:48` (`Slot.name`), sincronizados a mao em `set_name`/`release` (base de A-13); `crates/ecs/src/snapshot.rs:32-43` (`parent: Option<String>`, `relation_offset: Option<[Fixed; 2]>`), combinacoes invalidas representaveis que o restore ignora (base de A-9).
- Remedio (code-judo): um unico tipo de verdade. `World` poderia guardar so `names: BTreeMap<String, u32>` (ou so `Slot.name`) com um mapa invertido reconstruido em `resolve`, ou um pequeno `NameIndex` dono do invariante (1 nome por slot, 1 slot por nome) com `set/take/resolve` testado isolado; `ParentRef { key: String, offset: [Fixed; 2] }` em `EntitySnapshot` (`Option<ParentRef>` com `#[serde(default)]`) elimina o par de Options e o `continue` silencioso.

### B-6 (media prioridade): erros internos como `String` cruzam fronteiras e perdem `code`/`fix` (R13)

- Evidencia: `ecs::Snapshot::restore -> Result<World, String>` (`crates/ecs/src/snapshot.rs:69`), `InvValue::eval -> Result<_, String>` (`crates/app/src/invariants_expr.rs:58`), `RollbackState::restore/step -> Result<_, String>` (`crates/net/src/player_frame.rs:103-109` e trait), `live::agent::append_action -> Result<(), String>` (`crates/live/src/agent.rs:120`), `script/controllers.rs` `invalid(name, fix)` descarta nome/campos originais em `Err` de `module.get`.
- Por que: cada camada re-embrulha em E-codes genericos (E043, E092, E144) e textos como `format!("{e:?}")` (`ecs/src/snapshot.rs:73-115`); o contrato R13 (code estavel + file + line + fix + docs) se perde e o agente so ve a mensagem. Remedio: `EngineError` (api) ja e cloneavel; use-o nessas fronteiras (ou um enum de dominio que converta para `EngineError` com `code`/`fix` no ponto da conversao) e pare de usar `Debug` de `ComponentError` como mensagem.

### B-7 (media prioridade): `Registry` e god-object com 8 `HashMap` `pub(crate)` e duas versoes da mesma resolucao

- Evidencia: `crates/assets/src/registry.rs:14-29` (`sprites`, `names`, `placeholders`, `meta`, `maps`, `tilemaps`, `frames`, `lazy`), `registry.rs:113-135` (`resolve_or_placeholder`, infalivel, engole erro) vs `registry.rs:137-153` (`try_resolve_or_placeholder`, falivel); `registry.rs:160-162` (`known()` morto e instavel, D-4).
- Remedy: uma unica `resolve_or_placeholder_fallible` e um adaptador fino para `api::AssetLoader`; extrair `LazyAtlasState` para `pak_assets_read` (hoje ele injeta campos em `Registry` via `pub(crate)`), `frame cache` para `frames.rs`; `Registry` fica com `sprites/names/meta` e delega mapas e tilemaps para `MapStore`.

### B-8 (media prioridade): testes lexicais e arquivos de teste monoliticos

- Evidencia: `crates/editor-gpui/tests/ui_state.rs` (teste `state_helpers_are_wired_into_the_screens`, citado no `QA_REPORT.md`) exige a chamada qualificada por texto no `.rs` da tela e proibe a string `design::INFO` por grep; `tests/ui_copy.rs`/`ui_icons.rs`/`ui_ascii.rs` fazem o mesmo (o proprio QA admite que e lexical). 17 arquivos de teste acima de 300 linhas, ate 970 (`crates/app/tests/phase12_net.rs`) e 884 (`crates/net/tests/phase12_net.rs`), 671 (`crates/app/tests/phase8.rs`).
- Por que e problema: teste de wiring lexical quebra em refactor valido (renomear helper, `use` de reexport, mudar ordem) e nao testa comportamento; e arquivo de teste monolitico e onde os mutantes sobrevivem mais facil. Remedio: para o wiring, expor uma funcao de estado pura que os helpers chamam e testar a funcao (o teste vira de unidade, nao de texto); se o scanner ficar, aceitar que e contrato de estilo, nao de comportamento. Nos testes grandes, quebrar por tema (`net/rollback`, `net/dht`, `net/turn`) e aplicar a mesma regra (ou orcamento) dos fontes.

### B-9 (media prioridade): segundo lexer de Luau caseiro nos lints

- Evidencia: `crates/app/src/lints_tokens.rs:4-57` (`strip_line` por linha, so strings de uma linha com `\`; nao trata long strings `[[...]]`, backticks interpolados, comentarios `--[[ ]]` de multiplas linhas porque o parser e linha a linha em `crates/app/src/lints.rs:138-163`) e `lints.rs:200-258` (`check_global_and_nan` com `raw.starts_with(char::is_whitespace)` como heuristica de "nivel 0").
- Por que e problema: e um parser Luau parcial onde ja existe o `luau-analyze` 0.750 vendorizado no `tools/` e o compilador no mlua (usado em `compile_chunk`). Lint E064/E063/E060/E061 pode dar falso positivo (string longa/linha multi) ou falso negativo (global dentro de bloco com indentacao estranha); o custo de manutencao e permanente. Remedio: derivar lint do AST/tokens do proprio `mlua::Compiler` (ou do `luau-analyze --formatter=plain`/`luau-ast` se disponivel) ou reduzir o escopo a regras que o compilador de fato expoe. No minimo, cobrir long strings e comentarios de bloco e adicionar testes com eles.

### B-10 (baixa prioridade): `hitstop/slowmo`, `Snapshot::restore` e outros fluxos sequenciais com estado parcial (ver A-11/D-2/D-3/D-5)

- O padrao comum: `Project` executa passos que podem falhar depois de mutar (`restore`, `apply_scene`, `hot_reload`, `sync_controllers`). Remedio estrutural: um helper de transacao em `Project` (`fn swap_atomically<T>(&mut self, prep: impl FnOnce() -> Result<T>, commit: impl FnOnce(T))`) ou a convencao "construir tudo em local, publicar no fim" usada em `apply_scene` (probe world) estendida aos outros. O `run_inner` com hitstop merece um comentario `// contrato`: se o tick de hitstop nao conta para hash, o replay precisa gravar isso.

## Regras duras do repo (R1..R21)

| Regra | Status | Evidencia | Maior risco |
|---|---|---|---|
| R1 (arquivo <=300, alvo 200) | ok no src / parcial | 435 fontes, maxima 300 (`crates/live/src/lib.rs`, `crates/app/src/replay_format.rs`); 90 entre 250 e 300; 46 `#[path]`; 17 testes >300 (ate 970); `arch-check` so varre `src/` (`xtask/src/arch_deps.rs:32-34,64`) | Fragmentacao mecanica (B-1); testes monoliticos fora da regra |
| R2 (trait <=5 metodos) | ok | 16 traits em `crates/*/src`, `arch-check` conta (`arch_deps.rs:91-135`); `McpBackend` = 5, `EditorTool` = 5, `ChunkSource` = 3 | Nenhum |
| R3 (sem globals/singletons) | ok | 2 `static` (contadores `AtomicU64` de temp em `analyze.rs:215`, `contract-suite/src/lib.rs:130`); dependencias por construtor; `Shared` e injecao explicita (mas e god-struct, B-2) | `ScriptHost`/`Project` acumulam estado mutavel compartilhado por `Arc<Mutex>` |
| R4 (sem ciclos; nucleo nao importa backend) | ok (pelo `arch-check`, nao rodei) | `xtask/src/arch_deps.rs:160-230` valida direcao/ciclos; `Cargo.toml` members | `app` como deposito (B-4) dilui a fronteira sem violar o grafo |
| R5 (Luau decide, Rust executa) | parcial | fisica/movimento em Rust (`physics`), controladores em Luau; `input` por acao em Rust | Lints/parse duplicado (B-9) e regras de jogo em `kits/` Luau ok |
| R6 (hot path zero aloc; sem 1 FFI por campo) | parcial (conhecido) | `bind_ent.rs:17-236` cada `ent.pos/set_vel/get/set` locka mutex + FFI; `docs/estado.md` admite `ent.pos` FFI por chamada (ADR 0006) | Custo por entidade em loop Luau; `commands` `Vec` push por chamada |
| R7 (determinismo) | parcial | fixed point Q16.16/Q32 (`math`), RNG semeado (`core/rng.rs`), BTreeMap nas saidas, sem relogio na sim; `Registry::known()` itera HashMap (D-4, morto); float nao finito em props (D-1); `apply_hierarchy` `sort_unstable` determinista | D-1/D-4; golden hash com NaN/estado |
| R8 (barreira para estrutural) | ok | `World::barrier` (`ecs/src/world.rs:131-161`); `ent.new/kill` enfileiram (`Op`), cena troca na barreira (`project_run.rs:29-31`); `attach` e imediato (fora da lista) | Nenhum |
| R9 (observacao nao altera simulacao) | ok | `guard_draw` em todas as mutacoes; `in_draw` em `call_draw` (`source.rs`/`lib.rs:192-197`); `state/why/log` leem sob lock | `eval` e plugin podem mutar mundo (documentado para eval; plugin em A-2) |
| R10 (handle obsoleto rejeitado) | ok | `slot()/slot_mut()` conferem geracao (`world.rs:274-289`); `with_entity`/`active_slot` | Nenhum |
| R11 (fila, proximo tick, sem descarte mudo) | ok com ressalva | `GameBus` cap 4096, ordem de emissao, `message_dropped` observado (`deliver.rs:20-30`); `observe` cap mudo so diagnostico | `on_event` global engole erro (A-10, nao e descarte de fila) |
| R12 (saida so pelo encoder, deterministica) | parcial | tudo usa `Formatter`/`Toon`; `to_toml` com fallback de string vazia (A-11); `debug_assert` de linha no TOON vira `(tabela)` em release (A-14) | Snapshot com payload vazio + checksum valido |
| R13 (erro com code+fix) | parcial | maioria dos `EngineError` ok; plugin perde code (A-2); panics de slice/overflow (A-4/A-5/A-6); `Result<_, String>` internos (B-6) | Abort do processo em vez de E-code |
| R14 (fonte unica schema) | ok (nao verificado a fundo) | `schema::SchemaRegistry::builtin()` gera `.d.luau`/docs/editor; `lints_api` usa o schema para E066 | Nao reauditei coerencia de todos os geradores |
| R15 (TOML cena / Luau / PNG mesmo loader) | ok | `core::Scene` + `scene_check` compartilhados; `Scene::load` no CLI e no editor; `assets::Registry` unico | `load_png` 16-bit (A-12) afeta CLI e editor juntos |
| R16 (API estavel, ~60 funcoes) | ok | `arch-check` reporta 50/60; `docs/estado.md` fase 7 (43) + adicoes | Nenhum |
| R17 (agente nunca gera arte final) | ok | placeholders por nome (`api::Sprite` placeholder, registry), `ART_TODO` | Nenhum |
| R18 (sem fallback silencioso) | violada | A-2 (sem memory limit, code perdido), A-3 (`let _ = restore`), A-9 (`continue` mudo no attach), A-10 (`let _ = func.call`), A-11 (`to_toml` vazio), A-14, D-1, `png.rs:28`, `check.rs:220-226`, `why_audio.rs:169`, `registry.rs:192` | Estado divergente sem diagnostico |
| R19 (medir antes de otimizar; threads off) | ok | sem rayon/threads no runtime; `math-q32`, `net`, `luau-jit` sao features opt-in; perf via `engine profile/bench` | Nenhum |
| R20 (mudar contrato do nucleo versiona) | ok | snapshot v2 aceita v1 (`snapshot.rs:136-141,259-262`); `math_backend` no snapshot (E047) | Ordem do tick divergente do doc (A-16) e mudanca de contrato nao versionada |
| R21 (respostas enxutas) | n/a no codigo | vale para respostas de agente | Nenhum |

## Top 12 correcoes priorizadas

1. **A-1 (path containment)**: `crates/script/src/plugins.rs:117-127`, `crates/app/src/project_extra.rs:14-26`, `crates/app/src/plugins_manifest.rs:190`, `crates/app/src/plugins_pak.rs:147`. Criar `contained_join` unico rejeitando `RootDir`/`Prefix`/`ParentDir` + canonicalize/starts_with. Teste primeiro: `project.read("\\Windows\\win.ini")`, `"C:foo"`, `"/etc/passwd"` -> E023. Risco de regressao: baixo (so rejeita mais; revisar cenas/`palette` existentes com caminhos relativos).
2. **A-2 (VM de plugin)**: `crates/script/src/plugins.rs:39-100`. `set_memory_limit(host.memory_limit)`, `last_error` compartilhado, `pending_scene` isolado ou coberto. Teste: plugin alloc-loop -> E171/E092; plugin com `scene.load`+erro nao troca cena. Risco: medio (plugins existentes que dependiam do `self` de `last_error`, ajustar expectativas de E092/E020).
3. **A-3 (eval rollback)**: `crates/app/src/project_extra.rs:62-77`, `crates/app/src/project_run.rs:29-32`. Salvar/limpar `pending_scene` no backup; `restore(&backup)?`. Teste: eval `scene.load`+`error`; proximo tick na cena antiga. Risco: baixo.
4. **A-4 (state_codec overflow)**: `crates/script/src/state_codec.rs:108-121`. `checked_add` + `get` + teto. Teste: `decode("S18446744073709551615:x")` -> E180. Risco: baixo (rejeita arquivo malformado que antes panica).
5. **A-5 (raster/fonte)**: `crates/gfx/src/raster.rs:40-70,117-119`, `crates/gfx/src/font.rs:35-39`. `saturating_*`, clip em i64, early-out. Teste: coords i32::MIN/MAX com cam(-1) e `draw_text` em i32::MAX. Risco: baixo (visual identico no intervalo normal; hash golden nao muda).
6. **A-6 (slices de CLI)**: `crates/app/src/net_cli.rs:35-46`, `crates/app/src/search_cmd.rs:91-95`, `crates/app/src/expect.rs:96-101`, `crates/app/src/why_audio.rs:173-179`. ASCII-check/char boundaries/`get`. Teste: os 4 inputs unicode. Risco: baixo.
7. **A-7 (args hijack)**: `crates/app/src/args_flags.rs:136-145`. Comando so quando `command.is_none()` (ou argv[0]). Teste: `new run`, `eval run`, `snapshot save run`, `docs why`. Risco: baixo, mas checar `engine why run` em docs/exemplos.
8. **A-8 (raycast)**: `crates/physics/src/spatial.rs:168-173`. Norma em inteiro largo (u64/i128 + isqrt) ou `hypot` fixo. Teste: direcoes 1000 vs 1 mesma resposta; (3,4) alcanca 10. Risco: medio (resultados de raycast mudam para entradas >181; revalidar `phys.raycast` em jogos/exemplos).
9. **A-9 (attach sem key)**: `crates/ecs/src/snapshot.rs:117-131,156-161`. Exigir key (E041) ou serializar por slot; `Option<ParentRef>`. Teste: filho runtime sem nome/pai sem nome. Risco: medio (jogos que hoje salvam snapshot com attach de entidade sem nome passam a receber erro explicito: melhor que falha tardia; checar `examples/bomberman` e testes de fase 3/12).
10. **A-10 + D-1 (excecoes e NaN)**: `crates/script/src/deliver.rs:198-206`, `crates/script/src/bind_ent.rs:40-51`, `crates/script/src/bindings.rs:172`, `crates/core/src/game_bus.rs:250-283`. `call_global` -> Result; `prop()` rejeita nao finito. Teste: `on_event` com `error("boom")`; `ent.set(...,0/0)` -> E020. Risco: medio (scripts que usavam NaN em prop pasam a falhar; e o objetivo).
11. **A-11 + A-12 + A-17**: `crates/app/src/snapshot.rs:155-183,296`, `crates/ecs/src/snapshot.rs:60`, `crates/assets/src/png.rs:28-60`, `crates/app/src/args.rs:10-24`. Restore atomico (preparar locais antes do swap), `to_toml -> Result`, PNG bit_depth, `--help` em qualquer posicao. Teste: restore com modulo quebrado nao muda `state_hash`; PNG 16-bit E100; `run --help` exit 0. Risco: medio no restore (ordem de publicacao); baixo nos outros.
12. **B-2 + B-3 (code-judo de base)**: `crates/script/src/lib.rs:78-170`, `source.rs:131-145`, `bindings.rs:23-41`; `fnv1a`/`to_toml`/`first_string` canonicos. `ScriptDeps` (1 construtor, 0 `allow(too_many_arguments)`), `Locked<T>` removendo os 134 `expect("poisoned")`, `api::hash::fnv1a` + `canonical_toml`. Risco: medio (mexe em todos os bindings; fazer depois de A-2/A-3/A-10 para nao conflitar; gates completos). Depois: B-1/B-4 (subdiretorios reais no `app`, crates `fmt-gif`/`luau-lint`/`invariants`).

## O que nao deu para verificar

- Nada foi compilado, testado ou executado (proibido pela task: contencao no `target/` com o agente principal). Todos os panics de A-4, A-5, A-6, A-7, A-9, A-12 sao derivados por leitura de codigo; a confianca alta nao substitui teste.
- A semantica Windows de `Path::is_absolute`/`join` em A-1 e documentada de `std::path` e nao foi exercitada com um teste real aqui.
- PNG 16-bit (A-12) depende do comportamento default de `png 0.18` (`Transformations`); marquei como hipotese para confirmar em teste.
- Nao revisei linha a linha: `crates/editor-gpui/src` e `tests` (69 arquivos, so orientacao e leitura de `DESIGN.md`), renderizacao do `live` (`render_*`, `palette.rs` do live, `timelapse*`, `theme`), `crates/editor-core` inteiro (li `import_psd`, `import`, `document`, `scene_doc_values`; nao li `scene_doc*`, `canvas`, `vfx_session`, `session`, `save`, `meta_edit`), `crates/window`, `crates/app` (`session*`, `live_window`, `live_cmd`, `rewind`, `capture`, `gitcheckpoint`, `playtest*`, `net_*` runtime, `build_*`, `docs_cmd`, `board`, `scaffold`, `art_cmd`, `assets_cmd`), `crates/net` (sessao, DHT, NAT, TURN server/client ops, transport), `crates/audio`, `crates/juice` (exceto `vfx_io`/`lib`), `crates/registry`, `crates/schema`, `crates/events`, `xtask` (exceto `arch_deps.rs`).
- `cargo xtask arch-check`, `token-budget`, `perf-budget` nao foram rodados; R1/R2/R4/R16 herdados do que o `arch-check` declara no `QA_REPORT.md`/`docs/estado.md` mais contagem propria de linhas.
- Docs contraditorios/desatualizados: `docs/estado.md` e `QA_REPORT.md` descrevem `eng/ui-tecno-medieval` (`b0c95f0`), enquanto a arvore esta em `fix/bugs-codebase-2026-12-30` (`cea9524`, 2 commits do agente principal); o handoff nao registra a branch de correcao nem os bugs em andamento. Se o agente principal commitar mais durante a leitura, os numeros de linha podem deslocar (o diff `da55083..cea9524` so toca `crates/app/src/record_gif.rs`).
- `tools/` (scripts) e `kits/` nao foram auditados linha a linha; `luau-analyze` vendorizado nao foi executado.
