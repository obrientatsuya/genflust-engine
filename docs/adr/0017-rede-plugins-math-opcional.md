# ADR 0017 — Netcode modular, plugins nativos e matemática opcional (fase 12)

**Status:** aceito/implementado em 2026-12-20 (ENG-12 / P12-01..14).
**Substitui:** ADR 0014 (networking fora do v1). **Relaciona:** ADRs 0005, 0006,
0008, 0010, 0012, 0013, 0015, 0016; `ENGINE_VISION2.md` §3.5/§3.6/§13.2.

## Contexto

O dono autorizou fechar a v1 incluindo networking/rollback e, a partir da v1.1
e builds com plugins, removeu o teto rígido de 5 MB. O repositório `pixm-net`
(autoria do mesmo dono, sem bloqueio de licença) tinha peças aproveitáveis
(UDP não-bloqueante, ACK seletivo/retry, buffer circular de snapshots, predição,
`RollbackSession`), mas lacunas reais: DHT era stub, NAT/ICE/STUN ausente,
`SimWorld::deserialize` restaurava só tick/RNG, sessão sem failover/resync e
checksum parcial. No genflust, o snapshot não cobria tabelas `self` dos
controladores Luau, o input era global/por frame e a matemática era fixa em
Q16.16 (`i32`).

## Decisões

1. **Netcode opcional na v1** atrás da feature Cargo `net` (default off). O
   crate `crates/net` porta/adapta as peças genéricas do Pixm sem depender de
   Godot/`hecs`/`tokio`/`libp2p`:
   - protocolo binário versionado (`PROTOCOL_VERSION = 1`, limite de pacote,
     handshake com sala/seed/código/assets/backend math);
   - transporte UDP + header 7 bytes + ACK seletivo + retry reliable limitado;
   - rollback genérico (`RollbackState`/`RollbackSession`) com snapshot no
     início do tick, predição que repete `held` sem re-disparar bordas,
     re-predição após correção e erro explícito de horizonte;
   - DHT Kademlia-lite real sobre UDP (PING/PONG/STORE/FIND_VALUE/FIND_NODE/
     NODES/REVOKE, TTL, tabela limitada por XOR, bootstrap configurável);
   - NAT/ICE/TURN: STUN Binding/XOR-MAPPED-ADDRESS, ICE full agent (pap?is
  controlling/controlled, credenciais ufrag/pwd assinadas no DHT,
  MESSAGE-INTEGRITY HMAC-SHA1, checklist/timers/retries, peer-reflexive,
  USE-CANDIDATE/nomina??o regular), mesh multi-peer no mesmo socket, fallback
  relay UDP expl?cito e TURN UDP subset (Allocate/Refresh/CreatePermission/
  ChannelBind/ChannelData/Send-Data Indication com long-term auth);
  `relay_addr` TURN no registro DHT assinado;
   - RTP/RTCP subset: RTP V=2 fixo com CSRC/padding, RTCP SR/RR/BYE/APP em
     compound com report blocks e padding, mux RFC 5761 (`is_rtcp`/`demux`)
     sobre o mesmo datagrama ICE/TURN; sem stack completa de m?dia
     (codecs/jitter buffer/playout/SRTP/SDES/XR).
   - sessão P2P: eleição determinística coordenador/shadow, heartbeat,
     takeover token, checksum de tick assentado via histórico integral,
     `StateSnapshot` chunked validado e resync.
2. **Gaps do Pixm resolvidos no adapter genflust**: o `SimWorld`/Godot não é
   portado; `ProjectSim` implementa o rollback sobre `ProjectSnapshot` v2
   completo. O checksum usa `Project::state_hash` (mundo, props, controladores,
   filas, input, RNG, cena, juice). O demo Godot upstream não faz parte do
   runtime; eventual retroporte fica fora desta entrega.
3. **Snapshot schema 2**: inclui estado serializável dos controladores (`self`:
   bool/int/float/string/tabelas ordenadas; função/userdata/thread/ciclo/NaN =
   `E180`), input completo por jogador, backend math e filas; restore valida e
   reinstala controladores **sem** chamar `new`/`load`/`unload`; snapshots v1
   continuam aceitos (migração recria como antes). `E181` = estado ausente.
4. **Input por jogador/tick**: `InputState` indexa jogadores (0 = local/legado);
   `input.down/pressed/released/axis(..., player?)` mantém compatibilidade;
   frames staged/per-player alimentam rollback/rede; snapshot captura
   down/pressed/released/pendências/staged.
5. **Matemática opcional**: Q16.16 (`i32`) permanece default; backend Q32.32
   (`i64`, `I32F32`-like) é feature/plugin `math-q32` com constantes CORDIC,
   roundtrip serde e `TICK_DT` próprios. Snapshot e handshake registram o
   backend; mistura é rejeitada (`E047`/`E194`). Sem math por trait no hot path.
6. **Plugins nativos oficiais** (Rust estático, sem dylib): catálogo fonte única
   em `crates/registry/src/native.rs`; rede é decomposta em plugins
   `net_udp`, `net_rollback`, `net_dht`, `net_nat`, `net_session`; `math_q32` é
   plugin nativo; capacidades opcionais existentes ganham descritores. Host
   valida grafo/requires/feature/available (`E025/E194/E195/E196`), CLI
   `engine plugin list|info|add|rm` mostra/gerencia nativos e Luau; plugins Luau
   continuam conteúdo/ferramentas. `require` de feature ausente nunca cai em
   silêncio.
7. **Orçamento**: feature `net`/plugins não têm teto rígido de 5 MB; binário
   default sem plugins continua mínimo por meta aspiracional e é medido em
   `docs/medicoes.md`. API Luau nova: apenas `player` opcional em
   `input.*` (contagem de funções segue 50/60).

## Limites e confiança

- P2P sem anti-cheat prometido: peers confiam na simulação/checksum; o modelo de
  autoridade é coordenador/shadow para resync/arbitragem, não segurança contra
  peer malicioso.
- DHT/NAT/ICE/TURN t?m testes locais determin?sticos/loopback (bootstrap
  local, STUN fake, NAT simulado via proxy sockets, TURN server local, mesh 3
  peers); smoke WAN real (NAT sim?trico, internet) ? manual e n?o ? gate de CI.
  ICE/TURN cobrem o data path do jogo (datagrama); RTP/RTCP ? subset de
  codec/mux para m?dia opcional, sem stack completa de m?dia, ICE-TCP,
  MESSAGE-INTEGRITY-SHA256/FINGERPRINT, TURN-TCP/TLS, relay IPv6 ou banco
  multi-usu?rio/rota??o de nonce no servidor TURN.
- `engine net` é headless e sem integração de teclado/janela; o exemplo
  `examples/net_duel` é 100% Luau/TOML e os testes de integração usam
  `--features net`.

## Consequências

Networking deixa de ser promessa futura e vira capacidade modular opt-in,
testada em loopback no CI Ubuntu+Windows; o build default permanece sem
dependências de rede e determinístico. Lacunas de snapshot/input/math que
afetavam rollback estão fechadas no núcleo e cobertas por testes.
