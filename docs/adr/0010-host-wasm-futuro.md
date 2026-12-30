# ADR 0010 — Host WASM para plugins de terceiros (fase 11)

**Status:** estudo concluído em 2026-12-19; **adiado / fora do v1** (ENG-11-02).
**Fontes:** §3.5, §13.2; `docs/pesquisas/11-02-wasm.md`,
`studies/wasm-host/`.

## Contexto

Extensões oficiais e de projeto são Rust estático (recompilação da engine) ou
Luau sandbox (plugins atuais em `examples/`/`kits/` são todos Luau/manifesto).
Não há caso real no repositório que exija código nativo de terceiros em runtime.
Um protótipo isolado dev-only com **wasmi 2.0.6 real** (não um interpretador de
brinquedo) provou o contrato de fronteira: módulo WebAssembly real, memória
limitada a 128 KiB via `StoreLimits`, fuel/interrupção, ABI global versionada
e único import `env.log`; módulo inválido/ABI errada/import proibido/WASI/
memória além do cap/out-of-bounds/loop infinito falham sem conceder acesso ao
host (testes 3/3). Medições release locais (Windows x86_64): host mínimo
1.519.104 bytes (1,45 MiB), lock próprio 31 pacotes (8 crates no grafo normal),
`run` ≈ 110,8 ns/chamada (com log/memória), compilação ≈ 7,2 µs, instanciação
≈ 32,6 µs. O binário release da engine já ocupa 5,00 MiB; somar o host chega a
6,45 MiB, acima do teto. Linux foi compile-checked por cross-target e o CI
matriz Ubuntu+Windows roda o crate isolado; a execução local foi Windows.

## Decisão

- Manter Rust estático + Luau como mecanismos de extensão do v1.
- Não adicionar runtime WASM nem API de plugins nativos ao workspace/runtime.
- Se houver adoção futura: feature/binário separado, ABI e versão explícitas,
  imports allowlist, memória/fuel limitados, subset determinístico, revisão de
  licença e medição de tamanho/latência/boot em Linux+Windows; protótipo com
  runtime real deve continuar passando a suíte de sandbox antes de aprovação
  de escopo.

## Consequências

Nenhum plugin nativo prometido em docs/L0; o crate de estudo permanece isolado
(dev-only, lock próprio) e não afeta o binário/workspace de produção.
