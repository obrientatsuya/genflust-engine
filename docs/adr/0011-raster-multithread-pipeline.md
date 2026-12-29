# ADR 0011 — Raster multithread e pipeline (fase 11)

**Status:** estudo concluído em 2026-12-19; **não habilitar** (ENG-11-03).
**Fontes:** §3.6, §11; `docs/pesquisas/11-03-raster-paralelo.md`.

## Contexto

Protótipo de faixas disjuntas provou pixels/hash idênticos entre 1/2/3/4/8
threads, mas o benchmark 1920×1080 ficou 0,91–0,94x (mais lento que 1 thread)
por custo de threads/banda de memória. Protótipo de pipeline produziu hashes
idênticos, ganho de 1,01x em 320×180 e **1 frame extra de latência**; exige
ownership exclusivo do framebuffer e command buffer por frame. O perfil release
já mostra hash (~0,050 ms) dominando tick/raster mínimos.

## Decisão

- Loop e raster permanecem **single-thread** por padrão, com fallback único.
- Nenhuma flag/API de paralelismo no v1; sem `rayon`/dependência nova.
- Se um dia for opt-in: pool reutilizado (sem spawn por frame), perfil/medição
  em máquina declarada, ganho ≥1,5x no perfil alvo, hashes idênticos entre
  contagens de threads e fallback automático.

## Consequências

Determinismo simples e orçamento de binário preservados; pipeline com latência
adicional só entraria com dados de carga que o justifiquem.
