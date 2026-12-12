# Estado atual (handoff)

Atualizado: 2026-12-12. Leia antes de começar e atualize no fim da sessão.

## Onde estamos

- Fase 1 (núcleo executável) implementada e verificada no `main`: 73/73 testes, CI Ubuntu + Windows + Fedora verde.
- Docs reconciliados no PR #93. `ENGINE_BACKLOG.toon` é o snapshot de planejamento de 2026-10-16, **não** o board.
- Board real: GitHub issues/Projects. Abertas: #7, #8, #11, #17, #21, #47, #50, #82, #83, #86, #92.
- #9/#10 fechadas com evidência. #8/#47/#82/#92 têm comentário de status e seguem abertas pelos critérios/roll-up.
- #19 implementado: traits de fronteira + fakes + `SoftwareRenderer`/`Registry` reais; falta ligar o composition root (#17/#21).

## Decisões vigentes

- **TDD:** 1 issue = 1 teste que falha primeiro; implementação mínima; refactor; gates; PR com CI verde.
- **Matemática:** ponto fixo `I32F32` para a simulação (ADR 0005). Implementação e medição ficam em #50.
- **Arquitetura:** `api` só contratos; `app` é a composition root; núcleo não importa backend/ferramenta (R3/R4).
- **Board:** GitHub é a fonte; `ENGINE_BACKLOG.toon` é histórico de planejamento.

## Próxima task

**#21** — rodar a mesma suíte de contrato contra as implementações de referência e os fakes; depois #17 (composition root).
Em paralelo: #50 (implementar `Fixed` + medir) e #83 (typecheck/linha de script).

## Gaps conhecidos

- Traits existem, mas `Project` ainda usa `Raster`/`Framebuffer` concretos; falta ligar o composition root (#17/#21).
- `InputSource` e `AudioSink` só têm fakes; as capacidades de input/áudio ainda não existem.
- Snapshot cobre entidades persistentes; faltam controladores, filas, cena, tick e RNG para rollback.
- Sem record/replay; sem janela/input/áudio/física; `engine run` é headless.
- Script: sem typecheck strict; erros estruturados saem com `line = 0` (#83/#8).
- Medições de latência inicial e ponte de dados pendentes (#86/#11).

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
