# luau-analyze (vendorizado)

Binário oficial do Luau usado por `engine check` para o typecheck estático
(#83). Não é linkado no `engine`; é um sidecar de desenvolvimento.

- **Versão:** 0.750 (ver `VERSION`).
- **Fonte:** https://github.com/luau-lang/luau/releases/tag/0.750
  - Windows: `luau-windows.zip` → `luau-analyze.exe`
  - Linux: `luau-ubuntu.zip` → `luau-analyze`
- **Licença:** MIT (ver `LICENSE.txt`; o código Lua 5.1 embutido está em `lua_LICENSE.txt`).
- **Integridade:** `SHA256SUMS`; confira com `sha256sum -c SHA256SUMS` no Linux
  ou `Get-FileHash` no Windows.

## Como o `engine check` encontra

1. `LUAU_ANALYZE` (caminho explícito; se apontar para arquivo inexistente, é
   erro com correção).
2. `tools/luau-analyze/<plataforma>/` subindo pelos ancestrais do executável
   do `engine` ou do diretório atual.
3. `luau-analyze` ao lado do executável do `engine` (pacote com sidecar).

Plataformas vendorizadas: `windows-x64` e `linux-x64`. Em outra plataforma,
defina `LUAU_ANALYZE`.

## Atualizar

1. Baixe o release oficial da nova versão.
2. Substitua os binários e atualize `VERSION` + `SHA256SUMS`.
3. Rode `cargo test --workspace` (o teste de typecheck usa o binário real).
4. Não edite os binários; a fonte é o release oficial.
