# Rodar e verificar (fase 1)

Pré-requisito: toolchain e CI local em `docs/ambiente.md`.

## 1. Instalar o binário (uma vez)

```bash
cargo install --path crates/app    # deixa `engine` no PATH (~/.cargo/bin)
```

Sem instalar, equivale a: `cargo run --bin engine -- <comando>`.

## 2. Rodar dentro da pasta do projeto

O comando funciona onde existe `engine.toml` (ex.: uma pasta de jogo, ou `examples/hello`).
O jogo de referência da fase 3 é `examples/bomberman`; valide com `check`, `run`, `screenshot` e `replay`.

```bash
cd examples/hello

engine check                                  # valida config, cena, script e assets
engine run --frames 60 --seed 42              # roda headless; silêncio = sucesso
engine state                                  # projeção read-only do mundo
engine state --filter tag:player              # tag:x | name:y | id:N
engine state --full --format text             # detalhes + saída humana
engine run --frames 60 --log                  # grava eventos em out/log.jsonl
engine log                                    # consulta a trilha
engine log --filter kind:entity_spawned       # kind:x | tick:N | tick:a-b
engine run --frames 60 --record                # grava inputs em out/inputs.jsonl + inputs.toon
engine replay out/inputs.toon                  # reaplica com a seed e confere o hash
engine replay out/inputs.toon --seed 42        # seed precisa bater com o transcript (E108)
engine filmstrip --frames 0,10,20 --out out/strip.png  # um PNG com os frames lado a lado
engine ascii --frame 20                        # frame em texto 64x18
engine screenshot --frames 30 --overlay --out out/debug.png  # grade/IDs/contadores
engine profile --frames 120                    # ms por fase (barrier/tick/raster/hash)
engine bench --frames 300                      # fps headless + hash final
engine diff out/a.png out/b.png --out out/diff.png  # percentual/bbox + PNG destacado
engine screenshot --frames 60 --seed 42 --out out/demo.png
```

Janela pixel-perfect (feature opcional; não entra no build headless):

```bash
cargo run -p app --features desktop -- run --window
```

O binário instalado sem a feature responde `E105` com a correção. Feche a janela para encerrar; o loop roda o tick a ~60 Hz e apresenta o framebuffer indexado via `window_buffer`.

Opções de pacing/medição:

```bash
cargo run -p app --features desktop -- run --window --vsync on  --stats
cargo run -p app --features desktop -- run --window --vsync off
cargo run -p app --features desktop -- run --window --frames 180 --stats
```

`--vsync on` limita o loop ao próximo tick (softbuffer não expõe vsync de hardware); `off` roda sem espera, ainda tickando a 60 Hz. `--stats` imprime ao fechar: `frames`, `ticks`, `dropped`, `tick_avg`, `present_avg` e `fps`. `--frames N` auto-fecha depois de N ticks (útil para medir sem interação).

Saídas esperadas:

- `check` → `check: ok` (exit 0). Placeholders aparecem como aviso, nunca erro:
  ```
  missing_assets[2]{name}:
    coin
    player_idle
  ```
- `run` → nada (exit 0). Falha = tabela `errors[N]{code,file,line,msg,fix}` (exit 1).
- `screenshot` → PNG 320×180 em `out/` (criado se faltar).

## 3. Ações de input

`engine.toml` pode mapear ações para teclas físicas:

```toml
[input]
jump = ["space", "z"]
left = ["a", "left"]
right = ["d", "right"]
```

No Luau: `input.down("jump")`, `input.pressed("jump")`, `input.released("jump")` e `input.axis("left", "right")`. Teclas cruas continuam válidas; uma ação tem precedência sobre uma tecla de mesmo nome. Direção oposta pressionada ao mesmo tempo resulta em eixo 0.

## 4. Verificar a entrega (na raiz do repositório)

```bash
cargo test --workspace        # contratos do mundo + determinismo
cargo xtask arch-check        # [R1](../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança): nenhum arquivo >300 linhas
cargo xtask token-budget
```

O CI roda exatamente isso em ubuntu-latest + windows-latest, mais `fmt --check` e `clippy -D warnings`.

## Erros comuns

| Código | Causa | Correção |
|---|---|---|
| `E020` | rodou fora da pasta do projeto (sem `engine.toml`) | `cd` para a pasta do jogo |
| `E050` | erro no `main.luau` (sintaxe ou runtime) | a mensagem aponta a linha; corrija e rode de novo |
| `E052` | typecheck strict (`luau-analyze`) encontrou erro de tipo | corrija a linha apontada; lints não falham o check |
| `E026` | `luau-analyze` vendorizado não encontrado | rode do repositório ou defina `LUAU_ANALYZE` para o binário 0.750 |
| `E027` | `luau-analyze` não executou/terminou | confira o binário em `tools/luau-analyze/` e as permissões |
| `E010` | handle obsoleto (`ent.kill`/consulta após remoção) | use o handle do ciclo de vida atual |
| `E016` | `ent.new`/`ent.kill` chamado em `draw()` | mova para `update()`/`load()` ([R9](../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança)) |
| `E028` | ação de input inválida no `[input]` | use `lower_snake_case` e ao menos uma tecla |
| `E103` | não conseguiu gravar o PNG | verifique permissões do diretório de `--out` |
| `E106` | filtro de `state` inválido/sem entidade | use `tag:x`, `name:y` ou `id:N` de uma entidade ativa |
| `E107` | log ausente/corrompido ou falha de arquivo | rode `engine run --log`; confira `out/log.jsonl` |
| `E108` | transcript de replay ausente/invalido ou seed/frames divergentes | gere com `engine run --record` e use a mesma seed |
| `E109` | hash do replay diferente do gravado | confira seed, assets e versao do codigo; regere o transcript |
| `E110` | frame/filmstrip invalido | use `engine filmstrip --frames 0,10,20` em ordem crescente ou `engine ascii --frame N` |
| `E111` | diff com PNG invalido ou dimensoes diferentes | compare dois screenshots do mesmo projeto/tamanho |

Onde ficam os testes: `crates/ecs/tests/world.rs` (contratos do mundo) e `crates/app/tests/determinism.rs` (mesma seed → mesmo hash).
