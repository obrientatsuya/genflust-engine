# ENG-11-03 — Raster multithread e pipeline (pesquisa)

**Escopo:** future; nenhuma alteração no runtime single-thread do v1.
**Decisão (ADR 0011):** manter raster e loop single-thread por padrão; não
habilitar multithread/pipeline sem medição que justifique.
**Evidências:** `crates/gfx/tests/phase11_parallel_raster.rs`.

## S01 — Tiles disjuntos

Protótipo test-only divide o framebuffer em faixas horizontais mutuamente
exclusivas (`chunks_mut`), rasteriza cada faixa em thread separada e compara
pixels + hash. Teste regular passa para 1/2/3/4/8 threads (pixels e hash
idênticos), incluindo o caso de borda de faixa final menor.

Benchmark release 1920×1080, padrão determinístico, 40 frames, Rust 1.99.1 /
Ryzen 5 5600GT / Windows 11:

```text
parallel_tiles_1920x1080 threads=1 frame_ms=2.100 hash=24a536b037f22108
parallel_tiles_1920x1080 threads=2 frame_ms=2.258 speedup=0.93x hash=24a536b037f22108
parallel_tiles_1920x1080 threads=4 frame_ms=2.244 speedup=0.94x hash=24a536b037f22108
parallel_tiles_1920x1080 threads=8 frame_ms=2.299 speedup=0.91x hash=24a536b037f22108
```

Sem ganho: o trabalho é limitado por banda de memória e o custo de criar
threads/escopo por frame domina nesta granularidade; um pool reutilizado só se
justificaria com perfil de carga real.

## S02 — Pipeline update N+1 / render N

Protótipo test-only: produtor gera comandos e envia por canal a um worker que
possui o `SoftwareRenderer` próprio; valida que os hashes de todos os frames são
idênticos ao sequencial. O primeiro frame só é apresentado depois do próximo
update: **latência adicional = 1 frame**; ownership exige mover/possuir o command
buffer por frame e framebuffer exclusivo do worker (sprites/registry precisam ser
imutáveis ou snapshot por frame). Benchmark 320×180, 400 frames, 128 sprites:

```text
pipeline_320x180 sequential_ms=0.0553 pipelined_ms=0.0547 speedup=1.01x hashes_equal=true latency_frames=1
```

No perfil release do jogo de referência o custo dominante é o hash do
framebuffer (~0,050 ms de 0,056 ms), seguido de tick/raster mínimos; pipeline
não reduz o frame time de forma relevante e adiciona latência de input.

## S03 — Política de habilitação

- Padrão permanece single-thread, com fallback único e determinístico (R19).
- Nenhuma flag/API nova no v1; se um dia houver opção, deve ser opt-in por
  configuração, desligada por padrão, habilitada só após medição na máquina alvo
  demonstrando ganho ≥1,5x no perfil declarado e hashes idênticos entre contagens
  de threads; pool reutilizado, sem spawn por frame, com fallback automático.
- Medições devem vir de `engine profile`/benchmark com seed, hardware e build
  declarados; este estudo registra a linha de base atual.
