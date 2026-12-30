# Icone da marca (icone_ascii.ico) nas janelas e no engine.exe (2026-12-29)

Pedido do dono: "coloca de icone [icone_ascii.ico]". Asset fornecido pelo dono (arte ASCII P/B, tecnico-medieval):
`crates/editor-gpui/assets/brand/icone_ascii.ico`, 45512 bytes, 7 imagens (16..256 px, 32 bpp),
sha256 `2f1dc3c5cdf4a1a092dca8b47955415a93599b8f70bef9a6d6337590309d35a1`.

## O que mudou

- `crates/editor-gpui/src/design_brand.rs` (novo, seam puro + apply): consts do ICO embutido, `is_valid_ico`,
  `icon_file_path()` (materializa em `%TEMP%/genflust-brand-<sha12>.ico`, idempotente) e `apply_window_icon(window)`:
  Windows usa `raw_window_handle::HasWindowHandle` para o HWND, `LoadImageW(LR_LOADFROMFILE)` em `SM_CXICON/SM_CXSMALL`
  e `WM_SETICON` BIG+SMALL; outras plataformas: no-op (GPUI 0.2.2 nao tem API de icone de janela). Best-effort cosmetico.
- `crates/editor-gpui/src/window.rs` e `live_open.rs`: `TitlebarOptions.title` por superficie
  (`Genflust: Sprite editor`, `Genflust: VFX editor`, `Genflust: Scene editor`, `Genflust: Live View`) e
  `apply_window_icon` na abertura. A janela vinha sem titulo (Zed::Window, title vazio).
- Exe: `crates/app/icon.rc` + `crates/app/build.rs` com `embed-resource` (so compila o .rc quando
  `CARGO_CFG_TARGET_OS=windows`; a crate ja estava no Cargo.lock como dep do gpui). `raw-window-handle` 0.6 tambem
  ja estava no lock (dep do gpui): nenhum pacote novo baixado.
- `crates/editor-gpui/tests/ui_brand.rs` (novo): ICO valido/limites/entradas, rejeicao de header quebrado,
  materializacao idempotente, wiring (`apply_window_icon` + `TitlebarOptions` nos dois openers, titulos por
  superficie), arquivos do recurso do exe (icon.rc/build.rs/Cargo.toml).
- Docs: `contracts/ui-contracts.md` secao 9, `DESIGN.md` (Brand icon and window titles), `docs/licencas.md` (asset do dono).

## Verificacao

```
cargo test -p editor-gpui                     -> 8 suites ok (ui_brand 5 passed; total 47)
cargo test -p editor-gpui --features gpui     -> 8 suites ok
cargo fmt --check                             -> ok
cargo clippy --all-targets -- -D warnings     -> ok
cargo xtask arch-check                        -> ok (436 arquivos)
cargo xtask token-budget                      -> ok
cargo build -p app --features editor          -> ok (build.rs compilou icon.rc com embed-resource)
```

Verificacao real no Windows, com a janela Live View aberta pelo exe recem-compilado (pid 4388):

```
title='Genflust: Live View'  icon_big=0x3F009CF  icon_small=0x4510A69     (GetWindowText + WM_GETICON)
ExtractAssociatedIcon(engine.exe) -> 32x32 PNG = icone_ascii.ico          (recurso do exe presente)
screenshot: C:/Users/Administrator/Temp/scriptorium-live-icon.png         (titlebar com icone e titulo)
```

As 4 janelas foram reabertas com o exe novo (Live View 4388, Scene 17484, Sprite 16344, VFX 18228); o
`examples/bomberman/scenes/level1.toml` que a janela Live View regravou durante o teste foi restaurado
(`git checkout`), working tree so com o codigo/docs desta mudanca.

## Limitacoes

- Icone de janela so no Windows (GPUI 0.2.2 sem API portavel); no Linux o binario continua com o icone do exe
  quando o gerenciador de janelas usa o recurso do executavel.
- `apply_window_icon` e best-effort: falha nao derruba a janela (logica cosmetica; fonte/glifos seguem com erro explicito).
