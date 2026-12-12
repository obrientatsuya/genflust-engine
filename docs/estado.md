# Estado atual (handoff)

Atualizado: 2026-12-12. Leia antes de começar e atualize no fim da sessão.

## Onde estamos

- Fase 1 (núcleo executável) implementada e verificada no `main`: 73/73 testes, CI Ubuntu + Windows + Fedora verde.
- Sessão 2026-12-12 (pós-#95): #21 coberto por suíte compartilhada (`crates/contract-suite`) rodando contra fakes e `SoftwareRenderer`/`Registry`; #50 com `core::Fixed` Q16.16 implementado/medido; #86 medido em `docs/medicoes.md`; erros de script agora saem com `file`/`line` reais. Working tree com 86/86 testes locais (CI pendente).
- Docs reconciliados no PR #93. `ENGINE_BACKLOG.toon` é o snapshot de planejamento de 2026-10-16, **não** o board.
- Board real: GitHub issues/Projects. Abertas: #7, #8, #11, #17, #21, #47, #50, #82, #83, #86, #92.
- #9/#10 fechadas com evidência. #8/#47/#82/#92 têm comentário de status e seguem abertas pelos critérios/roll-up.
- #19 implementado: traits de fronteira + fakes + `SoftwareRenderer`/`Registry` reais; #21 fecha o S04 com a mesma suíte nos dois lados.
- #17 tem evidência de núcleo com passos falsos (`crates/core/tests/tick_fakes.rs`); a dívida de `Project` ainda usar tipos concretos segue registrada abaixo.

## Decisões vigentes

- **TDD:** 1 issue = 1 teste que falha primeiro; implementação mínima; refactor; gates; PR com CI verde.
- **Matemática:** ponto fixo **Q16.16** (i32) para a simulação (ADR 0005 revisado). `core::Fixed` implementado/medido; migração de `Transform`/`Velocity`/cena e `atan2` ficam para a física (#50/#47).
- **Arquitetura:** `api` só contratos; `app` é a composition root; núcleo não importa backend/ferramenta (R3/R4).
- **Board:** GitHub é a fonte; `ENGINE_BACKLOG.toon` é histórico de planejamento.

## Próxima task

**#17** — dívida do composition root: mover a montagem de `Project`/impls concretas de `cli` para `app` (ou injetar `dyn Renderer`/`dyn AssetLoader`), preservando os testes de `check`/`run`/`screenshot`.
Bloqueadas: #50 (migração de componentes/`atan2` depende da física, fase 3), #83 (exige `luau-analyze`), #11 (ponte de buffers, fase 6); #7/#47/#82/#92 são roll-ups.

## Gaps conhecidos

- Traits existem, mas `Project` (em `cli`) ainda usa `Raster`/`Framebuffer`/`Registry` concretos; a composição ainda não passa por `dyn Renderer`/`dyn AssetLoader` (#17).
- `InputSource` e `AudioSink` só têm fakes; as capacidades de input/áudio ainda não existem.
- Snapshot cobre entidades persistentes; faltam controladores, filas, cena, tick e RNG para rollback.
- Sem record/replay; sem janela/input/áudio/física; `engine run` é headless.
- Script: sintaxe/runtime/erro de tipo de binding já apontam `file`/`line` reais (`crates/script/tests/errors.rs`); análise estática strict ainda não existe (#83) e depende de `luau-analyze`.
- Medição de latência inicial registrada (#86, `docs/medicoes.md`); ponte de dados pendente (#11).
- `core::Fixed` Q16.16 existe e tem golden hash cross-OS; `Transform`/`Velocity`/cena ainda usam f32 e o snapshot ainda não foi versionado para Fixed (#50/#47).

## Verificar

```bash
cargo test --workspace
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
```

Smoke:

```bash
cd examples/hello
../../target/debug/engine.exe check
../../target/debug/engine.exe run --frames 2
../../target/debug/engine.exe screenshot --frames 2 --out out/smoke.png
```

## Como continuar

1. Ler `AGENTS.md`, este doc e `docs/agentes.md`.
2. Rodar os gates acima.
3. Escolher uma issue; escrever o teste que falha; implementar; refactor; rodar gates.
4. Atualizar este doc (data, decisões, próxima task) e a issue.
5. PR com CI verde; não fechar pai com filho aberto (roll-up).
