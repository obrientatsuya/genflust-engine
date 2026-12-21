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

## CLI headless

### UDP direto/manual

```bash
# peer 0
engine net --player 0 --players 2 --bind 127.0.0.1:40000 \
  --peer 1=127.0.0.1:40001 --frames 30
# peer 1
engine net --player 1 --players 2 --bind 127.0.0.1:40001 \
  --peer 0=127.0.0.1:40000 --frames 30
```

### P2P com DHT + STUN/relay (sem `--peer`)

```bash
# ambos os peers; bootstrap DHT configurável (um nó DhtNode ou relay local)
engine net --player 0 --players 2 --bind 127.0.0.1:40000 \
  --dht-bootstrap 127.0.0.1:6881 [--stun host:3478] [--relay host:7000] \
  [--room <64 hex>] --frames 30
```

O runtime anuncia o slot de cada jogador no DHT (registro assinado Ed25519),
resolve os demais slots, executa ICE-lite/STUN/hole-punching simultâneo no
mesmo socket UDP e só então monta a sessão; se o punch não responder e houver
`--relay`, o transporte inteiro passa pelo relay UDP explicitamente. Sem
`--relay`, ausência de rota é `E190` (nunca fallback silencioso). Saída TOON
`net[1]{player,players,frames,frame_hash,state_hash,rollbacks}`; os peers devem
terminar com o mesmo `frame_hash`/`state_hash`. Handshake valida protocolo,
sala, seed, jogadores, hashes de código/assets e backend math (`E194`).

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
| `net_udp` | UDP não-bloqueante, header 7B, ACK seletivo/retry, relay link | `net::transport`/`ack` |
| `net_rollback` | buffer circular, predição, rollback/re-predição | `net::rollback` |
| `net_dht` | DHT Kademlia-lite (store/find/revoke/TTL) + assinatura Ed25519 | `net::dht` |
| `net_nat` | STUN, candidatos ICE-lite, hole punching, relay fallback | `net::stun`/`nat`/`ice` |
| `net_session` | eleição/shadow, heartbeat, takeover, checksum/resync | `net::session` |
| `math_q32` | backend Q32.32 opt-in | `math` (feature `q32`) |

Host nativo (`crates/app/src/native_host.rs` + `native_host_lifecycle.rs`):
registra plugins (builtins e hooks custom), ativa dependências em ordem
topológica, chama hooks `activate`/`deactivate`, protege dependentes ativos
(`E199`), registra eventos `Registered/Activated/Deactivated/Failed` e valida
L0 por plugin ativo (`E197`); `active_l0`/`Project::active_native_l0` só
expõem plugins ativos. Grafo/requires/feature usam `E025/E194/E195/E196/E198`.
Plugins Luau (`plugins/<nome>/plugin.toml`) continuam para conteúdo/ferramentas;
não carregam rede/sockets. Dylib nativa continua proibida; WASM segue adiado.

## DHT assinado e NAT/ICE-lite

- Registros de sala incluem `public_key` Ed25519 (32B) e `signature` (64B)
  sobre domínio+room+addr+player+ttl+pubkey; `DhtNode::announce` assina com a
  seed do nó e `Store`/`Value` rejeitam assinatura inválida/adulterada
  (`DhtError::Malformed`, contador `rejected_packets`), sem armazenar.
- `IceAgent` prioriza candidatos Host > ServerReflexive > Relay, monta pares
  ordenados por prioridade ICE, executa `punch_peers` simultâneo (responde
  PUNCH, casa PONG por endereço/token), seleciona par direto quando possível e
  cai para Relay explicitamente; relay UDP encaminha com prefixo do token de
  origem e `UdpTransport::from_socket_relay` fala relay para peers lógicos.
- Simulação de NAT restrito (teste): sem hole aberto o NAT descarta inbound;
  com probes simultâneos ambos abrem mapeamento e completam PUNCH/PONG.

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

DHT/NAT/relay têm testes locais/loopback (bootstrap local, STUN fake, NAT
restrito simulado, relay UDP, CLI com dois processos); smoke WAN real (NAT
simétrico/internet) é manual e não é gate de CI. ICE é um subset operacional
(candidatos/prioridade/pares/checks/nominação), sem MESH completo RFC 8445,
MESSAGE-INTEGRITY/TURN. Não há anti-cheat prometido (confiança P2P).
Matchmaking público automático/`pixm://` e integração de teclado na janela
ficam para evolução própria; `engine net` é headless e o exemplo `net_duel`
serve de base.
