# ENG-11-07 — Editores adicionais de dados (pesquisa)

**Escopo:** future; nenhum editor novo de produção no v1.
**Decisão (ADR 0015):** manter editores adicionais fora do v1; se houver
demanda, priorizar tilemap via contrato `EditorTool`/CLI, depois reavaliar
diálogo/state machine.
**Evidências:** `crates/app/tests/phase11_editors.rs`; auditoria de
`examples/`, `kits/`, `editor-core` e `editor-gpui`.

## S01 — Demanda observada

- `maps/*.toml`: 1 exemplo (`examples/tileset/maps/level.toml`); já existe
  validação compartilhada `assets::TileMap`, `TileMapSession` em `editor-core`
  (criar/abrir/pintar célula/autotile/salvar atômico/reabrir) e render
  `gfx.tilemap`, mas **não** há comando `engine edit map` nem UI dedicada.
- `scenes/*.toml`: 3 exemplos; editor de cenas existe (fase 9).
- `vfx/*.toml`: 1 exemplo; editor de VFX existe (fase 8).
- diálogo: existe apenas como controlador Luau de 31 linhas em `kits/gameplay`
  (`dialog.luau`, props escalares), sem schema TOML de conteúdo/diálogo.
- state machine: comportamento em Luau/controladores (`dialog.luau` etc.);
  nenhum TOML de estados/transições no repositório.
Não há frequência/demanda demonstrada além dos exemplos; qualquer editor novo
exige protótipo de interação e aprovação de escopo.

## S02 — Protótipos de interação (test-only)

- **Tilemap (menor custo):** `tilemap_candidate_reuses_existing_session_validator_and_toml_save`
  abre `TileMapSession`, pinta célula, salva, reabre e valida com
  `assets::load_tilemap`; rejeita tile fora do tileset E153. Reutiliza fonte
  TOML/validador/runtime existentes; só falta exposição CLI/UI.
- **Diálogo:** protótipo TOML `schema/node/text/next/choice`, edita texto,
  salva/reabre roundtrip e valida IDs/alvos; precisou criar struct e validador
  próprios (não existe schema compartilhado em produção). Custo futuro: definir
  schema único (R14) + runtime/validação + editor; ganho visual duvidoso frente
  a texto/kit atual.
- **State machine:** protótipo TOML `state + [[transition]] from/trigger/to`,
  edita transição, salva/valida e simula; detecta trigger duplicado/estado
  ausente. O controlador `dialog.luau` de 31 linhas já cobre o caso real sem
  linguagem nova; adotar TOML exigiria schema/runtime/editor adicionais.
Todos mantêm o TOML como fonte e validação explícita, sem nova linguagem
obrigatória.

## S03 — Sequência e limites escolhidos

1. **Tilemap primeiro** (se houver demanda): expor edição via `EditorTool`
   (`api::EditorTool`/`EditorToolHost`) e/ou CLI usando `TileMapSession`; sem
   schema novo.
2. **Diálogo/state machine:** ficam fora até existir projeto com demanda real e
   schema textual definido uma vez em `schema` (R14) com validação compartilhada
   por runtime/check/editor; não criar editor visual que introduza segunda fonte.
3. **Fora do escopo:** editor de mundo multi-camada/WFC, linguagem visual
   obrigatória, segundo cadastro de tarefas/estado; extensões devem usar o
   contrato `EditorTool` existente.
Nenhum editor implementado no v1 sem aceite de escopo específico.
