# Banner ASCII no CLI (2026-12-29)

Pedido do dono: "adiciona essa ascii art no cli sem quebrar". Arte fornecida pelo dono (esfera/globo em
`- . :` e espaco, 46 linhas, largura maxima 77 colunas, sem espaco a direita).

## O que mudou

- `crates/app/src/banner.rs` (novo): `BANNER` (arte do dono), `USAGE` (linha de uso movida de
  `args_flags.rs`, agora com `banner|help` no fim), `print_help` (`engine --help`/`-h`/`help`: banner + uso em
  stdout, exit 0), `print_banner` (`engine banner`: so a arte em stdout, exit 0) e teste unitario
  (ASCII 7-bit, so espaco/`-`/`.`/`:`, sem espaco a direita, <= 77 colunas, >= 40 linhas).
- `crates/app/src/args.rs`: no inicio do parse, `--help`/`-h`/`help` -> help (exit 0) e `banner` -> arte (exit 0);
  sem comando continua exit 2 com "missing command" + uso no stderr, e agora o banner tambem vai para o stderr
  (stdout continua vazio: contrato de erro inalterado).
- `crates/app/src/args_flags.rs`: `usage()` imprime `banner::USAGE` (arquivo continua <= 300 linhas, R1).
- `crates/app/src/main.rs`: `mod banner;`.
- `llms.txt`: linha `# Ajuda: ...`.
- `crates/app/tests/cli.rs`: 3 testes e2e novos (help em stdout exit 0 para `--help`/`-h`/`help`; `banner` puro
  exit 0; sem comando = exit 2, stdout vazio, banner+missing command+usage no stderr).

## RED -> GREEN

RED: `cargo test -p app --test cli help_flag` falhou antes de implementar (`--help` era "unknown flag", exit 2).
GREEN: `cargo test -p app --test cli` -> 20 passed, 0 failed.

```
cargo test -p app --test cli                          -> 20 passed
cargo test -p app --no-run                            -> compila (unit tests do binario incluem banner::tests)
cargo fmt --check                                     -> ok
cargo clippy --all-targets -- -D warnings             -> ok
cargo xtask arch-check                                -> ok
cargo xtask token-budget                              -> ok
engine --help | head -12                              -> banner + "engine <run|...|banner|help> [flags] [args]"
engine banner | wc -l                                 -> 46 linhas, exit 0
engine (sem args) -> exit 2, stdout 0 bytes, stderr com banner + missing command + usage
```

Nada do contrato antigo mudou: `--help`/`help`/`banner` antes eram erro de uso (exit 2) e agora sao comandos
imediatos (exit 0, stdout); os demais comandos, flags, saidas estruturadas e exit codes ficaram intactos.
