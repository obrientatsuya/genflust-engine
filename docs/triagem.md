# Triagem de bugs e suporte (fase 10)

## O que pedir no report

1. Versão/commit da engine (`Cargo.toml`/`provenance.toon`) e plataforma
   (SO, arquitetura, se usou `--features desktop`/`editor`).
2. Projeto mínimo ou cena/TOML + comando exato; para jogos empacotados,
   informe se o `.pak` foi gerado com o mesmo binário e o `pak_hash` do manifest.
3. Saída esperada vs observada; erros estruturados (`code/file/line/msg/fix`).
4. Replay determinístico quando possível:
   `engine run --frames N --record --out out/in.toon` e `engine replay out/in.toon`.
5. `engine profile`/`engine bench` para performance; `engine check` para
   projetos de jogo.

## Classificação

- **P0:** perda de dados, corrupção de snapshot/pak, quebra de determinismo
  (hash diverge Linux/Windows), crash no núcleo.
- **P1:** comando CLI/MCP quebrado, diagnóstico enganoso/sem fix, regressão de
  plugin obrigatório ou editor que impede editar/salvar.
- **P2:** feature opcional, editor visual sem impacto no fluxo CLI, limite
  documentado ou melhoria de ergonomia.

## Fluxo

`Triage` → reproduzir em exemplo mínimo → labels (`phase:*`, `prio:*`,
`type:*`) → issue com aceite verificável por comando → linkar duplicatas →
implementar com teste que falha primeiro e gates (`docs/release.md`) → fechar.
Sem reprodução: pedir `engine cycle`, versão e replay; não fechar por falta de
resposta antes de 14 dias apenas se for duplicata/spam.
