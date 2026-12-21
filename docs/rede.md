# Rede e plugins nativos (fase 12 / v1.1)

Guia curto da capacidade **opcional** de netcode/rollback (feature `net`),
plugins nativos oficiais e backend matemático opcional (`math-q32`). Decisões:
[ADR 0017](adr/0017-rede-plugins-math-opcional.md).

## Ativar

```bash
cargo build -p app --features net --bin engine
cargo test -p app --features net --test phase12_net
cargo test -p math --features q32 --test backends
cargo test -p app --features net,math-q32 --test phase12_math --test phase12_net
```

No projeto, `engine.toml` pode declarar `features = ["net"]` (ou `["math-q32"]`).
Sem a feature, `engine net` responde `E195` com correção de build; não há
fallback silencioso.

## CLI headless (UDP direto/manual)

Em dois terminais, no mesmo projeto (mesmo seed; ids 0 e 1):

```bash
# peer 0
engine net --player 0 --players 2 --bind 127.0.0.1:40000 \
  --peer 1=127.0.0.1:40001 --frames 30
# peer 1
engine net --player 1 --players 2 --bind 127.0.0.1:40001 \
  --peer 0=127.0.0.1:40000 --frames 30
```

Saída TOON `net[1]{player,players,frames,frame_hash,state_hash,rollbacks}`;
os dois peers devem terminar com o mesmo `frame_hash`/`state_hash`. Handshake
valida versão do protocolo, sala, seed, jogadores, hashes de código/assets e
backend math; divergência = `E194`.

Exemplo jogável em `examples/net_duel` (100% Luau/TOML; controlador com estado
`self` snapshot-safe, input por jogador, sem estado mutável de topo/closure):

```bash
cd examples/net_duel && ../../target/debug/engine check && \
  ../../target/debug/engine test --frames 12
```

## Plugin stack (Rust estático oficial)

Catálogo único: `crates/registry/src/native.rs`; status/CLI: `engine plugin
list|info|add|rm`. Nativos de rede (feature `net`):

| Plugin | Responsabilidade | Módulo |
|---|---|---|
| `net_udp` | UDP não-bloqueante, header 7B, ACK seletivo/retry, limites | `net::transport`/`ack` |
| `net_rollback` | buffer circular, predição, rollback/re-predição | `net::rollback` |
| `net_dht` | DHT Kademlia-lite real (store/find/revoke/TTL) | `net::dht` |
| `net_nat` | STUN, hole punching por token, relay fallback | `net::stun`/`nat` |
| `net_session` | eleição/shadow, heartbeat, takeover, checksum/resync | `net::session` |
| `math_q32` | backend Q32.32 opt-in | `math` (feature `q32`) |

Grafo/requires são validados antes de rodar; opcional ausente/indisponível gera
`E025/E194/E195/E196`. Plugins Luau (`plugins/<nome>/plugin.toml`) continuam
para conteúdo e ferramentas; não carregam rede/sockets. Dylib nativa continua
proibida; WASM segue adiado.

## Snapshot, input e matemática

- Snapshot schema 2 inclui `controller_states` (estado `self` dos
  controladores), `input_snapshot` (todos os jogadores, incluindo
  pressed/released/pendências) e `math_backend`. Restore de controlador não
  reexecuta `new`/`load`/`unload`; valor não serializável = `E180`, ausente =
  `E181`, backend divergente = `E047`. Snapshot v1 continua legível.
- `input.down/pressed/released/axis(nome, player?)`: jogador 0 é o padrão
  compatível; `input.queue` continua local/legado. `Project` tem
  `queue_input_for`, `tick_with_inputs` e `ProjectSim` para rede/rollback.
- `features = ["math-q32"]`: backend Q32.32 (`i64`, 32 bits fracionários);
  default Q16.16 inalterado. Peers/snapshots precisam do mesmo backend.

## Limites conhecidos

DHT/NAT são plugins/API com testes locais (bootstrap local, STUN fake, relay
UDP, hole punch em loopback); smoke WAN/NAT real é manual. Não há anti-cheat
prometido (confiança P2P). Matchmaking público automático/`pixm://` e
integração de teclado na janela ficam para evolução própria; `engine net`
trabalha com `--peer` manual e o exemplo `net_duel` serve de base.
