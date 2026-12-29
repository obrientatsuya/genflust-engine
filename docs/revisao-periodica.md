# Revisão periódica de API, orçamento e manutenção (ENG-10-08-S04)

Ritmo: a cada release minor ou a cada 3 meses (o que vier primeiro). Registrar
o resultado nesta página; não alterar contratos durante a revisão sem issue.

## Checklist

1. **API pública (R16):** `SchemaRegistry::builtin().function_count()` contra o
   teto de 60; revisar funções sem uso/documentação, aliases e sinônimos. Estado
   da fase 10: **50/60** funções; sem API Luau nova na fase 10 (empacotamento,
   `.pak`, SIMD e release são CLI/Rust).
2. **Orçamento de tokens:** `cargo xtask token-budget` (L0 <=3000, cycle ok
   <=10, cycle fail <=200, erro <=150, state <=500, map <=300, resume <=400).
   Estado da fase 9/10: llms ~2264/3000; cycle ok 3/10; fail 30/200; state
   413/500; map 39/300; resume 82/400; erro 42/150.
3. **Tamanho/arquitetura:** `cargo xtask arch-check` (arquivos <=300 linhas,
   traits <=5 métodos, R4 sem ciclos, membros do workspace no mapa de deps).
4. **Performance:** `cargo xtask perf-budget --machine <nome>` (piso 95% do fps,
   boot <=100ms, binario <=5MB como meta do build base/default, RSS idle <=30MB; builds com plugins/net/math-q32 e >= v1.1 sem teto rigido de 5 MB (ADR 0017)); revisar perfis declarados e
   decisões de PGO/SIMD em `docs/medicoes.md`/`docs/fase10.md`.
5. **Dependências/licenças:** revisar `Cargo.lock`, novas crates (licença e
   manutenção), ferramentas vendorizadas (`tools/luau-analyze/VERSION` e
   `SHA256SUMS`) e atualizar `docs/licencas.md`.
6. **Compatibilidade:** conferir exemplos/kits (`examples/*`, templates
   `engine new --template`) e plugins ativos; qualquer quebra exige nota em
   `docs/versoes.md` e migração.
7. **Backlog e comunidade:** revisar issues abertas, milestones, labels e
   `docs/fluxo-comunidade.md`; fechar itens obsoletos com justificativa.

## Última revisão

- 2026-12-19 (fase 10): API 50/60 sem nova função; todos os budgets medidos
  verdes; `arch-check` ok; dependências diretas compatíveis com MIT; exemplos
  `hello`, `bomberman`, `tileset`, templates e VFX empacotados validados em
  instalação limpa (ver `docs/fase10.md`).
