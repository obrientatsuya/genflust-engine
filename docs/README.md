# Documentação — Genflust Engine

Mapa dos documentos de engenharia. O [README](../README.md) é a porta de entrada do
repositório; a especificação completa está em [visao.md](visao.md).

## Comece aqui

| Documento | O que é |
|---|---|
| [visao.md](visao.md) | Especificação da engine: pilares, arquitetura, contratos de runtime/agente, CLI, roadmap. Fonte de verdade (`§N` = seção). |
| [../AGENTS.md](../AGENTS.md) | Regras de engenharia (R1–R21) e protocolo para quem contribui, humano ou agente. |
| [../CONTRIBUTING.md](../CONTRIBUTING.md) | Setup, checks obrigatórios, regras de arquitetura e fluxo de PR. |
| [estado.md](estado.md) | Estado atual e handoff: o que está feito, decisões vigentes, próximos passos. |
| [ambiente.md](ambiente.md) | Setup Windows/Linux, CI, typecheck vendorizado, feature `desktop`. |
| [agentes.md](agentes.md) | Protocolo de agentes: engine vs projeto de jogo, contexto e handoff. |

## Como funciona

| Documento | O que é |
|---|---|
| [nucleo-explicacao.md](nucleo-explicacao.md) | Explicação do núcleo da fase 1 (o que faz e como). |
| [nucleo-howto.md](nucleo-howto.md) | Como rodar e verificar o núcleo. |
| [design-interfaces.md](design-interfaces.md) | Design das interfaces nativas: Live View e editores. |
| [rede.md](rede.md) | Netcode modular (fase 12): transporte, STUN/ICE/TURN, DHT e snapshots. |
| [../kits/README.md](../kits/README.md) | Kits de gênero (controladores reutilizáveis fora do core). |
| [templates/AGENTS.game.md](templates/AGENTS.game.md) | Modelo de `AGENTS.md` para projetos de jogo. |

## Decisões e pesquisas

| Documento | O que é |
|---|---|
| [adr/README.md](adr/README.md) | Índice e matriz de escopo dos ADRs (0001–0017): o que está contratado, adiado ou em hipótese. |
| [adr/](adr/) | Um arquivo por decisão arquitetural. |
| [pesquisas/](pesquisas/) | Estudos da fase 11 (GPU, WASM, raster paralelo, controladores, cenas em pilha, networking, editores, arte). |

## Entrega e operação

| Documento | O que é |
|---|---|
| [release.md](release.md) | Matriz de pacotes, geração de artefatos e checklist de release. |
| [versoes.md](versoes.md) | Plataformas suportadas, versionamento, compatibilidade e licença. |
| [../CHANGELOG.md](../CHANGELOG.md) | Histórico de versões. |
| [medicoes.md](medicoes.md) | Medições de performance e orçamentos por fase. |
| [perf-report.md](perf-report.md) | Relatório de performance da máquina de desenvolvimento. |
| [agent-bench.md](agent-bench.md) | Benchmark reproduzível de agente (TOON × JSON). |
| [evidencias.md](evidencias.md) | Evidências de verificação por issue/fase. |
| [triagem.md](triagem.md) | Triagem de bugs e suporte. |
| [revisao-periodica.md](revisao-periodica.md) | Revisão periódica de API, orçamento e manutenção. |
| [fluxo-comunidade.md](fluxo-comunidade.md) | Fluxo comunitário e tarefas locais. |
| [licencas.md](licencas.md) | Licenças e inventário de dependências. |

## Relatórios de fase

Cada fase termina com um fluxo executável e verificável; o relatório registra escopo,
aceite e evidências.

| Fase | Relatório | Tema |
|---|---|---|
| 3 | [fase3.md](fase3.md) | Bomberman jogável e verificável |
| 4 | [fase4.md](fase4.md) | Contratos, diagnóstico e módulos |
| 5 | [fase5.md](fase5.md) | Contexto e Live View MVP |
| 6 | [fase6.md](fase6.md) | Juice, kits e performance medida |
| 7 | [fase7.md](fase7.md) | Editor de pixel art |
| 8 | [fase8.md](fase8.md) | Editor de VFX e Live View completo |
| 9 | [fase9.md](fase9.md) | Editor de cenas e MCP completo |
| 10 | [fase10.md](fase10.md) | Distribuição (`.pak`, release, SIMD) |
| 11 | [fase11.md](fase11.md) | Pesquisas futuras fora do v1 |
| 12 | [fase12.md](fase12.md) | Netcode modular, plugins nativos e matemática opcional |

## Arquivo

| Documento | O que é |
|---|---|
| [arquivo/ENGINE_BACKLOG.toon](arquivo/ENGINE_BACKLOG.toon) | Snapshot histórico do planejamento (2026-10-16). **Não** é o board; issues ficam no GitHub. |

## Documentos na raiz

| Documento | O que é |
|---|---|
| [../README.md](../README.md) | Visão geral, início rápido, CLI, arquitetura. Também em [português](../README.pt-BR.md). |
| [../AGENTS.md](../AGENTS.md) | Regras e protocolo de engenharia. |
| [../llms.txt](../llms.txt) | Contexto L0 compacto para agentes (dentro de projetos de jogo, `engine new` gera um próprio). |
| [../CONTRIBUTING.md](../CONTRIBUTING.md) | Como contribuir. |
| [../CHANGELOG.md](../CHANGELOG.md) | Histórico de versões. |
| [../SECURITY.md](../SECURITY.md) | Como relatar vulnerabilidades. |
| [../CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) | Código de conduta. |
| [../DESIGN.md](../DESIGN.md) · [../PRODUCT.md](../PRODUCT.md) | Sistema visual e briefing de produto das interfaces (artefatos da ferramenta Impeccable). |
| [../LICENSE](../LICENSE) | Licença MIT. |
