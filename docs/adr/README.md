# ADRs — decisões da engine

Fonte de verdade: [visao.md](../visao.md) (`§N` = seção). Um ADR registra uma decisão; a **matriz de escopo** abaixo separa **contratado** de **hipótese**. Em conflito, o doc vence.

| ADR | Assunto | Status |
|---|---|---|
| [0001](0001-contratos-deterministicos.md) | Tick, mutação/observação e condições de replay | Aceito ([§3.2](../visao.md#32-fluxo-de-um-frame), [§4.3](../visao.md#43-verificação-provar-que-funciona)) |
| [0002](0002-superficie-publica.md) | Superfície pública inicial (~60 funções) | Aceito ([§2.2](../visao.md#22-minimalismo), [§5](../visao.md#5-referência-rápida-de-comandos-cli), [R16](../../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança)) |
| [0003](0003-escopo-jogo-referencia.md) | Escopo do primeiro jogo (fase 3) | Aceito ([§9](../visao.md#9-roadmap), [§10](../visao.md#10-backlog-e-organização-gratuito-minimalista)) |
| [0004](0004-decisoes-pendentes.md) | Hipóteses com experimento e critério | Em aberto (H1/H2 decididos; H3/H4 em aberto) |
| [0005](0005-matematica-ponto-fixo.md) | Matematica deterministica: ponto fixo Q16.16 | Aceito (nucleo implementado/medido; migracao de componentes na fase 3) |
| [0006](0006-ponte-rust-luau.md) | Ponte Rust-Luau: FFI por chamada vs buffers | Aceito (FFI na fase 1/2; buffers na fase 6) |
| [0007](0007-bomberman-fase-3.md) | Jogo de referencia da fase 3: Bomberman | Aceito (substitui o ADR 0003) |
| [0008](0008-editor-gpui.md) | UI do editor de pixel art/VFX: GPUI | Aceito (decisão do dono em 2026-12-14) |

## Matriz de escopo

| Assunto | Decisão vigente | Status |
|---|---|---|
| Ordem do tick (8 fases, barreira, entrega no próximo tick) | [§3.2](../visao.md#32-fluxo-de-um-frame) | **Contratado** |
| Timestep fixo 60Hz, RNG semeado, inputs gravados, golden hashes nos 2 SOs | [§3.6](../visao.md#36-performance-extremamente-veloz), [§4.3](../visao.md#43-verificação-provar-que-funciona), [R7](../../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança) | **Contratado** |
| Observação (Live View/log/MCP) nunca altera a simulação | [§3.9](../visao.md#39-comunicação-mensagens-dirigidas-e-eventos), [R9](../../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança) | **Contratado** |
| Identidade única `ent`, componentes opcionais, 1 controlador/entidade | [§3.7](../visao.md#37-modelo-de-mundo-cenas-e-entidades-compostas)–[§3.8](../visao.md#38-controladores-reutilizáveis-e-presets) | **Contratado** |
| Cena/TOML, comportamento/Luau, pixels/PNG; CLI e editor com o mesmo carregador | [R15](../../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança), [§3.7](../visao.md#37-modelo-de-mundo-cenas-e-entidades-compostas) | **Contratado** |
| API ~60 funções; adicionar exige remover/justificar; sem sinônimos | [§2.2](../visao.md#22-minimalismo), [R16](../../AGENTS.md#1-regras-duras-violou--rejeitar-a-mudança) | **Contratado** |
| Módulos opcionais (juice/phys/snd) não poluem a API básica nem o L0 | [§3.5](../visao.md#35-plugins-tudo-que-quiser-carregar), [§5](../visao.md#5-referência-rápida-de-comandos-cli) | **Contratado** |
| Jogo de referência na fase 3, antes de plugins/editores amplos | [§9](../visao.md#9-roadmap), [§10](../visao.md#10-backlog-e-organização-gratuito-minimalista) | **Contratado** |
| `scene.load`/`msg.send`/`evt.emit`/`attach`/`detach` (assinaturas finais após validar) | [§5 `[p]`](../visao.md#5-referência-rápida-de-comandos-cli) | **Hipótese** |
| Ponte Rust-Luau por buffers SoA | [ADR 0006](0006-ponte-rust-luau.md) | **FFI na fase 1/2; buffers contratados para a fase 6** |
| Matematica: ponto fixo Q16.16 (nucleo implementado/medido; migracao de componentes na fase 3) | [ADR 0005](0005-matematica-ponto-fixo.md) | **Aceito** |
| `luau-jit`/`@native` por função quente | [§3.6-B](../visao.md#36-performance-extremamente-veloz) | **Hipótese → ADR 0004** |
| UI do editor: GPUI (Zed) | [ADR 0008](0008-editor-gpui.md) | **Aceito** (egui/dogfooding descartados) |
| Múltiplos controladores; empilhamento de cenas; ossos; plugins nativos dinâmicos; GPU raster; editor de cenas; tilemaps/diálogos no editor | [Fora do MVP → AGENTS §10](../../AGENTS.md#10-escopo-e-fases-9-11-13); networking agora via ADR 0017 | **Adiado** (rede fora desta lista) |

## Fase 11 — pesquisas futuras (decisões registradas em 2026-12-19)

| ADR | Assunto | Status |
|---|---|---|
| [0009](0009-gpu-backend-futuro.md) | Backend GPU opcional | Adiado (fora do v1) |
| [0010](0010-host-wasm-futuro.md) | Host WASM para plugins | Adiado (fora do v1) |
| [0011](0011-raster-multithread-pipeline.md) | Raster multithread/pipeline | Não habilitar (single-thread padrão) |
| [0012](0012-multiplos-controladores.md) | Múltiplos controladores independentes | Adiado (1 controlador/entidade) |
| [0013](0013-pilha-streaming-cenas.md) | Pilha/streaming de cenas | Adiado (cena única) |
| [0014](0014-networking.md) | Networking de gameplay | Superseded pelo ADR 0017 (fase 12) |
| [0015](0015-editores-dados-futuros.md) | Editores adicionais de dados | Fora do v1 |
| [0016](0016-recursos-arte-v1.md) | Arte fora do v1 (pincéis/filtros/PSD camadas) | Exclusão mantida |
| [0017](0017-rede-plugins-math-opcional.md) | Netcode modular, plugins nativos, math Q32 opcional e orcamento | Aceito/implementado (substitui 0014; v1.1 sem teto rigido 5 MB) |
