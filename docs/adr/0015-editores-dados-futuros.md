# ADR 0015 — Editores adicionais de dados (fase 11)

**Status:** estudo concluído em 2026-12-19; **fora do v1** (ENG-11-07).
**Fontes:** §6.3, §9, §13.2; `docs/pesquisas/11-07-editores-dados.md`.

## Contexto

Não há demanda observada além de um exemplo de mapa; diálogo/state machine são
controladores Luau pequenos (dialog 31 linhas) sem TOML de conteúdo. O
protótipo mostrou que tilemap já tem `TileMapSession` + `assets::TileMap` +
validador compartilhado (menor custo: só expor via `EditorTool`/CLI); diálogo e
state machine precisariam de schema próprio (R14), runtime/validação e editor.

## Decisão

- Manter editores adicionais fora do v1; nenhum comando/editores novos.
- Se houver demanda real: **(1)** tilemap primeiro, usando o contrato
  `api::EditorTool`/`EditorToolHost` e `TileMapSession` sem schema novo;
  **(2)** diálogo/state machine somente após schema textual único em `schema`,
  validação compartilhada e aprovação de escopo específica.
- Fora: mundo multi-camada/WFC, linguagem visual obrigatória, segundo cadastro
  de dados; extensões devem ser plugins/`EditorTool`.

## Consequências

TOML/CLI continuam fonte de verdade; nenhuma API nova ou editor de produção
adicionado.
