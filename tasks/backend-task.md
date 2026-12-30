# Task: Backend / SCRIPTORIUM: paleta headless e tema do Live View em PRETO E BRANCO (crates/live)

> Paper: Backend TDD Engineer (skill `dev-backend`). Repo: `C:/Users/Administrator/Documents/genflust-engine`, branch
> `eng/ui-tecno-medieval` (local; sem push). Leitura obrigatoria antes de agir, nesta ordem:
> 1. `C:/Users/Administrator/empresa/dev-team/AGENTS.md` (STRICT TDD PROTOCOL) e `dev-team/agents/backend/AGENTS.md` (seu papel; contexto enxuto);
> 2. `genflust-engine/AGENTS.md` (R1..R21 do repo);
> 3. `IMPLEMENTATION_PLAN.md`, `ACCEPTANCE_CRITERIA.md` (AC-1, AC-2, AC-8), `TEST_STRATEGY.md` (secao 3), `contracts/ui-contracts.md` (secao 3);
> 4. `crates/live/src/palette.rs`, `crates/live/src/theme.rs`, `crates/live/src/render*.rs`, testes em `crates/live/tests/` e `crates/app/tests/` que citam tema/paleta.
> Skills (4, contexto enxuto: leia no maximo a da etapa): `tdd` (ciclo RED->GREEN->REFACTOR), `vitest` NAO se aplica (Rust), use `api-testing`/`database-testing` so se
> a etapa pedir. Seus testes sao `cargo test`.
> Contexto: o Frontend (em paralelo) cuida de `crates/editor-gpui` e docs de UI. Voce cuida SO de `crates/live/**` (+ ajuste de testes em `crates/app/tests/**`
> se quebrarem por causa da cor). Commits pequenos, `git add` SO dos seus caminhos (NUNCA `git add -A`), branch `eng/ui-tecno-medieval`. Sem push.

## Objetivo

Trocar a paleta headless de 32 indices (`LIVE_PALETTE`) para os valores acromaticos (preto e branco) da tabela do contrato (secao 3),
manter o contrato de indices/roles e o tema default, garantir contraste e regenerar o que depender de cor, com TDD e evidencia real.

## Passos

### 1. RED: teste de contrato da paleta
Crie `crates/live/tests/ui_palette.rs` (ou dentro do modulo se o crate nao tiver harness; prefira `tests/`) afirmando:
- `LIVE_PALETTE.len() == 32`; cada `Rgba` tem r == g == b (acromatico) e bate com a tabela do contrato (secao 3; compare `(r<<16)|(g<<8)|b` com os hex do contrato);
- `Theme::default().contrast_warnings()` e vazio; `Theme::builtin("default")`, `"high_contrast"`, `"neon"` resolvem e usam indices da mesma paleta (todos acromaticos);
- pares do default (text/muted/accent/ok/error/change/new contra bg) com contraste >= 4.5:1 (use `Theme::contrast_ratio` se pub, senao replique a conta no teste).
Rode `cargo test -p live --test ui_palette` ANTES de mudar a paleta e salve a saida (deve falhar nos indices coloridos atuais). RED pelo motivo certo.

### 2. GREEN: paleta P/B
- `crates/live/src/palette.rs`: trocar os 32 valores pelos do contrato (mesmos papeis por indice; comentarios atualizados; sem hex cromatico). 
- Ajuste `theme.rs` so se necessario (indices do default ficam; nao mudar API publica nem ids de tema).
- `cargo test -p live --test ui_palette` verde.

### 3. Regressao de quem depende da cor
- Rode `cargo test -p live` e `cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra` (e `cargo test` completo se der tempo/duvida).
- Se algum teste/fixture falhar por hash de PNG/bytes de cor: confirme que o diff e SO de cor (mesmas dimensoes/layout/contagem) e regenere pelo mecanismo oficial
  do repo (`GEN_FIXTURE=1`, ver `docs/estado.md` / comentarios do fixture) ou ajuste a expectativa de cor no teste; registre no evidence exatamente o que mudou e por que.
- Se algo falhar por motivo diferente de cor, PARE e reporte (nao mexa no arquivo do Frontend).
- Rode `cargo run -p app --features editor -- live --out` (se o comando headless existir nessa forma; ver `docs/design-interfaces.md` secao 5/8) com um projeto de
  exemplo e registre o PNG determinístico gerado (caminho + tamanho), confirmando mesma dimensao 640x360 e layout.

### 4. Gates e evidencia (cole saida real em `evidence/backend-live-bw.md`)
```
cargo test -p live
cargo test -p app --test phase8 --test phase5_runtime --test phase6_extra
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo xtask arch-check
cargo xtask token-budget
cargo test            (workspace, se couber no tempo; se nao, diga no evidence)
```
Estrutura da evidencia: Tarefa, testes criados/alterados, RED (comando+saida real), GREEN, REFACTOR, resultado final (contagem), limitacoes.

## Proibido
- Implementar antes do teste; enfraquecer/apagar teste para passar; alegar que passou sem rodar; push/PR/release.
- Cor cromatica em qualquer indice; mudar a ORDEM/significado dos indices (contrato de temas/plugins); mudar API publica de temas sem justificar (R16).
- Mexer em `crates/editor-gpui/**`, `site/**`, runtime/jogo, paleta de arte do projeto; `git add -A`; dependencia nova.
- Regenerar golden/fixture que nao depende de cor.
