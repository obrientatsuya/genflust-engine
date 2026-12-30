# Licenças e inventário de dependências (fase 10)

## Decisão do projeto

- **Licença:** MIT (`LICENSE`), Copyright (c) 2026 Genflust Engine contributors.
- Compatível com todas as dependências diretas usadas pelo runtime (todas
  MIT/Apache-2.0/BSD-like) e com a licença MIT do Luau/Lua vendorizado.
- Arquivos de licença de terceiros redistribuídos no pacote de release:
  `tools/luau-analyze/LICENSE.txt` (Luau, inclui Lua) é copiado para
  `tools/LICENSE.luau.txt` por `cargo xtask release`. O bytecode `.pak` não
  redistribui libs nativas.

## Dependências diretas do runtime (workspace)

| Crate | Uso | Licença |
|---|---|---|
| `mlua` + Luau vendorizado | VM Luau/sandbox | MIT (mlua MIT; Luau MIT) |
| `png` | leitura/escrita PNG | MIT OR Apache-2.0 |
| `toml`, `serde`, `serde_json` | TOML/JSON de projeto e ferramentas | MIT OR Apache-2.0 |
| `memmap2` | mmap do `.pak` | MIT OR Apache-2.0 |
| `winit`, `softbuffer` | janela desktop opcional (feature `desktop`) | Apache-2.0/MIT |
| `gpui` (feature `editor` apenas) | shell dos editores, não entra no runtime | Apache-2.0 |
| `libm` / ponto fixo próprio | matemática determinística | MIT (ou implementação própria) |

Crates internos (`api`, `core`, `ecs`, `gfx`, `assets`, `pak`, `script`, `input`,
`events`, `physics`, `juice`, `audio`, `live`, `mcp`, `cli`, `fmt-*`,
`editor-*`, `registry`, `schema`, `window`) são licenciados sob a mesma MIT do
projeto.

## Ferramentas e codecs

| Item | Origem | Licença / observação |
|---|---|---|
| `tools/luau-analyze/<plataforma>/` | binário oficial Luau 0.750 | MIT; `LICENSE.txt`, `lua_LICENSE.txt`, `VERSION`, `SHA256SUMS` no diretório |
| GIF (`engine record`) | encoder LZW próprio em `crates/app/src/record_gif.rs` | sem dependência externa |
| MP4 (`engine record --mp4`) | opcional via `ffmpeg` externo (`ENGINE_FFMPEG`) | não redistribuído; usuário instala o ffmpeg |
| Fonte 5x7 embutida | bitmap próprio em `crates/gfx/src/glyphs.in` | sem fonte externa |
| Fonte de ícones RPG Awesome 0.0.2 (`crates/editor-gpui/assets/fonts/`) | nagoshiashumari/Rpg-Awesome (Daniela Howe, Ivan Montiel) | repositório BSD-2-Clause (`LICENSE-rpg-awesome.md`); fonte SIL OFL 1.1; CSS MIT; iconografia derivada de Game Icons (game-icons.net), CC BY 3.0. Credito em `assets/fonts/CREDITS.md` |
| PNG/PSD/TOML de exemplos | gerados/vazios no repositório | sem arte final de terceiros |
| Ícone da marca `icone_ascii.ico` (`crates/editor-gpui/assets/brand/`) | desenho do dono, fornecido em 29/12/2026 | ativo próprio da empresa (não é arte gerada por agente); embutido no `engine.exe` como recurso Windows e aplicado nas janelas via `WM_SETICON` |

## Conformidade

- `Cargo.lock` é versionado e fixado; `cargo deny`/auditoria de CVE é recomendável
  em CI dedicado antes de publicação pública.
- `LICENSE` deve ser incluído em qualquer redistribuição binária; o workflow de
  release publica `provenance.toon` e `checksums.sha256` junto ao pacote.
