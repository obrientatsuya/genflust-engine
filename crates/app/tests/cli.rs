//! Testes de CLI de ponta a ponta (ENT-01-16-S01/S04, ENT-01-17-S03):
//! stdout/stderr/exit code/artefatos do binário `engine`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn engine() -> &'static str {
    env!("CARGO_BIN_EXE_engine")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-cli-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn hello() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(|p| p.parent())
        .expect("app em crates/app")
        .join("examples")
        .join("hello")
}

#[test]
fn check_ok_on_example() {
    let out = Command::new(engine())
        .args(["check"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("check: ok"), "veio: {stdout}");
    assert!(stdout.contains("missing_assets"), "aviso de arte visível");
}

#[test]
fn missing_project_is_structured_error() {
    let dir = scratch("semprojeto");
    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E020"), "erro estruturado com código: {err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn unknown_flag_is_usage_error() {
    let out = Command::new(engine())
        .args(["run", "--bogus"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn corrupt_asset_is_effective_error_not_silence() {
    let dir = scratch("corrupt");
    std::fs::write(dir.join("engine.toml"), "name = \"corrupt\"\n").unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(dir.join("assets/bad.png"), b"nao e png").unwrap();

    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "PNG corrompido deve falhar o check"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E100"), "com código e local: {err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_aggregates_all_corrupt_assets() {
    let dir = scratch("corrupt2");
    std::fs::write(dir.join("engine.toml"), "name = \"corrupt2\"\n").unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(dir.join("assets/bad1.png"), b"nao e png").unwrap();
    std::fs::write(dir.join("assets/bad2.png"), b"tambem nao").unwrap();

    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    // O diagnóstico agrega TODOS os arquivos, não só o primeiro (T1).
    assert!(err.contains("errors[2]"), "esperado errors[2]: {err}");
    assert!(
        err.contains("bad1.png") && err.contains("bad2.png"),
        "os dois no diagnóstico: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn script_syntax_error_is_effective_error() {
    let dir = scratch("scripterr");
    std::fs::write(dir.join("engine.toml"), "name = \"scripterr\"\n").unwrap();
    // erro de sintaxe real (end a mais): pega no check
    std::fs::write(dir.join("main.luau"), "function update(dt) end end\n").unwrap();

    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E050"), "erro de script apontado: {err}");
    assert!(
        err.contains("main.luau,1,"),
        "erro precisa apontar arquivo e linha, não line=0: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn script_runtime_error_fails_run() {
    let dir = scratch("scriptrun");
    std::fs::write(dir.join("engine.toml"), "name = \"scriptrun\"\n").unwrap();
    // chamar função inexistente só explode quando o update roda
    std::fs::write(
        dir.join("main.luau"),
        "function update(dt) funcao_que_nao_existe() end\n",
    )
    .unwrap();

    let out = Command::new(engine())
        .args(["run", "--frames", "1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "run deve falhar, não silenciar");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E050"), "erro de runtime apontado: {err}");
    assert!(
        err.contains("main.luau,1,"),
        "erro precisa apontar arquivo e linha, não line=0: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn script_type_error_is_detected_by_check() {
    let dir = scratch("typeerr");
    std::fs::write(dir.join("engine.toml"), "name = \"typeerr\"\n").unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nlocal x: string = 1\nfunction update(dt) end\n",
    )
    .unwrap();

    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "check deve falhar no typecheck");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E052"), "erro de tipo apontado: {err}");
    assert!(
        err.contains("main.luau,2,"),
        "erro de tipo precisa de arquivo e linha: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_accepts_input_api() {
    let dir = scratch("inputapi");
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"inputapi\"\n\n[input]\njump = [\"space\", \"z\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction update(dt)\n  if input.pressed(\"jump\") then\n    print(\"ok\")\n  end\nend\n",
    )
    .unwrap();

    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "check: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_rejects_invalid_input_action() {
    let dir = scratch("badinput");
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"badinput\"\n\n[input]\nJump = [\"space\"]\n",
    )
    .unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();

    let out = Command::new(engine())
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E028"), "ação inválida apontada: {err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(not(feature = "desktop"))]
#[test]
fn window_without_desktop_feature_is_structured_error() {
    let dir = scratch("nowindow");
    std::fs::write(dir.join("engine.toml"), "name = \"nowindow\"\n").unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();

    let out = Command::new(engine())
        .args(["run", "--window"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("E105"),
        "build sem janela é erro explícito: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_analyzer_is_structured_error() {
    let dir = scratch("noanalyzer");
    std::fs::write(dir.join("engine.toml"), "name = \"noanalyzer\"\n").unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();

    let out = Command::new(engine())
        .env("LUAU_ANALYZE", dir.join("missing"))
        .args(["check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("E026"),
        "falta do analyzer é erro explícito: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn state_lists_entities_and_filters() {
    let out = Command::new(engine())
        .args(["state"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("state["), "state tables: {stdout}");
    assert!(stdout.contains("player"));

    let filtered = Command::new(engine())
        .args(["state", "--filter", "tag:player"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(filtered.status.code(), Some(0));
    let filtered_out = String::from_utf8_lossy(&filtered.stdout);
    assert!(filtered_out.contains("player"));
    assert!(
        !filtered_out.contains("coin"),
        "filtro de tag vazou: {filtered_out}"
    );

    for filter in ["name:player", "id:4294967296"] {
        let out = Command::new(engine())
            .args(["state", "--filter", filter])
            .current_dir(hello())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "filtro {filter}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("player"));
    }

    let text = Command::new(engine())
        .args(["state", "--full", "--format", "text"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(text.status.code(), Some(0));
    let text_out = String::from_utf8_lossy(&text.stdout);
    assert!(text_out.contains("gen="), "full em texto: {text_out}");
    assert!(text_out.contains("id="));
}

#[test]
fn state_invalid_filter_is_structured() {
    let out = Command::new(engine())
        .args(["state", "--filter", "bogus"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E106"), "filtro inválido: {err}");
}

#[test]
fn log_writes_jsonl_and_reads_with_filter() {
    let dir = scratch("log");
    std::fs::write(dir.join("engine.toml"), "name = \"log\"\n").unwrap();
    std::fs::write(dir.join("main.luau"), "function update(dt) end\n").unwrap();

    let run = Command::new(engine())
        .args(["run", "--frames", "2", "--log"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(0), "run --log");
    assert!(dir.join("out/log.jsonl").is_file());

    let out = Command::new(engine())
        .args(["log"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("events["), "log table: {stdout}");
    assert!(stdout.contains("state_changed"));

    let filtered = Command::new(engine())
        .args(["log", "--filter", "kind:run_started"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(filtered.status.code(), Some(0));
    let filtered_out = String::from_utf8_lossy(&filtered.stdout);
    assert!(filtered_out.contains("run_started"));
    assert!(!filtered_out.contains("state_changed"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn log_missing_is_structured_error() {
    let dir = scratch("nolog");
    std::fs::write(dir.join("engine.toml"), "name = \"nolog\"\n").unwrap();
    let out = Command::new(engine())
        .args(["log"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E107"), "log ausente: {err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn screenshot_writes_artifacts_where_told() {
    let out_path = std::env::temp_dir()
        .join(format!("genflust-art-{}", std::process::id()))
        .join("shot.png");
    let out = Command::new(engine())
        .args([
            "screenshot",
            "--frames",
            "10",
            "--seed",
            "42",
            "--out",
            out_path.to_str().unwrap(),
        ])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out_path.exists(), "artefato no caminho pedido");
    // silêncio no sucesso (R13)
    assert!(String::from_utf8_lossy(&out.stdout).trim().is_empty());
    std::fs::remove_dir_all(out_path.parent().unwrap()).ok();
}

#[test]
fn help_flag_prints_banner_and_usage_to_stdout_exit_0() {
    for args in [["--help"], ["-h"], ["help"]] {
        let out = Command::new(engine())
            .args(args)
            .current_dir(hello())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?} deve sair 0");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("------.-------.-------"),
            "{args:?} deve imprimir o banner ASCII: {stdout}"
        );
        assert!(
            stdout.contains("engine <run|"),
            "{args:?} deve imprimir a linha de uso: {stdout}"
        );
        assert!(stdout.is_ascii(), "{args:?} banner/usage so ASCII");
    }
}

#[test]
fn banner_command_prints_only_the_art_exit_0() {
    let out = Command::new(engine())
        .args(["banner"])
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("---.---------------------..--"), "{stdout}");
    assert!(
        stdout.contains(":------------------------------------:--:"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("engine <run|"),
        "banner puro nao mistura usage: {stdout}"
    );
    for line in stdout.lines() {
        assert_eq!(
            line,
            line.trim_end(),
            "linha do banner com espaco a direita"
        );
        assert!(
            line.chars().all(|c| (' '..='~').contains(&c)),
            "ASCII 7-bit"
        );
    }
}

#[test]
fn missing_command_keeps_exit_2_and_shows_banner_on_stderr_with_empty_stdout() {
    let out = Command::new(engine())
        .current_dir(hello())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "sem comando continua exit 2");
    assert!(
        out.stdout.is_empty(),
        "erro de uso nao suja stdout: {:?}",
        String::from_utf8_lossy(&out.stdout)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("------.-------.-------"),
        "banner no stderr: {err}"
    );
    assert!(err.contains("missing command"), "{err}");
    assert!(err.contains("engine <run|"), "{err}");
}
