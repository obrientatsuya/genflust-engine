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

## DHT assinado e ICE/relay

- Registros de sala incluem credenciais ICE (`ice_ufrag`/`ice_pwd`), pubkey
  Ed25519 (32B) e assinatura (64B) sobre dom?nio+room+addr+player+ttl+pubkey+
  credenciais; `DhtNode::announce_with_ice`/`resolve_record` transportam isso e
  `Store`/`Value` rejeitam assinatura inv?lida/adulterada sem armazenar.
- ICE (`net::ice`): pap?is `Controlling`/`Controlled` com tie-breaker,
  credenciais curtas aleat?rias (getrandom) ou determin?sticas em teste,
  STUN Binding request/success/error com USERNAME, PRIORITY,
  ICE-CONTROLLING/ICE-CONTROLLED, USE-CANDIDATE, XOR-MAPPED-ADDRESS e
  MESSAGE-INTEGRITY HMAC-SHA1 (senha curta do peer; resposta com senha local).
- Checklist de pares ordenada por prioridade ICE (Host > PeerReflexive >
  ServerReflexive > Relay), timers de 50 ms, retries limitados, cria??o de
  candidato peer-reflexive na chegada de check v?lido, nomina??o regular
  (controlling envia USE-CANDIDATE ap?s par `Succeeded`; controlled seleciona
  ao receber USE-CANDIDATE e responde) e fallback relay UDP expl?cito quando
  n?o h? par direto.
- Relay UDP: `RelayServer` registra token->endere?o, encaminha com prefixo do
  token de origem e `UdpTransport::from_socket_relay` transporta a sess?o por
  relay (usado quando o NAT sim?trico bloqueia o punch).
- Testes: NAT restrito simulado por sockets/proxy (`PacketSocket`) com
  handshake ICE completo (roles/creds/MI/checklist/nomina??o) atravessando o
  NAT; STUN/MI/atributos roundtrip e rejei??o de assinatura/tamper; relay
  roundtrip e fallback direto/relay do runtime.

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

ICE cobre o control-plane 1:1 (roles, credenciais curtas, MESSAGE-INTEGRITY,
checklist com timers/retries, peer-reflexive, nomina??o regular e relay UDP
fallback), testado com NAT simulado via proxy sockets; n?o ? MESH RFC 8445
multi-componente/RTCP, n?o usa MESSAGE-INTEGRITY-SHA256/FINGERPRINT e o relay ?
um protocolo UDP pr?prio (n?o um servidor TURN RFC 5766 completo com long-term
auth/ChannelData). Smoke WAN real (NAT sim?trico/internet) ? manual. N?o h?
anti-cheat prometido (confian?a P2P). Matchmaking p?blico autom?tico/`pixm://`
e integra??o de teclado na janela ficam para evolu??o pr?pria; `engine net` ?
headless e o exemplo `net_duel` serve de base.
