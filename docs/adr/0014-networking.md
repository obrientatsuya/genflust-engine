# ADR 0014 — Networking (fase 11)

**Status:** superseded pelo ADR 0017 (fase 12, 2026-12-20): networking virou feature/plugin opcional; registro historico abaixo. Estudo concluído em 2026-12-19; **sem networking de gameplay no v1**
(ENG-11-06). **Fontes:** §3.5, §13.2; `docs/pesquisas/11-06-networking.md`.

## Contexto

Não há multiplayer nos exemplos/kits; sessão local/MCP é loopback/stdio de
ferramentas. Medição no Bomberman (release, seed 42): snapshot 22.853 bytes
(~1.339 KiB/s se replicado inteiro a 60 Hz), rollback de 4 ticks 3,886 ms vs
tick 0,176 ms, janela de 8 frames ≈ 183 KB. O teste de rollback no Bomberman
divergiu (`rollback_hash_equal=false`): estado mutável em controladores/VM Luau
não está no snapshot atual (só mundo/props/RNG/filas), embora um projeto com
estado persistente escalar via `ent.get/set` tenha rollback determinístico.
Lockstep depende de input mais lento e confiança nos peers; replicação paga
banda/servidor e exige autoridade/anti-cheat.

## Decisão

- Manter networking fora do core/sandbox v1; não adicionar transporte, sockets
  ou protocolo de sincronização nem prometer suporte.
- Abrir fase futura só com decisão explícita de produto: caso real co-op ou
  competitivo, modelo de autoridade/confiança, protocolo versionado/reconnect,
  snapshot/rollback completo (incluindo estado de VM ou regra validada) e
  critérios de latência/banda/testes em Linux+Windows.

## Consequências

Determinismo e superfície mínima preservados; ferramentas remotas continuam
locais (`Session`/MCP stdio), sem confusão com rede de jogo.
