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

O runtime aloca TURN opcional (se `--turn`), anuncia o slot de cada jogador no
DHT (registro assinado Ed25519 com credenciais ICE `ufrag`/`pwd` e
`relay_addr` TURN opcional), resolve os demais slots, executa ICE full/mesh
(papéis, MESSAGE-INTEGRITY, checklist/timers/retries, nominação) no mesmo
socket UDP e então monta a sessão. Se o ICE direto não fechar par e houver
`--turn`, o runtime cria permissões/channels TURN e transporta a sessão via
ChannelData; com `--relay`, usa o relay UDP explícito; sem nenhum dos dois,
ausência de rota → `E190` (nunca fallback silencioso). Saída TOON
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
| `net_nat` | STUN, ICE full/mesh, TURN client/server (Allocate/Refresh/Permission/Channel/Data), hole punching e fallback relay | `net::stun`/`stun_ice`/`ice*`/`nat`/`turn_*` |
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

## DHT assinado, ICE full/mesh e TURN/relay

- Registros de sala (`RoomRecord`) incluem credenciais ICE
  (`ice_ufrag`/`ice_pwd`), `relay_addr` TURN opcional, pubkey Ed25519 (32B) e
  assinatura (64B) sobre domínio+room+addr+player+ttl+pubkey+credenciais+relay;
  `DhtNode::announce_full`/`resolve_record` transportam isso e `Store`/`Value`
  rejeitam assinatura inválida/adulterada (inclusive `relay_addr`) sem
  armazenar.
- ICE full agent (`net::ice`, `ice_types`, `ice_ops`, `ice_handle`):
  papéis `Controlling`/`Controlled` com tie-breaker, credenciais curtas
  aleatórias (getrandom) ou determinísticas em teste, STUN Binding
  request/success/error com USERNAME, PRIORITY, ICE-CONTROLLING/ICE-CONTROLLED,
  USE-CANDIDATE, XOR-MAPPED-ADDRESS e MESSAGE-INTEGRITY HMAC-SHA1 (senha curta
  do peer; resposta com senha local).
- Checklist de pares ordenada por prioridade ICE (Host > PeerReflexive >
  ServerReflexive > Relay), timers de 50 ms, retries limitados, criação de
  candidato peer-reflexive na chegada de check válido, nominação regular
  (controlling envia USE-CANDIDATE após par `Succeeded`; controlled seleciona
  ao receber USE-CANDIDATE e responde).
- Mesh multi-peer (`net::connect_mesh`): vários `IceAgent` no mesmo socket UDP,
  despacho de Binding request/success/error por credenciais/txid, checks
  simultâneos e fallback por peer; runtime cobre 2+ peers (teste 3 peers DHT+ICE).
- TURN (`net::turn_wire`/`turn_server`/`turn_client`, RFC 5766 subset UDP):
  Allocate com REQUESTED-TRANSPORT UDP, challenge 401 + REALM/NONCE e
  autenticação long-term (chave MD5 + MESSAGE-INTEGRITY HMAC-SHA1), Refresh
  (lifetime 0 libera), CreatePermission, ChannelBind, ChannelData, Send/Data
  Indication, XOR-RELAYED/MAPPED/PEER; servidor valida usuário/realm/nonce/
  assinatura e só encaminha para peers com permissão. Runtime aloca TURN antes
  do anúncio DHT, publica `relay_addr`, cria permissões/channels dos peers e
  usa `UdpTransport::from_socket_turn` (ChannelData) no fallback; Refresh é
  chamado no poll do transporte quando perto de expirar.
- Relay UDP próprio (`RelayServer` + `UdpTransport::from_socket_relay`)
  permanece como alternativa explícita `--relay`.
- RTP/RTCP subset (`net::rtp`/`net::rtcp`): RTP com header fixo V=2
  (marker/PT/seq/timestamp/SSRC/CSRC/padding, sem extensões de header), RTCP
  SR/RR/BYE/APP em compound com padding e report blocks (fraction/cumulative
  lost, highest seq, jitter, LSR/DLSR), e mux RFC 5761 (`is_rtcp`/`demux`,
  RTP PT 64..95 rejeitado por colidir com RTCP). Testado roundtrip RTP+RTCP
  sobre ChannelData TURN; não inclui stack de mídia completa (codecs/jitter
  buffer/playout/SRTP/SDES/XR).
- Testes: NAT restrito simulado por sockets/proxy (`PacketSocket`) com
  handshake ICE completo; mesh 3 peers simultâneo; TURN long-term auth/wrong
  password, permission/channel/ChannelData/Data Indication/Refresh; transporte
  UDP sobre TURN; DHT `relay_addr` assinado; runtime e CLI de 2 processos com
  fallback TURN e 3 peers via DHT/ICE.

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

ICE/TURN cobrem o control-plane e data path 1:1 e mesh de peers (jogo
datagrama), com credenciais curtas/MESSAGE-INTEGRITY HMAC-SHA1, checklist,
nominação regular, peer-reflexive e TURN UDP com long-term auth subset. RTP/RTCP
→ subset de codec/mux para mídia opcional sobre o mesmo data path (RTP V=2 com
CSRC/padding, RTCP SR/RR/BYE/APP compound, RFC 5761); não há stack completa de
mídia (codecs/jitter buffer/playout/SRTP/SDES/XR). Não há ICE-TCP,
MESSAGE-INTEGRITY-SHA256/FINGERPRINT, TURN sobre TCP/TLS, relay IPv6
(XOR-ADDRESS IPv4), banco multi-usuário/rotação de nonce no servidor TURN nem
TURN para múltiplos realms. Smoke WAN real (NAT simétrico/internet) continua
manual. Não há anti-cheat prometido (confiança P2P). Matchmaking público
automático/`pixm://` e integração de teclado na janela ficam para evolução
própria; `engine net` é headless e o exemplo `net_duel` serve de base.
