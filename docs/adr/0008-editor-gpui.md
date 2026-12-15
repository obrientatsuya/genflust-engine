# ADR 0008 — UI do editor: GPUI

**Status:** aceito em 2026-12-14. **Fontes:** §6.4, ADR 0004 (H5), decisão do dono.

## Contexto

O editor de pixel art da fase 7 precisa de uma UI gráfica, mas o runtime do
jogo deve continuar headless/mínimo (<5MB) e o editor não pode virar uma
segunda fonte de verdade. O ADR 0004 (H5) mantinha aberta a escolha entre
`egui` e dogfooding em Luau.

## Decisão

Usar **GPUI** (framework de UI em Rust do Zed) no editor, atrás do binário/
feature `editor`. O jogo e o runtime mínimo não dependem de GPUI.

- Editor continua binário separado (`engine edit sprite <nome>`), com
  feature `editor`.
- A fonte de verdade permanece PNG + TOML e o mesmo carregador/validador do
  CLI (`crates/assets`/`schema`); salvar produz TOML estável e passa no
  `check`.
- CLI/headless continua sendo a verdade; o editor é conveniência opcional.
- `egui` e dogfooding em Luau ficam descartados para o MVP do editor.

## Validação (ENG-07-01-S01)\n\n- `gpui = \"=0.2.2\"` foi fixado no workspace (Apache-2.0, publicado pela Zed Industries).\n- `gpui 0.3.0` não compila no toolchain fixo do repositório (`rust 1.99.1`): depende de APIs de biblioteca ainda instáveis (`trim_prefix_suffix`, `drop_guard`). A série 0.2.2 compila e foi validada; o pin evita quebra silenciosa até o toolchain subir.\n- `cargo check -p editor-gpui` e `cargo check -p app --features editor` passam localmente (Windows/MSVC). O build padrão (`cargo tree -p app`) não inclui GPUI.\n- GPUI fica atrás da feature `gpui` de `editor-gpui`, habilitada somente pela feature `editor` do `app`.\n\n## Consequências

- GPUI entra apenas nas dependências do editor; a versão/revisão deve ser
  fixada no `Cargo.lock` e o build do runtime base continua sem GPU/janela de
  editor.
- O custo de compilação/binário do editor é aceito separadamente do binário
  do jogo.
- A decisão de H5 no ADR 0004 passa a referenciar este ADR.
