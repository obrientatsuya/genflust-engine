# ADR 0005 — Matemática determinística: ponto fixo Q16.16

**Status:** aceito em 2026-12-12 (decisao do dono); nucleo de `Fixed` implementado e medido em 2026-12-12. Migracao de componentes/cena e `atan2` ficam para a fase 3, fora do aceite de #50.

## Contexto

R7 exige que a mesma seed e as mesmas entradas produzam o mesmo estado e framebuffer em Linux e Windows. `f32/f64` com a libm do sistema não garante igualdade bit a bit entre SOs/CPUs em `sin`, `cos`, `sqrt` e `atan2`, o que enfraquece replay/rollback de longo prazo. O ADR 0004 (H2) propunha `libm` primeiro; a decisão foi revista para ponto fixo na simulação.

A primeira redação dizia `I32F32` (i32, 32 bits fracionários) com faixa ±32768 e resolução `2^-32`. Isso é impossível: um i32 com 32 bits fracionários não tem bits inteiros (faixa ±0,5). A decisão foi corrigida para Q16.16, que preserva a faixa e o intermediário i64 já registrados.

## Decisão

- Usar `Fixed` = **i32 Q16.16** (16 bits inteiros + 16 fracionários) em posição, velocidade e tempo de simulação.
- Faixa: `[-32768, 32767.999984741]`; resolução `2^-16 ≈ 1.53e-5`.
- Multiplicação e divisão com intermediário `i64`; overflow **satura** no limite e `checked_add/checked_sub/checked_mul/checked_div` devolve `None` quando o chamador precisa distinguir. Divisão por zero satura (ou `None` em `checked_div`), nunca em silêncio.
- `sqrt` inteiro e `sin/cos` por CORDIC em Q16.16, sem `f32/f64` no hot path. Ângulo em radianos Q16.16; `atan2` fica para a fase de física.
- Conversão para `f32/f64` só nas bordas: render, Luau, debug/observação. `from_f32` rejeita NaN/fora da faixa com `FixedError`.
- Sem fast-math; ordem de iteração estável.

## Consequências

- Componentes e cena passam a usar `Fixed`; a migração é versionada (R20) e está pendente.
- Luau continua com números doubles; os bindings convertem na fronteira.
- Testes: faixa, precisão, overflow/saturação, trigonometria e golden hash do `Fixed` (`crates/core/tests/fixed.rs`). O golden roda em Linux e Windows no CI e falha se a aritmética mudar.
- Medição local (2026-12-12, AMD Ryzen 5 5600GT, Windows 11, rustc 1.99.1, release): multiplicação 2,59 ns/op, `sqrt` 28,50 ns/op, `sin` 26,61 ns/op. Debug: 45,88 / 65,98 / 286,26 ns/op. Reproduzir com `cargo test -p core --test fixed --release -- --ignored --nocapture`.
- #50 fecha com a representação corrigida, testes e medição; a migração de `Transform`/`Velocity`/cena e o `atan2` entram com a física (fase 3), sem congelar a API pública antes disso.

## Em aberto

- `atan2` e representação de ângulo nos systems de física.
- Migração dos componentes e do snapshot (formato versionado) para `Fixed`.
- Custo de trig/sqrt em cenário real; medir de novo com `engine profile` (fase 2).
