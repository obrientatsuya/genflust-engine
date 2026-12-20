# ADR 0012 — Múltiplos controladores independentes (fase 11)

**Status:** estudo concluído em 2026-12-19; **adiado / fora do v1** (ENG-11-04).
**Fontes:** §3.8, §13.2; `docs/pesquisas/11-04-controladores.md`.

## Contexto

O núcleo tem um controlador por entidade (`[entities.controller]`); os quatro
controladores do kit gameplay (119 linhas) são separados e podem ser compostos
internamente em um módulo com ordem explícita, sem API nova. Suportar vários
controladores tocaria ~32 arquivos entre core/ecs/script/editor/schema e exigiria
regras de prioridade, ownership de escrita, snapshot e migração.

## Decisão

- Manter **1 controlador por entidade** no v1; composição interna é a solução
  simples para o cenário real.
- Regras propostas (verificadas em protótipo test-only, não implementadas):
  identidade de controlador, fase `Input/Update/Late`, prioridade e desempate
  por nome; escrita em propriedade compartilhada exige ownership declarado;
  conflito é erro antes do load (`E300`), escrita sem ownership é erro (`E301`),
  nunca last-writer; mensagens entre controladores são enfileiradas (limite 64,
  `E304`; remetente/nome inválidos `E305`) e entregues em ordem FIFO no início
  do próximo tick, sem reentrância; destino removido gera diagnóstico `E312`;
  unload inverso continua após falha (`E302`); reload compatível preserva
  estado/fila e mudança de schema exige reinício (`E303`).
- Qualquer proposta futura deve ser aditiva e preservar projetos existentes.

## Consequências

Nenhuma API/schema/snapshot alterado; regras ficam documentadas para eventual
proposta futura com cenário real de lifecycle independente.
