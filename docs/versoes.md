# Suporte, versionamento e compatibilidade (fase 10)

## Plataformas suportadas

| Plataforma | Status | Observação |
|---|---|---|
| Linux x86_64 (glibc) | suportada | CI Ubuntu + container Fedora; runtime headless precisa de C++ compiler só para compilar |
| Windows x86_64 (MSVC) | suportada | CI Windows; `rust-toolchain.toml` fixo |
| Linux/Windows ARM | não testada | fallback escalar de SIMD; sem binário oficial pré-1.0 |
| macOS | não suportada no v1 | sem runner/declaração de suporte |

A janela desktop (`--features desktop`) é opcional; o runtime headless não
depende de X11/Wayland/ALSA. O editor GPUI (`--features editor`) é binário/feature
separado e nunca entra em `cargo tree -p app` padrão.

## Versionamento

- Engine: `Cargo.toml` `0.1.0` (pré-1.0).
- Schemas versionados: cena `schema = 1`, snapshot `schema = 1`, plugin
  `schema = 1`, `.pak` `version = 1`, `pak.toml` schema `1`, pacote de release
  `provenance.toon` schema 1.
- **Pré-1.0:** mudança de contrato do núcleo ou formato público exige bump de
  minor e nota de migração em `docs/versoes.md`/`docs/fase*.md`; não há garantia
  de ABI entre versões. Plugins declaram faixa `api = "^0.x"` e são resolvidos
  antes de executar.
- **Pós-1.0 (quando chegar):** quebra exige major + migração documentada.

## Política de compatibilidade prática

- Projetos antigos devem abrir com `engine check`/`engine cycle` ou receber
  migração declarada (ex.: `schema = 0` → `1` documentado em
  `schema::migration_hint`).
- Bytecode `.pak` é preso à versão do Luau/engine: `pak.toml` registra
  `luau_version`, `api_version` e `scene_schema`; incompatibilidade falha com
  **E176** e correção "reconstrua com este engine".
- `engine build` seleciona `--target linux|windows` (metadados do pacote) e
  `--profile dev|release`; o binário de release correspondente é produzido por
  `cargo xtask release` na máquina/CI da plataforma.
- Plugins Luau são resolvidos por versão/faixa de API e capacidades; plugin
  opcional inválido é desativado com diagnóstico, obrigatório falha com E092.

## Depreciação e remoção

- API pública pequena (~60 funções): expansão exige remover ou justificar (R16);
  revisão periódica registrada em `docs/revisao-periodica.md`.
- Formatos de arquivo nunca mudam em silêncio: campo novo é opcional com
  default; versão nova ganha erro com `fix` e caminho de migração.
