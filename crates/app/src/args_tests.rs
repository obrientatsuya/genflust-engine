//! Testes do parser de argumentos (separados para manter `args.rs` <= 300 linhas).

use super::*;

fn cmd(args: &[&str]) -> Result<cli::Cli, ExitCode> {
    parse(args.iter().map(|s| s.to_string()))
}

#[test]
fn positional_equal_to_command_name_never_reclassifies_command() {
    let new = cmd(&["new", "run"]).unwrap();
    assert!(matches!(new.command, cli::Command::New));
    assert_eq!(new.name.as_deref(), Some("run"));
    assert!(matches!(
        cmd(&["eval", "run"]).unwrap().command,
        cli::Command::Eval
    ));
    assert!(matches!(
        cmd(&["docs", "why"]).unwrap().command,
        cli::Command::Docs
    ));
    assert!(matches!(
        cmd(&["snapshot", "save", "run"]).unwrap().command,
        cli::Command::Snapshot
    ));
}

#[test]
fn help_flag_after_command_is_help_not_unknown_flag() {
    let code = match cmd(&["run", "--help"]) {
        Ok(_) => panic!("--help deve sair com sucesso sem montar Cli"),
        Err(code) => code,
    };
    assert!(code == ExitCode::SUCCESS, "--help deve ser exit 0");
    assert!(cmd(&["github"]).is_err()); // comando desconhecido continua exit 2
}
