# Fase 11 — Pesquisas futuras fora do v1

Status: **concluída em 2026-12-19** (ENG-E11/ENG-G11, ENG-11-01..08 e
sub-tarefas #627–#660).

Escopo: **somente estudos e decisões registradas**. Nenhuma implementação,
API, flag, schema ou comportamento de produção foi adicionado ao v1; os
protótipos são testes/benchmarks isolados (`#[ignore]` para medições) e as
decisões mantêm os candidatos adiados ou explicitamente fora do escopo.
Fontes: `ENGINE_VISION2.md` §3.4/3.5/3.6/3.7/3.8/6.1/6.3/13.2.

## Decisões por estudo

| Task | Decisão registrada | Evidência/protótipo | ADR |
|---|---|---|---|
| ENG-11-01 GPU opcional | Renderer software permanece único/referência; GPU adiado; hash indexado é golden, backend GPU futuro teria golden próprio se rasterizar | cenário real 2000×2000/1000 sprites 160×160 = **17,41 ms** (>16,6 ms); contrato alternativo passa, RGB igual no subset, hash RGBA difere e `Text` ausente; release 5,00 MiB sem folga | [0009](adr/0009-gpu-backend-futuro.md) |
| ENG-11-02 Host WASM | Manter Rust estático + Luau; WASM adiado; sem dependência no runtime | crate dev-only isolado `studies/wasm-host` com **wasmi 2.0.6 real**: 3/3 testes de sandbox (módulo real, ABI, allowlist `env.log`, memória 128 KiB/grow, fuel/loop, imports proibidos/WASI); host binário **1.519.104 B (1,45 MiB)**, engine+host 6,45 MiB >5 MB; grafo normal 8 crates; `run` ≈**110,8 ns/chamada**, compile ≈7,2 µs, instantiate ≈32,6 µs; Windows executado + Linux cross-check/CI; 0 caso real | [0010](adr/0010-host-wasm-futuro.md) |
| ENG-11-03 Raster multithread/pipeline | Single-thread padrão; não habilitar; fallback obrigatório | tiles disjuntos hash idêntico 1/2/3/4/8 threads, mas 0,91–0,94x em 1080p; pipeline hash igual, **1 frame latência**, 1,01x | [0011](adr/0011-raster-multithread-pipeline.md) |
| ENG-11-04 Múltiplos controladores | Manter 1 controlador/entidade; composição interna; regras de conflito/fases/mensagens documentadas para proposta futura | kit 4 controllers (119 linhas), composição única resolve cenário; conflito E300 não last-writer; **mensagens enfileiradas FIFO entregues no início do próximo tick, não reentrantes, fila 64 (E304/E305/E312)**; lifecycle/snapshot/reload (E302/E303) incluindo fila; ~32 arquivos seriam tocados | [0012](adr/0012-multiplos-controladores.md) |
| ENG-11-05 Pilha/streaming de cenas | Manter cena única + `scene.load`; adiar overlay/streaming | overlay pausa/retoma, refs entre cenas E311/E310/E312; transição incremental determinística/snapshot; cena 1000 entidades mount **0,510 ms**, snapshot 105.522 bytes; **Registry real compartilhado**: transição 1000 entidades **6,215 ms**, mesmo Arc/storage de sprites (4.096 px de asset, 1 sprite, sem recarga/dup), snapshot 129.860 bytes, hash/state determinísticos | [0013](adr/0013-pilha-streaming-cenas.md) |
| ENG-11-06 Networking | Sem rede de gameplay no v1; decisão de produto para nova fase | snapshot 22.853 bytes (~1.339 KiB/s a 60 Hz); rollback 4 ticks 3,886 ms vs tick 0,176 ms; janela 8 ≈183 KB; rollback do Bomberman diverge (estado de VM/controlador fora do snapshot), estado escalar via props é determinístico | [0014](adr/0014-networking.md) |
| ENG-11-07 Editores adicionais | Fora do v1; se houver demanda, tilemap primeiro via `TileMapSession`/`EditorTool`, depois diálogo/state machine só com schema R14 | tilemap reusa sessão/validador TOML existentes; protótipos diálogo/state machine exigem struct+validador próprios; `dialog.luau` de 31 linhas já atende o caso real | [0015](adr/0015-editores-dados-futuros.md) |
| ENG-11-08 Arte fora do v1 | Manter exclusão de pincéis complexos, filtros e PSD em camadas/outros formatos; PSD merged 8-bit é exceção limitada | lista fechada de 11 ferramentas; PSD 8-bit RGB importa, 16-bit/CMYK/.ora falham E170; paleta máx. 255 torna import aproximado; `AssetMeta` sem blend/adjustment | [0016](adr/0016-recursos-arte-v1.md) |

## Cobertura das sub-tarefas

- **ENG-11-01:** S01 limitação medida em resolução suportada; S02 Renderer
  alternativo testado atrás do contrato; S03 decisão de goldens/backend.
- **ENG-11-02:** S01 casos/auditoria de demanda; S02 limites/contratos provados
  em protótipo isolado com **wasmi 2.0.6 real**; S03 versionamento, orçamento,
  latência, tamanho de artefato/dependências e compatibilidade Linux/Windows
  registrados; decisão adiada.
- **ENG-11-03:** S01 tiles disjuntos com hash igual; S02 pipeline com latência e
  ownership explícitos; S03 política de habilitação registrada.
- **ENG-11-04:** S01 cenário e custo da composição simples; S02 regras de
  prioridade/fase/ownership e entrega ordenada de mensagens entre
  controladores; S03 lifecycle/snapshot/reload/migração incluindo filas em
  protótipo.
- **ENG-11-05:** S01 casos separados; S02 modelo de referências/escopo/limpeza;
  S03 transição incremental medida/determinística/snapshot com Registry real
  de assets compartilhado.
- **ENG-11-06:** S01 modelos co-op/competitivo/ferramentas remotas; S02
  comparação lockstep/rollback/replicação com medidas e riscos; S03 critério
  para nova fase.
- **ENG-11-07:** S01 demanda observada; S02 protótipo de interação por
  candidato; S03 sequência/limites escolhidos.
- **ENG-11-08:** S01 casos não atendidos; S02 custo/interoperabilidade/licença;
  S03 exclusão mantida e documentação sem promessa.

## Estudos detalhados

- [11-01 GPU](pesquisas/11-01-gpu.md)
- [11-02 WASM](pesquisas/11-02-wasm.md)
- [11-03 Raster paralelo/pipeline](pesquisas/11-03-raster-paralelo.md)
- [11-04 Múltiplos controladores](pesquisas/11-04-controladores.md)
- [11-05 Pilha/streaming](pesquisas/11-05-cenas-stack.md)
- [11-06 Networking](pesquisas/11-06-networking.md)
- [11-07 Editores de dados](pesquisas/11-07-editores-dados.md)
- [11-08 Arte fora do v1](pesquisas/11-08-arte.md)

## Evidências executáveis

Protótipos/medições test-only (sem tocar runtime/API de produção):

```bash
cargo test -p gfx --test phase11_renderer_studies
cargo test -p gfx --test phase11_renderer_studies --release -- --ignored --nocapture
cargo test -p gfx --test phase11_parallel_raster
cargo test -p gfx --test phase11_parallel_raster --release -- --ignored --nocapture
cargo test --manifest-path studies/wasm-host/Cargo.toml --locked
cargo run --release --locked --manifest-path studies/wasm-host/Cargo.toml --bin report
cargo check --manifest-path studies/wasm-host/Cargo.toml --target x86_64-unknown-linux-gnu --all-targets
cargo test -p app --test phase11_controllers
cargo test -p app --test phase11_scene_stream
cargo test -p app --test phase11_scene_stream --release -- --ignored --nocapture
cargo test -p app --test phase11_network
cargo test -p app --test phase11_network --release -- --ignored --nocapture
cargo test -p app --test phase11_editors
cargo test -p editor-core --test phase11_art_limits
```

Condições das medições locais (2026-12-19): AMD Ryzen 5 5600GT / Windows 11,
rustc 1.99.1, build release (`lto="fat"`, `codegen-units=1`, `panic="abort"`,
`strip=true`) para benchmarks ignorados; seeds/posições determinísticas
descritas em cada teste. Números locais não são baseline de CI (R19).

## Limites declarados

- O protótipo WASM usa runtime real **wasmi 2.0.6** em crate dev-only isolado
  (`studies/wasm-host`, lock próprio; não entra no workspace/binário da engine);
  a execução local dos testes foi no Windows e o Linux foi verificado por
  `cargo check --target x86_64-unknown-linux-gnu --all-targets` + etapa no CI
  Ubuntu/Windows (não houve WSL/Docker local para executar o binário Linux).
- O protótipo de Renderer alternativo cobre `Clear/Cam/Rect/RectB/Spr`; não
  renderiza `Text`/labels e não usa GPU real; serve para provar substituibilidade
  do contrato e divergência de hash/armazenamento.
- O protótipo de raster multithread mede faixas com spawn por frame (custo
  pessimista versus pool); conclusão é manter single-thread até haver perfil que
  justifique pool.
- O estudo de networking revelou que o snapshot atual não inclui estado mutável
  de VM/controlador Luau (rollback do Bomberman diverge), enquanto estado
  persistente em props é determinístico; isso é pré-requisito de qualquer fase
  de rede/rollback futuro.
- A medição de streaming em cenas usa o `Project` real com `assets::Registry`
  compartilhado (`Arc`/ponteiro de sprites estáveis, asset carregado uma vez);
  a política de refs/escopo/overlay continua modelo de protótipo test-only.
- Nenhuma promessa de GPU, WASM, networking, múltiplos controladores,
  streaming, editores adicionais, pincéis complexos/filtros/PSD em camadas
  aparece na documentação de release; README/ENGINE_VISION2 continuam a fonte
  do escopo v1.

## Aceite (§9 / issues #627/#628)

- Cada estudo terminou em decisão registrada (ADRs 0009–0016 e relatórios em
  `docs/pesquisas/`), sem implementação compromisso do v1.
- Somente estudos autorizados foram executados; candidatos adiados permanecem
  explícitos e não implementados.
- Verificação: `cargo test --workspace` verde (inclui os testes de estudo),
  benchmarks ignorados executados e registrados, `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo xtask arch-check` (API 50/60 inalterada; 364 arquivos de produção) e
  `cargo xtask token-budget` verdes.

> **Nota (fase 12, ADR 0017):** a decis?o de networking do ADR 0014 foi superseded; a v1 passou a incluir netcode modular opt-in (feature `net`), snapshot schema 2, input por jogador e math Q32 opcional ? ver `docs/fase12.md` e `docs/rede.md`.
