# AGENTS.md — <nome do jogo>

> Proposta de template para projeto de jogo. `engine new` ainda não existe; não copie este arquivo para a engine.

Engine: Genflust (320x180, paleta de 32 cores, Luau). Leia `llms.txt` antes de codar.

## Rodar

- `engine check`
- `engine run --frames N --seed S`
- `engine screenshot --frames N --seed S --out out/frame.png`

## Regras do projeto

- Só edite este projeto; não altere a engine.
- Cena = TOML (`schema = 1`); comportamento = Luau; pixels = PNG.
- Asset ausente vira placeholder e entra em `ART_TODO.md`; o agente não gera arte final.
- Determinismo: mesma seed = mesmo hash; sem relógio de parede ou aleatório não semeado.
- Erro = `code/file/line/msg/fix`; não silencie falhas.
- Uma task = um teste que falha primeiro; rode os gates antes do PR.
- Design: todo texto na tela luta pela própria existência; se a mecânica só se explica com texto, revise a mecânica ou dê uma affordance (forma, som, animação, feedback) antes de escrever texto.

## Ainda não existe (não invente)

`input.*`, `snd.*`, `scene.*`, `msg.*`, `evt.*`, `phys.*`, `juice.*`, `test --expect`, `cycle`.
