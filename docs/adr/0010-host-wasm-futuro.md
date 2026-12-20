# ADR 0010 — Host WASM para plugins de terceiros (fase 11)

**Status:** estudo concluído em 2026-12-19; **adiado / fora do v1** (ENG-11-02).
**Fontes:** §3.5, §13.2; `docs/pesquisas/11-02-wasm.md`.

## Contexto

Extensões oficiais e de projeto são Rust estático (recompilação da engine) ou
Luau sandbox (plugins atuais em `examples/`/`kits/` são todos Luau/manifesto).
Não há caso real no repositório que exija código nativo de terceiros em runtime.
O protótipo test-only de fronteira provou o contrato desejável: memória linear
limitada (64 KiB no modelo), fuel/interrupção (10k), ABI versionada e allowlist
de imports; módulo inválido/loop/import proibido/out-of-bounds trap sem tocar o
host. O binário de release atual ocupa 5,00 MiB (teto de 5 MB), sem folga para
um runtime WASM embutido.

## Decisão

- Manter Rust estático + Luau como mecanismos de extensão do v1.
- Não adicionar runtime WASM nem API de plugins nativos.
- Se houver adoção futura: feature/binário separado, ABI e versão explícitas,
  imports allowlist, memória/fuel limitados, subset determinístico, revisão de
  licença e medição de tamanho/latência/boot; protótipo com runtime real deve
  passar a suíte de sandbox antes de aprovação de escopo.

## Consequências

Nenhum plugin nativo prometido em docs/L0; qualquer caso real bloqueado por
extensão nativa entra como proposta com critério de aceite e orçamento.
