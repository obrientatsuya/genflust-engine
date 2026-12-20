# ADR 0013 — Pilha e streaming de cenas (fase 11)

**Status:** estudo concluído em 2026-12-19; **adiado / fora do v1** (ENG-11-05).
**Fontes:** §3.7; `docs/pesquisas/11-05-cenas-stack.md`.

## Contexto

Os exemplos usam uma cena ativa; `scene.load` existe para transição/recarga. Os
casos de overlay pausado, streaming de região e cenas aditivas têm requisitos e
custos diferentes; referências entre cenas, mensagens e ownership de assets
precisam de regras explícitas. Protótipo test-only validou: overlay pausa base
e retoma no unload; identidade é `(scene, key)`; rota entre cenas é rejeitada
(`E311`); cena removida invalida ref (`E310`) e descarta fila com diagnóstico
(`E312`); sessão escalar persiste; transição incremental é determinística e
compartilha assets por refcount. Medição real: montar cena de 1000 entidades =
0,510 ms, snapshot 105.522 bytes; transição cena A→B com 1000 entidades usando
`Project` + `assets::Registry` real compartilhado = 6,215 ms, mesmo Arc/storage
de sprites (1 sprite/4.096 px sem recarga/dup), snapshot 129.860 bytes e
determinismo de frame_hash/state_hash confirmado.

## Decisão

- Manter **cena única ativa** e `scene.load` validado na barreira no v1.
- Não adicionar pilha/streaming/API de multi-cenas agora.
- Reabrir somente com projeto real que exija overlay/streaming, ADR próprio,
  regras de escopo/ownership acima, protótipo com replay/snapshot determinístico
  em Linux+Windows e orçamento de carga/memória.

## Consequências

Sem schema/TOML/snapshot novos; comportamento de troca de cena permanece o
contrato atual (`R8`, handles antigos invalidados).
