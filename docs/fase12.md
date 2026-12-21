# Fase 12 — Netcode modular, plugins nativos e matemática opcional

**Status:** implementada em 2026-12-20 (P12-00..14; ADR 0017 supersede ADR
0014). Feature opcional `net` e backend `math-q32`; build default permanece sem
dependências/deps de rede. Fonte de verdade de escopo continua
`ENGINE_VISION2.md`, complementada pelo ADR 0017.

## Entregas por task

| Task | Entrega | Evidência |
|---|---|---|
| P12-00 | Branch `eng/fase-12` a partir da fase 11; PR/merge remoto é operação de repositório (pendente de push/PR) | `git log --oneline` |
| P12-01 | ADR 0017 (netcode na v1, plugins nativos, math opt-in, sem teto rígido 5 MB, proveniência Pixm/autoria do dono) e docs `docs/rede.md` | `docs/adr/0017-rede-plugins-math-opcional.md` |
| P12-02 | Catálogo/host de plugins nativos (`registry::native`), validação de grafo/requires/feature, CLI `plugin list/info/add/rm` nativos + Luau; `crates/net` registrado no workspace/arch-check | `crates/registry/src/native.rs`, `crates/app/src/plugins_native.rs`, `plugincmd_native.rs`; teste nativo em `cargo test -p app --lib --features net` |
| P12-03 | Snapshot schema 2: `controller_states` (tabelas `self` aninhadas/ordenadas), restore sem `new/load/unload`, `E180/E181`, v1 compatível; `state_hash` cobre tudo | `crates/script/src/{state,state_codec,controller_state}.rs`, `crates/app/src/snapshot.rs`; `phase12_state` 4/4; Bomberman `rollback_hash_equal=true` |
| P12-04 | `InputState` por jogador/tick (staged/full snapshot/recording multi-player), `input.down/pressed/released/axis(..., player?)` opcional, `queue_input_for`, `tick_with_inputs`; replay legado preservado | `crates/input/src/{lib,frame,player}.rs`, `phase12_state::per_player_input...` e `input` 7/7 |
| P12-05a/b | Feature `q32` no `math` (Q32.32 i64, CORDIC/consts próprios, sqrt/roundtrip), feature app `math-q32`, snapshot/handshake registram backend e rejeitam mistura (`E047`/`E194`); CommandBuffer/spatial generalizados para `Raw` | `crates/math/src/{lib,consts}.rs`, `crates/math/tests/backends.rs`, `phase12_math` (Q16/Q32 + net/Q32) |
| P12-06 | Crate `net`: protocolo binário versionado/bounds-checked, transporte UDP 7B+ACK seletivo/retry/limites, contrato `DatagramTransport` (4 métodos)+fake/loopback; `net_udp` plugin | `crates/net/src/{wire,wire_codec,ack,transport}.rs`, `net` testes (3 unit + 8 integração) |
| P12-07 | Rollback genérico (`RollbackState` 5 métodos, buffer circular, predição held sem bordas, re-predição/correção, horizonte explícito) + adapter `ProjectSim` sobre snapshot v2; `net_rollback` plugin; integração UDP real com 2 `Project`s | `crates/net/src/{rollback,rollback_types,player_frame}.rs`, `crates/app/src/net_adapter.rs`; `phase12_net::two_projects...` |
| P12-08 | DHT Kademlia-lite real sobre UDP (XOR/bucket limitado, STORE/FIND_VALUE/FIND_NODE/NODES/REVOKE, TTL/limites, bootstrap configur?vel, erros estruturados) + registros assinados Ed25519 (pubkey+assinatura no wire; Store/Value rejeitam assinatura/adultera??o) + orquestra??o no NetRuntime/CLI (`--dht-bootstrap`); `net_dht` plugin | `crates/net/src/{dht,dht_codec,dht_base}.rs`, `net_p2p.rs`; testes `dht_rejects_invalid_signature...`, `p2p_dht_bootstrap...`, CLI DHT |
| P12-09 | ICE full/mesh + TURN/relay: pap?is controlling/controlled, credenciais ufrag/pwd assinadas no DHT, STUN Binding com USERNAME/PRIORITY/ICE-CONTROLLING/CONTROLLED/USE-CANDIDATE/MESSAGE-INTEGRITY HMAC-SHA1, checklist com prioridade/timers/retries, peer-reflexive, nomina??o regular, `connect_mesh` multi-peer no mesmo socket, fallback relay UDP expl?cito e TURN UDP subset (Allocate/Refresh/CreatePermission/ChannelBind/ChannelData/Send-Data Indication com long-term auth 401+REALM/NONCE+MD5+MI) com `relay_addr` assinado; RTP/RTCP subset (RTP V=2 header+CSRC+padding, RTCP SR/RR/BYE/APP compound, mux RFC 5761); `net_nat` plugin | `crates/net/src/{stun,stun_ice,ice,ice_types,ice_ops,ice_handle,ice_mesh,turn_wire,turn_server,turn_server_ops,turn_client,turn_client_ops,rtp,rtcp,rtcp_codec,nat,transport,transport_turn}.rs`, `crates/app/src/{net_p2p,net_p2p_discover,net_p2p_ice}.rs`; testes ICE direto/relay, NAT restrito em mem?ria, NAT simulado via sockets/proxy, mesh 3 peers, TURN auth/data/refresh, transporte UDP sobre TURN, RTP+RTCP sobre TURN |
| P12-10 | Sessão P2P: eleição/coordinator/shadow/token, heartbeat/timeout/takeover, checksum de tick assentado via histórico integral (`state_hash`), `StateSnapshot` chunked/validado/resync, rejeição de snapshot corrompido; `net_session` plugin | `crates/net/src/{session,session_config,session_snapshot,session_failover}.rs`; testes `session_resync...`, `session_failover...` |
| P12-11 | Runtime `NetRuntime` (UDP/relay/TURN+handshake+sess?o+Project no tick) e `bind_p2p` (TURN allocate opcional ? DHT com credenciais ICE/relay_addr ? STUN ? ICE mesh/checklist/nomina??o ? fallback TURN/relay); `engine net` headless com `--player/--players/--bind/--peer/--dht-bootstrap/--stun/--relay/--turn/--turn-user/--turn-pass/--room/--frames`; E190-E195 | `crates/app/src/{net_runtime,net_p2p,net_p2p_discover,net_p2p_ice,net_cli}.rs`; testes 2 processos manual/DHT/TURN, mesh 3 peers e fallback relay/TURN |
| P12-12 | Exemplo jogável `examples/net_duel` 100% Luau/TOML com controlador stateful snapshot-safe, input por jogador e cenário `tests/duel.luau`; limite explicitado: sem matchmaking automático/janela | `examples/net_duel/`; `engine check`/`engine test --frames 12` = ok |
| P12-13 | Cat?logo de plugins nativos + host real (`NativePluginHost`): registro com hooks, ativa??o topol?gica, desativa??o com prote??o de dependentes (E199), eventos de ciclo de vida, valida??o de L0 por ativo (E197) e `Project::active_native_plugins/active_native_l0`; capacidades existentes declaradas | `crates/app/src/{native_host,native_host_lifecycle,plugins,plugins_native}.rs`; testes de ciclo/L0/builtins |
| P12-14 | Docs/ADRs/medi??es/CI/gates; fixture golden regenerada; PRs remotos e CI Linux/Windows executados via GitHub Actions (ver `gh pr checks`) | `docs/`, `.github/workflows/ci.yml`, PRs das fases 10/11/12 |

## Decisões técnicas

- **Pixm**: portadas as ideias/estruturas de `transport/ack`, `rollback` e
  `session`, reescritas sem `hecs`/Godot/bitcode. O snapshot incompleto do
  `SimWorld` não é usado: `ProjectSim` cobre `ProjectSnapshot` v2. DHT/NAT/
  checksum/failover/resync que estavam em stub/TODO foram implementados no
  crate `net` (testes locais); o demo Godot do Pixm não é mantido aqui.
- **Sem teto rígido de 5 MB** para builds com plugins/net/math-q32 (≥ v1.1);
  tamanhos continuam medidos. Build default continua sem `net`/rede.
- **Backend math**: Q16.16 default preservado (goldens apenas mudaram pelo
  snapshot/input novos); Q32.32 exige build/feature `math-q32` em todos os peers
  e snapshot compatível. Sem float na simulação.
- **Confiança**: P2P sem anti-cheat prometido; coordenador/shadow arbitra
  resync. `engine net` é UDP direto com peers manuais; DHT/NAT têm smoke local
  (bootstrap/STUN/relay fake em loopback), smoke WAN real fica manual.

## Evidências executáveis

```bash
cargo test --workspace
cargo test -p net
cargo test -p app --features net --test phase12_net
cargo test -p math --features q32 --test backends
cargo test -p app --features math-q32 --test phase12_math
cargo test -p app --features net,math-q32 --test phase12_math --test phase12_net
cargo test -p app --test phase12_state
cargo test -p app --test phase11_network --release -- --ignored --nocapture
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p app --features net --all-targets -- -D warnings
cargo fmt --check
cargo xtask arch-check
cargo xtask token-budget
```

Resultados locais (Windows 11, Ryzen 5 5600GT, rustc 1.99.1, 2026-12-20):

- `cargo test -p net`: 8 unit + 14 integra??o (`phase12_net`) + 4
  integra??o (`phase12_turn`) + 1 integra??o (`phase12_rtcp`) verdes; `phase12_state` 4/4; `phase12_net` com
  feature net 10/10 (2 processos CLI manual, DHT, TURN e mesh 3 peers);
  `math --features q32` 1/1; `app --features net,math-q32` `phase12_math` 2/2
  + `phase12_net` 10/10.
- Bomberman rollback release: `snapshot_bytes=23128`,
  `rollback_4_ticks_ms=2.304` (vs tick 0.1921 ms), `rollback_hash_equal=true`;
  `controller_states` cobre `self` de bomb/enemy/player; antes era `false`.
- CLI manual (dois processos, 8 frames): ambos
  `frame_hash=e64d5c93f6cd3725`, `state_hash=b2f9a80f29d5f757`.
- `examples/net_duel`: `engine check` = ok; `engine test --frames 12` = ok.
- `cargo xtask arch-check`: ok (402 arquivos, 15 traits, 50 funções API, 0
  gerados excluídos).

## Limitações declaradas

- DHT/NAT/ICE/TURN t?m testes locais/loopback, NAT restrito em mem?ria e NAT simulado via sockets/proxy; n?o houve execu??o WAN real nem libp2p/BitTorrent mainnet (implementa??o pr?pria UDP/Kademlia-lite com assinatura Ed25519). ICE full cobre control-plane/data path 1:1 e mesh (pap?is, credenciais curtas, MESSAGE-INTEGRITY HMAC-SHA1, checklist/timers/retries, peer-reflexive, nomina??o regular) e TURN cobre UDP subset com long-term auth/Allocate/Refresh/Permission/Channel/ChannelData/Indications; RTP/RTCP subset implementado (RTP header fixo+CSRC+padding, RTCP SR/RR/BYE/APP compound, mux RFC 5761 sobre ICE/TURN), sem stack completa de m?dia (codecs/jitter/playout/SRTP/SDES/XR), ICE-TCP, MESSAGE-INTEGRITY-SHA256/FINGERPRINT, TURN-TCP/TLS, relay IPv6 ou multi-usu?rio/rota??o de nonce no TURN.
- `engine net` não troca dados de input de teclado da janela (headless); a
  biblioteca `NetRuntime`/`ProjectSim` já aceita input por jogador via
  `queue_input_for`.
- PRs #664/#665/#666 abertos no GitHub com CI Ubuntu/Windows/Fedora verde; fixture golden regenerada localmente (Windows) e conferida no CI.
- Sem anti-cheat/autoridade forte; confiança entre peers é explícita.
