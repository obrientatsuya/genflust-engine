# QA_REPORT: <projeto> / <feature ou task>

> Modelo do Reviewer. Copie para a raiz do repo do projeto. Veredito na primeira linha.

## Veredito

<APROVADO | REPROVADO> em <AAAA-MM-DD HH:MM>. Revisor: Reviewer (agente independente).

## Escopo auditado

- Task(s): `tasks/backend-task.md`, `tasks/frontend-task.md`
- Diff/commits: <base..head, SHAs>
- Criterios: `ACCEPTANCE_CRITERIA.md` (AC-1..AC-n)

## Evidencias conferidas

| Item | Fonte | Conferido? | Observacao |
|---|---|---|---|
| RED existe e falhou pelo motivo certo | `evidence/backend-<task>.md` | sim/nao | |
| GREEN real (rodado de novo) | comando: `<comando>` | sim/nao | <saida resumida> |
| Ordem teste -> implementacao no git | `git log --name-status <base..head>` | sim/nao | |
| Suite completa | comando: `<comando>` | sim/nao | passed/failed |
| Regressao | comando: `<comando>` | sim/nao | |
| Contrato frontend/backend | `contracts/` + testes de contrato | sim/nao | |
| Mutation testing (modulo critico) | comando: `<comando>` | sim/nao | score / mutantes sobreviventes |
| Acessibilidade | axe/teclado | sim/nao/na | |
| Seguranca | skill security-review | sim/nao/na | |
| Performance | skill performance-testing | sim/nao/na | |

## Cobertura dos criterios

| Criterio | Teste que prova | Status | Observacao |
|---|---|---|---|
| AC-1 | <arquivo::teste> | comprovado / lacuna | |
| N-1 | | | |
| E-1 | | | |

## Achados

| # | Severidade | Arquivo:linha | Achado | Como reproduzir | Dono |
|---|---|---|---|---|---|
| 1 | critico/alto/medio/baixo | | | | Backend/Frontend |

## Teste exploratorio

- Charter: <frase "explorar X com Y para descobrir Z">
- Tempo: <minutos>
- Passos e resultado: <o que fez, o que achou>
- Convertido em teste? <sim/nao, arquivo>

## Lacunas e limitacoes conhecidas

- <o que nao foi coberto e por que>

## Correcoes obrigatorias (se REPROVADO)

1. <correcao concreta, dono, arquivo/criterio>
2. ...
