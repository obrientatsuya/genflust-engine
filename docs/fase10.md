# Fase 10 — Distribuição

Status: **concluída em 2026-12-19** (ENG-10-01..ENG-10-08, issues #585–#626).
Fontes (PNG/TOML/Luau) continuam sendo a verdade; o `.pak` e o pacote de
release são artefatos derivados, determinísticos e verificáveis sem GUI.

## Entregue

- **ENG-10-01 Empacotar jogo:**
  `engine build [--target linux|windows] [--profile dev|release]` roda o
  mesmo check, compila `main.luau`/controllers/testes/plugins habilitados para
  bytecode Luau (`script::compile_chunk`, prefixo strict), deriva atlas indexado
  + `assets.bin` binário (dimensões, offset no atlas, metadados completos de
  sidecar, grids de tilemap) e grava `out/build/<nome>/game.pak` + manifest
  determinísticos (`out/build/manifest.toon` mantém `files/hash` e adiciona
  `target/profile/pak_hash/pak_bytes/luau_version/modules`). Fontes nunca são
  substituídas; `--target`/`--profile` inválidos = **E177**; entrada duplicada/
  limite/versão/checksum de pak = **E174**; falha de compilação = **E176**.
  Módulos desativados ficam fora do pak: `vfx/` só com `juice`, plugins só os
  `[plugins] enabled`, e `pak.toml` declara `features`/`modules`.
- **ENG-10-02 Carregar `.pak`:** crate `pak` com formato
  versionado `GENFPAK\0` v1 (header 40 bytes, índice ordenado com offset/size/
  checksum FNV-1a por entrada e checksum do índice), limites estritos
  (`MAX_ENTRIES=8192`, nome ≤240, entrada ≤64 MiB, pak ≤256 MiB, caminhos
  relativos seguros), `mmap` via `memmap2` com fallback `Loaded` explícito,
  carga preguiçosa por entrada com cache/`unload`/`clear_cache` e estatísticas
  (`Backing`, `LoadStats`). Projeto empacotado é detectado quando o diretório
  tem `game.pak` sem `engine.toml`: config/cena/paleta/bytecode/atlas/VFX/
  plugins vêm do pak; o atlas só é lido na primeira chamada de sprite/mapa e
  pode ser descarregado (`evict_lazy_pixels`). `pak.toml` prende bytecode à
  versão do Luau (`luau_version`), API e scene schema; divergência = **E176**;
  feature declarada sem módulo no pak = **E025**; paleta/atlas/índice
  corrompido = **E178**. `examples/hello`, `bomberman`, `tileset`, template
  `platformer`, VFX e plugin opcional rodam com hash idêntico em instalação
  limpa, incluindo `test` e `replay`.
- **ENG-10-03 Builds reproduzíveis:** `[profile.release]` fixa
  `lto="fat"`, `codegen-units=1`, `opt-level=3`, `panic="abort"`, `strip=true`;
  `cargo xtask release [--target linux|windows] [--out DIR] [--no-build]
  [--verify]` empacota runtime mínimo + `llms.txt` + ferramenta opcional
  `luau-analyze` com licença, grava `provenance.toon` (versão, alvo, perfil,
  rustc, commit/GITHUB_SHA, sha256 do `Cargo.lock`, arquivos) e
  `checksums.sha256` SHA-256 sem timestamp; `--verify` monta `examples/hello`
  com o binário empacotado e roda `run`/`test`/`record`/`replay` num diretório
  limpo fora do workspace. Workflow `.github/workflows/release.yml` roda a
  matriz Ubuntu+Windows.
- **ENG-10-04 PGO/SIMD:** dispatch em runtime da expansão de
  paleta LUT: baseline escalar em todo alvo e AVX2 em x86_64 quando
  `is_x86_feature_detected!("avx2")`; saída pixel-idêntica testada
  (`crates/gfx/src/simd.rs`, `crates/gfx/tests/simd_dispatch.rs`). Medição
  local release: `avx2` 1,31x sobre o LUT escalar (10,37 ms → 7,89 ms em 400
  frames 320×180, hash igual). Decisão registrada: AVX2 habilitado com fallback
  escalar em Linux/Windows x86_64; ARM/outras arquiteturas usam baseline; PGO
  fica **opt-in/não padrão** até medição self-hosted representativa, com
  workloads de jogo e editor definidos em `perf/pgo.toml` e justificativa
  (baseline já atende boot/fps/binário/RSS; `llvm-profdata` não faz parte do CI
  compartilhado).
- **ENG-10-05 Qualidade de release:** `phase10_package` cobre
  exemplos, kits, VFX, tileset, plugin opcional, replay e limpeza de caches;
  reexecução de exemplos/kits empacotados em diretório limpo; metas medidas no
  release local: 1000 entidades 0,067 ms/frame, 10k entidades com velocity
  0,260 ms/frame (system tick 0,182 ms), hello 17.715 fps, bomberman 5.279 fps,
  binário 5,00 MiB, boot 21,83 ms, RSS idle 6,05 MB (`docs/perf-report.md`,
  `docs/medicoes.md`). Compatibilidade/migração documentada em
  `docs/versoes.md`; projetos e plugins anteriores (exemplos/kits) continuam
  abrindo; `.pak` antigo/incompatível falha com E176 e correção.
- **ENG-10-06 Open source:** licença MIT (`LICENSE`), inventário de
  dependências/codecs em `docs/licencas.md` (Luau MIT incluído no pacote),
  guia `CONTRIBUTING.md`, política de suporte/versionamento pré-1.0 e
  pós-1.0 em `docs/versoes.md`.
- **ENG-10-07 Site/docs/benchmark:** `cargo xtask site [--out DIR]`
  gera site estático determinístico (`site/index.html` com tese, limites,
  quickstart, CLI e papel da arte humana; `docs/api.md` + `.d.luau` gerados do
  schema Rust; `docs/agent-bench.md`; `docs/downloads.md` com checksums dos
  pacotes presentes em `out/release/`). `docs/agent-bench.md` publicado por
  `cargo xtask agent-bench`.
- **ENG-10-08 Ciclo de releases:** checklist e matriz de pacotes
  em `docs/release.md`, triagem em `docs/triagem.md`, fluxo comunitário em
  `docs/fluxo-comunidade.md`, revisão periódica de API/orçamento/arquivos em
  `docs/revisao-periodica.md` (API 50/60 funções; nenhuma API Luau nova na
  fase 10), workflow de release Linux/Windows.

## Códigos de erro novos (estáveis)

| Código | Significado | Correção |
|---|---|---|
| **E174** | `.pak` inválido/corrompido/entrada ausente ou limite | reconstrua com `engine build` |
| **E176** | bytecode/versão Luau/API/schema incompatível ou falha de compilação | use o mesmo engine ou corrija a sintaxe |
| **E177** | `--target`/`--profile` inválido no build | use linux/windows e dev/release |
| **E178** | atlas/índice de assets/paleta binária inválida | reconstrua o pak |
| **E179** | metadados de pak/proveniência inválidos | reconstrua com `engine build` |

## Decisões e limites declarados

- **`.pak` é dado portátil, não executável:** contém bytecode Luau + atlas +
  metadados binários, mas não substitui o binário da engine. `--target` grava o
  alvo nos metadados/manifest; o executável correspondente é produzido por
  `cargo xtask release` na plataforma (CI matriz Linux+Windows). Bytecode é
  rejeitado por versão (E176), não recompilado no runtime.
- **`engine run/test/replay/cycle` em instalação limpa** funcionam só com
  `game.pak` + executável; comandos que dependem de fontes para editar/typecheck
  (editores, `mcp` de projeto, `engine map`) continuam sendo fluxo de projeto
  fonte. `invariants.toml`, cenas, VFX e plugins habilitados entram no pak.
- **Sem compressão/streaming no `.pak`:** limites rígidos e checksums; mmap com
  fallback carregado é reportado em `Backing`. O atlas carrega inteiro na
  primeira utilização de sprite/mapa; metadados/índice e bytecode são
  protegidos por checksum e limites.
- **PGO:** não habilitado por padrão; perfil de treino em `perf/pgo.toml`.
  SIMD AVX2 habilitado somente onde a CPU reporta suporte, com baseline
  escalar sempre testado e hash idêntico.
- **Site:** estático e determinístico (sem servidor/JS/fonte externa);
  publicação de Pages/artifacts fica no workflow `Release` (uploads) e pode ser
  conectada ao provedor escolhido sem mudar o gerador.
- **Licença:** MIT escolhida para o projeto; revisão jurídica final de
  publicação (CVE/deny, avisos de terceiros) permanece recomendada no checklist.

## Aceite (§9)

**Projeto empacotado mantém testes/replay e não carrega módulos desativados:**
`crates/app/tests/phase10_package.rs` (3 testes) comprova build determinístico,
`.pak` versionado com atlas/bytecode, `mmap` + carga preguiçosa do atlas,
paridade de hash fonte ↔ pacote, instalação limpa com `run`/`test`/`cycle`/
`record`/`replay`, plugin desabilitado fora do pak + plugin habilitado
carregando, VFX só com `juice`, rejeição E176/E025 e exemplos/kits/tileset/VFX.
`crates/pak/tests/pak.rs` cobre formato/limites/checksums/fallback/lifecycle;
`crates/gfx/tests/simd_dispatch.rs` cobre dispatch e ganho; `cargo xtask release
--verify` prova o pacote de release em instalação limpa.

```bash
cargo test --workspace
cargo test -p app --test phase10_package --test phase9_flow
cargo test -p pak -p assets -p gfx -p script
cargo test -p gfx --test simd_dispatch --release -- --ignored --nocapture
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
cargo build -p app --release --locked
cargo xtask release --no-build --verify --out out/release
cargo xtask site --out site
```

Última verificação local (Windows, 2026-12-19): workspace tests verdes;
`phase10_package` 3/3; `phase9_flow` 2/2; clippy limpo; `arch-check` ok
(364 arquivos, 13 traits, 50 funções API); `token-budget` ok; release
`genflust-0.1.0-windows` gerado e `--verify` ok; `perf-budget release-windows`
fps 17.491,0 (piso 11.400); SIMD 1,31x com hash igual.
