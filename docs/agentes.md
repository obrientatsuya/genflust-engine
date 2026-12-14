# Agentes: engine vs projeto de jogo

## Dois níveis

1. **Engine (este repositório):** `AGENTS.md` = regras de contribuição; `docs/estado.md` = handoff atual; `docs/agentes.md` = este protocolo.
2. **Projeto de jogo:** `AGENTS.md` próprio (<1k tokens), gerado por `engine new` (inclusive com `--template`); `llms.txt` = L0 da API. O jogo não copia as regras internas da engine.

`llms.txt` é a referência curta para quem **usa** a engine. `AGENTS.md` é para quem **desenvolve** a engine.

## Protocolo de sessão

- Ler `AGENTS.md` → `docs/estado.md` → `docs/agentes.md`.
- Rodar os gates antes de mudar código.
- Escolher uma issue; escrever o teste que falha; implementar; refactor; rodar gates.
- Não inventar API, flag, comando ou formato: consultar `ENGINE_VISION2.md` e `llms.txt`.
- Atualizar `docs/estado.md` e a issue no fim; PR com CI verde.
- Fechar pai só com filhos concluídos (roll-up).

## Template

`docs/templates/AGENTS.game.md` é uma proposta para o segundo `AGENTS.md`; `engine new` gera o arquivo real e os templates de kit ficam em `crates/app/src/templates.rs`.
