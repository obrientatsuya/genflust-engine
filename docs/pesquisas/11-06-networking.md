# ENG-11-06 — Networking (pesquisa)

**Escopo:** future/fora do v1; nenhum transporte, socket ou protocolo de jogo
adicionado ao core/sandbox.
**Decisão (ADR 0014):** manter sem networking de gameplay no v1; decisão de
produto necessária para abrir fase futura.
**Evidências:** `crates/app/tests/phase11_network.rs`; `docs/gaps`/código de
`Session`/`LocalServer` (loopback local de ferramentas, não rede de jogo).

## S01 — Modelo de jogo online

Separar casos:
- **co-op/competitivo local/online:** exige transporte, sincronização,
  reconciliação de input, desconexão/reconexão, autoridade/anti-cheat e testes
  multi-máquina; nada disso existe no escopo v1.
- **ferramentas remotas:** MCP/stdin, Live View e sessão local já usam
  loopback/stdio (`Session`/`LocalServer`) e não devem ser confundidos com
  networking de gameplay.
O jogo de referência (Bomberman) é single-player local; não há requisito de
multiplayer nos exemplos/kits. Não há promessa de rede em README/llms.

## S02 — Estado e determinismo (avaliação comparativa)

Medição release local (Bomberman, seed 42, snapshot schema 1, 2026-12-19):

```text
network_study game=bomberman snapshot_bytes=22853 full_state_60hz=1339.0 KiB/s
rollback_4_ticks_ms=3.886 rollback_hash_equal=false tick_ms=0.1758
input_event_est_bytes=24 rollback_memory_8frames~=182824 bytes
```

- **Lockstep:** tráfego só de inputs (~24 bytes por transição estimada), sem
  snapshot por frame; porém cada tick espera o input mais lento (latência =
  RTT/jitter), e peers podem enviar inputs arbitrários (confiança/validação
  ausente). Determinismo existe para estado de props/RNG/core; diverge com
  estado mutável em VM Luau (ver abaixo).
- **Rollback:** janela de 8 frames ≈ 183 KB de snapshots; restore + 4 ticks =
  3,886 ms (vs tick normal 0,176 ms), pico de CPU por input atrasado; prevê
  inputs e exige estado 100% snapshotável. O teste real no Bomberman deu
  `rollback_hash_equal=false`: o snapshot atual cobre mundo/props/RNG/filas, mas
  **não** tabelas `self` mutáveis de controladores Luau/locais de VM (gap já
  registrado em `docs/estado.md`). Rollback completo exige snapshot de VM ou
  disciplina estrita de estado escalar via `ent.get/set`, mais validação de
  inputs/confiança.
- **Replicação:** estado completo 22.853 bytes por snapshot → ~1.339 KiB/s a
  60 Hz se enviado integralmente (sem compressão); servidor autoritativo evita
  divergência e esconde estado, mas paga banda/CPU e exige protocolo de
  interesse/compressão e confiança no servidor.

## S03 — Critério para nova fase

Nenhuma task de implementação entra no v1 sem decisão explícita de produto.
Antes de abrir fase de networking: (1) jogo/caso real (co-op ou competitivo) e
modelo de autoridade/anti-cheat; (2) transporte e versionamento de protocolo,
handshake, reconnect e limites de fila; (3) snapshot/rollback determinístico
com estado VM coberto (ou regra de estado persistente validada por teste);
(4) suíte de replay/latência/caos em Linux+Windows, orçamento de CPU/banda e
fallback offline. Estimativa de esforço: fase própria com protocolo, testes de
rede e cliente/servidor; fora do runtime mínimo.
