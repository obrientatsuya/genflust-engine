# Fase 3 — Bomberman jogável e verificável

Status: concluída em 2026-12-14. Jogo de referência em `examples/bomberman`,
criado e corrigido pelo CLI. Aceite registrado em `docs/evidencias.md` e #166.

## O que entrou

| Task | Entrega |
|---|---|
| ENG-03-01 | controlador único por entidade (`controllers/<module>.luau`), callbacks opcionais, estado persistente em `ent.get/set`, `unload` idempotente |
| ENG-03-02 | `msg.send` com envelope, fila de próximo tick, limite 4096, payload escalar ≤16 campos, destino revalidado |
| ENG-03-03 | `evt.emit` com interesses da cena, entrega ordenada no tick seguinte, limpeza por cena/controlador, trilha `message`/`event` no log |
| ENG-03-04 | `ent.attach/detach`, socket nomeado, ciclo E017, socket E018, posição preservada por padrão, política `detach/destroy` |
| ENG-03-05 | `scene.load`, validação em mundo separado, troca na barreira, handles antigos invalidados, `scene.set/get` de sessão |
| ENG-03-06 | crate `physics`: integração em lote, gravidade opcional, AABB, sólidos, sweep e contatos |
| ENG-03-07 | presets `player enemy npc wall brick bomb explosion powerup exit static speaker empty relay` |
| ENG-03-08 | bombas, explosão em cruz, blocos, inimigos, power-ups, morte/reinício sem vazamento |
| ENG-03-09 | `engine test --expect` declarativo + cenários `tests/*.luau` isolados por projeto |
| ENG-03-10 | `engine cycle` (check → run → asserts → `cycle: ok`) |
| ENG-03-11 | `engine new <nome>`, `llms.txt`, AGENTS do jogo, `ART_TODO.md` |
| ENG-03-12 | roteiro e ensaio abaixo |

## Roteiro reproduzível (Bomberman)

```bash
cd examples/bomberman
../../target/debug/engine.exe check
../../target/debug/engine.exe run --frames 200
../../target/debug/engine.exe test
../../target/debug/engine.exe cycle
../../target/debug/engine.exe screenshot --frames 30 --seed 42 --out out/fase3.png
../../target/debug/engine.exe replay out/plain20.toon
../../target/debug/engine.exe replay out/bomb20.toon
```

Resultado observado:

```text
missing_assets[3]{name}:
  enemy_idle
  exit
  player_idle
check: ok
test: ok
cycle: ok
replay[1]{frames,hash}:
  20,ecbc9ae4b6c813a1
replay[1]{frames,hash}:
  20,8b3a1d5dbb50a121
```

`inputs.toon` vazio e com bomba no frame 0 produzem hashes diferentes:
colocar bomba muda a simulação e o replay é reprodutível (mesmo arquivo = hash).

Cenários executados por `engine test`:

- `tests/movement.luau` — input move o jogador no grid e `Transform` acompanha.
- `tests/bomb.luau` — bomba ocupa a célula, tem timer determinístico e não fica órfã.
- `tests/collect.luau` — power-up aumenta alcance por mensagem e some sem órfão.
- `tests/explosion.luau` — cruz destrói bloco, mata inimigo, para na parede e encadeia bomba.
- `tests/scene.luau` — `scene.load` remonta o mundo, invalida handles antigos,
  recria exatamente um coordenador e executa `unload` da cena anterior.

Testes Rust em `crates/app/tests/fase3.rs` cobrem bomba/detonação, morte e
reinício, determinismo com observação ligada/desligada e replay por input.
`crates/ecs/tests/relations.rs` cobre attach/detach/socket/ciclo/política.
`crates/physics` cobre sweep e integração.

## Projeto limpo

```text
engine new demo
engine new demo        # E121, não sobrescreve
cd demo && engine cycle
# cycle: ok
```

## Limitações declaradas

- Arte final dispensada pelo dono (2026-12-14): placeholders caixa+rótulo são o visual aceito do MVP; não bloqueia a fase.
- Um controlador por entidade (MVP); múltiplos seguem fora do escopo.
- A cena declara atores; o controlador `game` monta o grid do nível. Streaming
  de cenas e empilhamento continuam fora do MVP.
- `scene.set/get` cobre estado de sessão escalar. Snapshot schema 1 inclui filas
  em voo por key, RNG, tick, cena e relações; mensagem para entidade sem key
  retorna `E041`, e estado transitório de controlador deve ir para `ent.get/set`
  para sobreviver ao rollback.
- CI Linux/janela segue adiado nesta rodada; arte final foi dispensada pelo dono.
- Sem áudio obrigatório, sprites finais, editor de níveis ou networking.

## Correções da auditoria independente (2026-12-14)

- Cena agora preserva **todas** as tags (spawn_with_tags), não só a primeira; teste em core/src/scene_tests.rs.
- engine cycle sem 	ests/ roda o projeto por N frames (smoke) e falha se update/load quebrar; teste em pp/tests/fase3_tools.rs.
- Preset inválido inclui a key da entidade no E033, além do arquivo; teste de cena cobre o nome.
- Troca de cena executa unload com handle ainda válido antes de limpar o mundo; remoção de entidade descarrega controlador antes da barreira; scene_changed é publicado. 	ests/scene.luau e 	ests/bomb.luau verificam via scene.get.
- Mensagem para entidade viva sem controlador gera message_dropped com eason=no_controller; teste em pp/tests/fase3.rs.
- Corrigidos na revisão: on_event recebia a assinatura errada (não entregava nome/payload), paredes não tinham gx/gy (explosão atravessava), spawn de jogador coincidia com pilar e bomba era desenhada na cor do fundo. Cobertos por 	ests/explosion.luau e pelo teste de replay.
- Testes novos: core/tests/game_bus.rs (fila/overflow/payload), pp/tests/fase3_tools.rs (cycle/test/new) e cenário de explosão em cruz com bloco, inimigo, parede e encadeamento.

## Fechamento da auditoria (buffers/movimento)

- physics::Physics mantém entities/solids entre ticks; o pp reutiliza a instância no system. Teste workspace_is_reused_across_ticks confirma capacidade estável após 100 passos.
- Jogador e inimigos agora definem Velocity e deixam o physics::step mover/colidir; o grid só confirma gx/gy quando o corpo chega à célula. Teste movement_uses_physics_step prova o deslocamento de 14 px no tick.
- Contato por frame (contact_is_observable_per_frame) e permutação de armazenamento (storage_permutation_does_not_change_result) cobertos.
- Escopo/reentrância/limpeza de eventos e falha de scene.load cobertos por pp/tests/fase3_events.rs; coleta→evento derivado coberto por collection_is_traced_before_the_derived_event.

## Q16.16, snapshot completo e escopo MVP (2026-12-14)

- Extraído crates/math (Fixed Q16.16, CORDIC, serde por f64 canônico) e reexportado como core::Fixed. Transform, Velocity, Collider, sockets/relações, cena, snapshot e física usam Fixed; entradas Luau/TOML convertem na borda.
- Snapshot schema 1 completo: entidades/tags/transform/sprite/velocity/collider/controlador/props, relação (pai+offset+política), sessão, filas de mensagens/eventos (referências por key), frame, frame_hash, cena e RNG. Project::snapshot/restore, save_snapshot/restore_file e engine snapshot save|restore. Validação antes de trocar estado; E041 para key ausente, E042/E043 para schema/inconsistência.
- Rollback testado: fila em voo entregue uma vez, RNG/tick/cena/sessão restaurados, dois restores do mesmo arquivo convergem.
- Escopo MVP: Slot.controller é Option (troca substitui, nunca empilha) e scene.load substitui a cena (sem streaming/empilhamento); teste one_controller_per_entity_replaces_not_stacks.
- CI Linux e arte final seguem explicitamente fora desta rodada (decisão do dono).
