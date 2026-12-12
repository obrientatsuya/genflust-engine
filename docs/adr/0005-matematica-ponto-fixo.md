# ADR 0005 — Matemática determinística: ponto fixo I32F32

**Status:** aceito em 2026-12-12 (decisão do dono); implementação e medição pendentes.

## Contexto

R7 exige que a mesma seed e as mesmas entradas produzam o mesmo estado e framebuffer em Linux e Windows. `f32/f64` com a libm do sistema não garante igualdade bit a bit entre SOs/CPUs em `sin`, `cos`, `sqrt` e `atan2`, o que enfraquece replay/rollback de longo prazo. O ADR 0004 (H2) propunha `libm` primeiro; a decisão foi revista para ponto fixo na simulação.

## Decisão

- Usar `Fixed` = **I32F32** (i32, 32 bits fracionários) em posição, velocidade e tempo de simulação.
- Faixa: `[-32768, 32767.9999999998]`; resolução `2^-32 ≈ 2.33e-10`.
- Multiplicação e divisão com intermediário `i64`; overflow explícito (saturar ou erro — decidir no teste de contrato, nunca em silêncio).
- Trigonometria, `sqrt` e `atan2` em ponto fixo (CORDIC/tabela) dentro de um módulo `math` único; nada de `f32/f64` no hot path.
- Conversão para `f32/f64` só nas bordas: render, Luau, debug/observação.
- Sem fast-math; ordem de iteração estável.

## Consequências

- Componentes e cena passam a usar `Fixed`; a migração é versionada (R20).
- Luau continua com números doubles; os bindings convertem na fronteira.
- Testes obrigatórios: faixa, precisão, overflow e determinismo.
- Golden hash cross-OS com uma cena de trig/física e benchmark de ms/frame.
- #50 só fecha com a medição registrada (seed, hardware, build e amostragem).

## Em aberto

- Política de overflow (saturar vs erro) e representação de ângulo.
- Custo de trig/sqrt em ponto fixo; medir antes de otimizar (R19).
