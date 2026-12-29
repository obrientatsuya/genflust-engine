# ADR 0010 ? Host WASM para plugins de terceiros (fase 11)

**Status:** estudo conclu?do em 2026-12-19; **adiado / fora do v1** (ENG-11-02).
**Fontes:** ?3.5, ?13.2; `docs/pesquisas/11-02-wasm.md`,
`studies/wasm-host/`.

## Contexto

Extens?es oficiais e de projeto s?o Rust est?tico (recompila??o da engine) ou
Luau sandbox (plugins atuais em `examples/`/`kits/` s?o todos Luau/manifesto).
N?o h? caso real no reposit?rio que exija c?digo nativo de terceiros em runtime.
Um prot?tipo isolado dev-only com **wasmi 2.0.6 real** (n?o um interpretador de
brinquedo) provou o contrato de fronteira: m?dulo WebAssembly real, mem?ria
limitada a 128 KiB via `StoreLimits`, fuel/interrup??o, ABI global versionada
e ?nico import `env.log`; m?dulo inv?lido/ABI errada/import proibido/WASI/
mem?ria al?m do cap/out-of-bounds/loop infinito falham sem conceder acesso ao
host (testes 3/3). Medi??es release locais (Windows x86_64): host m?nimo
1.519.104 bytes (1,45 MiB), lock pr?prio 31 pacotes (8 crates no grafo normal),
`run` ? 110,8 ns/chamada (com log/mem?ria), compila??o ? 7,2 ?s, instancia??o
? 32,6 ?s. O bin?rio release da engine j? ocupa 5,00 MiB; somar o host chega a
6,45 MiB, acima do teto. Linux foi compile-checked por cross-target e o CI
matriz Ubuntu+Windows roda o crate isolado; a execu??o local foi Windows.

## Decis?o

- Manter Rust est?tico + Luau como mecanismos de extens?o do v1.
- N?o adicionar runtime WASM nem API de plugins nativos ao workspace/runtime.
- Se houver ado??o futura: feature/bin?rio separado, ABI e vers?o expl?citas,
  imports allowlist, mem?ria/fuel limitados, subset determin?stico, revis?o de
  licen?a e medi??o de tamanho/lat?ncia/boot em Linux+Windows; prot?tipo com
  runtime real deve continuar passando a su?te de sandbox antes de aprova??o
  de escopo.

## Consequ?ncias

Nenhum plugin nativo prometido em docs/L0; o crate de estudo permanece isolado
(dev-only, lock pr?prio) e n?o afeta o bin?rio/workspace de produ??o.
