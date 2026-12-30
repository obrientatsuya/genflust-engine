# Ciclo de release (ENG-10-03/08)

## Matriz de pacotes

| Componente | Onde | Conteúdo |
|---|---|---|
| Runtime mínimo | `cargo xtask release` | `engine`/`engine.exe` headless (sem GPUI), `llms.txt` |
| Ferramenta opcional | mesmo pacote | `tools/luau-analyze(.exe)` + `tools/LICENSE.luau.txt` quando vendorizado na plataforma |
| Jogo empacotado | `engine build` | `out/build/<nome>/game.pak` (bytecode Luau, atlas + metadados binários, cenas/config) |
| Proveniência | `cargo xtask release` | `provenance.toon` (versão, target, perfil, rustc, commit, lock sha256, arquivos) e `checksums.sha256` |

`--profile dist` não é necessário: o perfil `release` do workspace já fixa
`lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `panic = "abort"`,
`strip = true`. Builds são determinísticos para o mesmo commit/toolchain
(`Cargo.lock` versionado, sem timestamp em `provenance.toon`/`.pak`).

## Checklist de release

1. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test --workspace`, `cargo xtask arch-check`, `cargo xtask token-budget`.
2. `cargo check -p app --features desktop` e `--features editor` (ou matriz de CI).
3. `cargo xtask release --verify` em Linux e Windows (workflow `release.yml`):
   compila release, copia runtime + ferramenta opcional, grava proveniência e
   checksums, e valida instalação limpa fora do workspace em projeto `examples/hello`
   empacotado (`run`, `test`, `record`/`replay`).
4. Conferir `provenance.toon`/`checksums.sha256` e anexar; verificar licença
   (`LICENSE`, `docs/licencas.md`) e notas de breaking changes/migração
   (`docs/versoes.md`).
5. Publicar site (`cargo xtask site`) com downloads/checksums e benchmark de
   agentes (`cargo xtask agent-bench --out docs/agent-bench.md`).
6. Aprovar release; registrar decisão de PGO/SIMD da plataforma em
   `docs/fase10.md`/`docs/medicoes.md`.

## Triagem de bugs e manutenção

- Bug report mínimo: versão/commit, OS/arch, projeto mínimo ou cena, comando
  exato, saída observada vs esperada, e replay determinístico quando aplicável
  (`engine run --frames N --record --out out/in.toon` + `engine replay`).
- Prioridade: P0 = regressão de contrato/determinismo/corrupção; P1 = CLI/fluxo
  quebrado ou diagnóstico enganoso; P2 = limite documentado/feature/editor.
- Triagem semanal: reproduzir com o exemplo mínimo, rotular `phase:*`/`prio:*`,
  fechar duplicatas apontando o caso canônico, anexar `engine why`/`engine profile`
  quando útil, e transformar em task com aceite verificável por comando.
- Ciclo: issue → teste que falha → implementação mínima → gates → PR com CI
  Linux+Windows verde; releases seguem checklist acima.

## Publicação no GitHub (tags e releases)

- A tag anotada `vMAJOR.MINOR.PATCH` (ex.: `v0.1.0`) é criada em `main` sobre o commit
  do merge; o workflow `release.yml` roda também em `push` de tags `v*`.
- O GitHub Release usa como notas a seção correspondente de
  [`CHANGELOG.md`](../CHANGELOG.md) e anexa os pacotes gerados por
  `cargo xtask release --verify` (`provenance.toon`, `checksums.sha256`).
- Marcos históricos anteriores à 0.1.0 usam tags `fase-N` no commit em que a fase
  entrou em `main`; elas não são releases e não têm binários.
- Branches de fase são apagadas após o merge (o repositório tem
  "Automatically delete head branches" ligado); o histórico fica em `main`.
