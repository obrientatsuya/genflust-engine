# ADR 0009 — Backend GPU futuro (fase 11)

**Status:** estudo concluído em 2026-12-19; **adiado / fora do v1** (ENG-11-01).
**Fontes:** §3.4, §3.6, §11; `docs/pesquisas/11-01-gpu.md`.

## Contexto

O renderer de referência é software determinístico. Em resolução suportada
`2000x2000` (4M px) com 1000 sprites 160×160, o frame medido no release foi
17,41 ms (>16,6 ms @60Hz), enquanto 320×180 fica em 0,20 ms. O protótipo
`AltRgbaRenderer` implementou `api::Renderer`, passou a suíte de contrato e
teve RGB igual ao software no subconjunto `Clear/Rect/Spr`, mas hash RGBA
diferente e `Text` ausente; o binário release já ocupa 5,00 MiB.

## Decisão

- Manter o renderer software (framebuffer indexado + hash FNV) como backend
  único e referência de determinismo do v1.
- Não adicionar dependência/feature GPU no runtime mínimo nem prometer suporte.
- Um backend futuro seria feature separada/opt-in, com fallback software; se
  rasterizar na GPU, teria golden visual próprio e **não** herda promessa de
  hash/pixel idêntico ao software. Se for apenas apresentador, o hash indexado
  continua o golden.

## Consequências

`frame_hash` permanece o contrato de replay (R7); qualquer proposta futura deve
mostrar cenário real acima do orçamento, protótipo Linux/Windows com requisitos
de GPU/tamanho medidos e estratégia de goldens por backend.
