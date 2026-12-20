# ENG-11-05 — Pilha e streaming de cenas (pesquisa)

**Escopo:** future; MVP continua com uma cena ativa e `scene.load` validado.
**Decisão (ADR 0013):** manter cena única no v1; pilha/streaming adiados.
**Evidências:** `crates/app/tests/phase11_scene_stream.rs`; exemplos do repo.

## S01 — Casos de uso separados

| Caso | Requisito | Custo/observação |
|---|---|---|
| Overlay de pausa | manter cena base viva e pausada, foco/input no overlay, retomar sem recarregar | menor custo; precisa escopo de input, pausa da simulação base e UI |
| Streaming de mundo/regiões | carregar/descarregar partes incrementalmente na barreira, assets compartilhados, memória limitada | alto custo: identidade de cena, refs entre cenas, ownership de assets, save/snapshot e diagnóstico |
| Cenas aditivas (fundo + gameplay + HUD) | múltiplas cenas ativas simultâneas, comunicação e relações explícitas | alto custo: escopo de mensagens, colisão/ordem entre cenas, UI |

Os exemplos atuais (`examples/hello`, `bomberman`, `tileset`) usam uma cena por
execução; `bomberman` usa `scene.load` para recarregar a mesma cena. Não há
demanda observada para pilha/streaming.

## S02 — Referências entre cenas (modelo)

Regras do protótipo test-only `SceneStack`:
- identidade lógica é `(scene_id, key)`; handles de runtime nunca cruzam cenas;
- relação espacial/mensagem entre cenas é proibida por padrão (`E311`); se um
  dia existir, precisa de escopo explícito (não implícito);
- ao descarregar uma cena: entidades/listeners/queues removidos; mensagens
  pendentes descartadas com diagnóstico `E312`; referência a cena removida
  falha `E310` (não mantém handle ativo inválido);
- única persistência entre cenas é estado de sessão explicito e serializável
  (`scene.set/get` escalar);
- foco/pausa explícitos; overlay pausa simulação base e retoma no unload.

Testes passam para overlay/pausa/limpeza e rejeição de rotas entre cenas.

## S03 — Transição incremental e medição

Protótipo de transição valida a cena seguinte antes da barreira, preserva
sessão, compartilha assets por refcount (asset já carregado não recarrega) e
produz hash determinístico igual em duas execuções; snapshot restaura stack,
cenas, filas e sessão.

Medição real (`measure_core_scene_mount_for_incremental_transition`, release,
Windows/Ryzen 5 5600GT, 2026-12-19): cena TOML com 1000 entidades
(`template_len=89.521` bytes), `core::Scene::from_toml` + `mount` =
**0,518 ms**; snapshot do mundo = **105.522 bytes**; assets compartilhados
recarregados = **0** no modelo de refcount. Custo de carga incremental é baixo
para 1000 entidades, mas o custo de contrato (referências/escopo/snapshot/
editor/L0) é o que justifica adiar.

## Decisão

Manter uma cena ativa no v1 e `scene.load` como única transição. Reabrir apenas
com projeto real que exija overlay pausado ou streaming, ADR próprio, protótipo
com replay/snapshot determinístico em Linux+Windows e orçamento de memória/carga
medido; nenhuma API nova agora.
