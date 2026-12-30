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
