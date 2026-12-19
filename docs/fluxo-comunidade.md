# Fluxo comunitário e tarefas locais (fase 5)

A engine não é acoplada a um único board. A identidade de tarefa continua
explícita e opcional:

1. `task = "..."` em `engine.toml`;
2. primeira linha de `TASK.md`;
3. variável `ENGINE_TASK`.

`engine status`, `engine resume` e a telemetria local usam essa identidade. O
`engine board` é um **adapter de leitura** que expõe o trabalho local em
colunas kanban determinísticas:

- Formato Backlog.md: arquivos Markdown em `backlog/tasks/*.md` com
  frontmatter `id`, `title`, `status` (`todo`/`in progress`/`done`). O board
  normaliza os status para `todo`, `doing`, `done`.
- Fallback: `BACKLOG.md` ou `TASKS.md` com checkboxes e seções
  `Todo`/`Doing`/`Done`.
- Sem arquivos de tarefa, a tarefa atual (identidade acima) vira um cartão
  `doing`.
- A última entrada do diário da sessão (`out/session.jsonl`) para a tarefa é
  anexada em `last` (por exemplo `check ok`, `test fail`).

```bash
engine board                         # TOON: totals[coluna,cards] + cards[...]
engine board --format json           # mesma projeção em JSON
engine board --out out/kanban.md     # kanban Markdown determinístico
```

## Avaliação do adapter Backlog.md (#359)

Implementado como adaptador somente-leitura no `app` (sem nova dependência):
o formato de arquivos Markdown/frontmatter do Backlog.md é lido diretamente e
o resultado é exposto como projeção kanban (`#360`). A escrita bidirecional
não foi adotada: ela criaria um segundo cadastro de tarefas e acoplaria o
engine a uma ferramenta externa. Quem usa Backlog.md continua editando as
tarefas na ferramenta e usa `engine board`/`engine status` como visão.

## Fluxo sugerido para a comunidade (#361)

1. Abra uma issue ou crie uma tarefa no board local com critério verificável
   por comando (ex.: `engine cycle` ou `engine test --expect`).
2. Registre a tarefa (`engine.toml task`, `TASK.md` ou `ENGINE_TASK`) e rode
   `engine resume` / `engine board` para orientar o agente.
3. Implemente com `engine cycle` antes de fechar; use `engine check` e
   `engine docs`/`examples` sob demanda.
4. Ative `engine telemetry on` se quiser medir ciclos/erros localmente
   (`engine telemetry export`); nada é enviado automaticamente.
5. Abra um PR com o resultado de `cargo test --workspace`, `cargo xtask
   arch-check` e `cargo xtask token-budget`; o CI Linux/Windows é o árbitro.

Limites: `engine board` não cria/edita/completa tarefas e não substitui o
GitHub Projects/Issues; o adapter lê Backlog.md e checklists Markdown.
