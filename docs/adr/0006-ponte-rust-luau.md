# ADR 0006 — Ponte Rust↔Luau: FFI por chamada na fase 1/2

**Status:** aceito em 2026-12-14. **Fontes:** §3.6-A, §4.9, ADR 0004 (H1), R19.

## Contexto

A fase 1 usa FFI por chamada: `ent.pos(e)` e `ent.set_vel(e, ...)` atravessam a
fronteira Rust↔Luau por chamada, com lock do `World` e validação de handle. A
alternativa contratada para a fase 6 é um buffer SoA contíguo lido pelo tipo
`buffer` do Luau, com comandos voltando por outro buffer.

Antes de implementar, era preciso medir o custo de acesso e de cópia sem
presumir zero-copy (H1 do ADR 0004).

## Experimento (#11)

- Protótipo: `crates/script/tests/bridge.rs`.
  - Teste normal: ida/volta de bytes em `buffer` (roda em Linux/Windows no CI).
  - Benchmark ignorado: 100.000 leituras, 5 amostras, mediana; cópia de 64 KiB
    por 200 iterações.
- Build/hardware: release, rustc 1.99.1, mlua 0.11/Luau, AMD Ryzen 5 5600GT,
  Windows 11.
- Reproduzir:

```bash
cargo test -p script --test bridge --release -- --ignored --nocapture
```

| Variante | ns/op |
|---|---:|
| FFI mínima por chamada | 63,0 |
| `buffer.readf32` no Luau | 71,1 |
| tabela Luau pré-preenchida | 34,5 |

| Cópia 64 KiB | ms/op | MiB/s |
|---|---:|---:|
| `create_buffer` (aloca + copia) | 0,024 | 2597 |
| `write_bytes` no buffer existente | 0,001 | 61155 |
| `to_vec` (buffer → Rust) | 0,001 | 49643 |

O FFI mínimo do protótipo é um piso: o `ent.pos` real adiciona lock e
validação. Mesmo assim, o buffer não ganhou por acesso isolado; o ganho
provável está em acesso em lote/estado contíguo, que só o jogo de referência
revela.

## Decisão

- Manter **FFI por chamada** na fase 1 e 2.
- Manter a ponte por buffers como contratada para a **fase 6**, medida de novo
  com estado real, `engine profile` e a carga do jogo de referência.
- Não presumir zero-copy: a cópia de ida/volta foi medida e é barata para
  blocos pequenos, mas aloca em `create_buffer`.

## Ownership e invalidação

- O `buffer` pertence à VM Luau. `Lua::create_buffer` copia bytes para dentro;
  `Buffer::write_bytes` copia para o buffer existente; `to_vec` copia para
  Rust.
- Nenhum ponteiro Rust é retido entre chamadas. O empréstimo vale apenas
  durante a operação; GC/recriação do buffer invalida qualquer visão anterior.
- O estado das entidades continua em Rust/SoA. Comandos de gameplay voltam por
  um buffer separado, com versão/epoch para detectar buffers obsoletos.
- Leitura e escrita acontecem dentro do frame; não há acesso concorrente ao
  mesmo buffer.

## Consequências

- #11 fecha com este relatório; #7 e #92 podem fechar.
- A fase 6 deve revisitar a decisão com números do jogo de referência, não com
  este protótipo sintético.
- `docs/medicoes.md` registra os números; `crates/script/tests/bridge.rs` mantém
  a prova de suporte a buffers nos dois SOs.

## Revisão fase 6 (2026-12-14)

- `ecs::PositionBuffer` implementa o layout SoA contíguo (`raw:u64,x:f32,y:f32`)
  e reutiliza a alocação entre frames; é usado por tooling/testes.
- `ent.pos`/`ent.set_vel` continuam FFI por chamada: não há perfil do jogo de
  referência que justifique mover o caminho quente para buffer (R19). A decisão
  pode ser revista quando `engine profile` apontar o custo.
## Revisão fase 6 (2026-12-19)

- Leitura em lote: `ecs::PositionBuffer` continua o buffer SoA contíguo de
  leitura reutilizado entre frames.
- Comandos em lote: `ecs::CommandBuffer` agrupa mutações em registros fixos
  de 24 bytes (set_pos/set_vel/kill), com versão/bytes reservados e validação
  em duas fases no host: qualquer registro malformado ou handle obsoleto
  rejeita o lote inteiro (E172) sem tocar o mundo.
- A API pública continua `ent.*`; o agente nunca vê buffers. O caminho quente
  por chamada permanece FFI até `engine profile` justificar a migração (R19).