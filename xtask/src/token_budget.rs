//! Orçamentos de contexto (ENGINE_VISION2 §4.14 / AGENTS.md §6):
//! `cargo xtask token-budget` mede a saída real do CLI nos cenários do jogo
//! de referência (L0, cycle ok/fail, erro, state, map, resume) e falha se
//! algum passar do alvo. Determinístico: mesma entrada = mesmos bytes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub const L0_TOKEN_BUDGET: usize = 3000;
const CYCLE_OK_BUDGET: usize = 10;
const CYCLE_FAIL_BUDGET: usize = 200;
const ERROR_BUDGET: usize = 150;
const STATE_BUDGET: usize = 500;
const MAP_BUDGET: usize = 300;
const RESUME_BUDGET: usize = 400;

pub fn run(root: &Path) -> ExitCode {
    let mut failures = Vec::new();
    match budget_l0(root) {
        Ok(tokens) => println!("token-budget: llms.txt ≈{tokens}/{L0_TOKEN_BUDGET} tokens"),
        Err(tokens) => failures.push(format!("llms.txt {tokens}/{L0_TOKEN_BUDGET}")),
    }
    let engine = match engine_binary(root) {
        Ok(path) => path,
        Err(msg) => {
            eprintln!("token-budget: falhou — {msg}");
            return ExitCode::from(1);
        }
    };
    let scratch =
        std::env::temp_dir().join(format!("genflust-token-budget-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    if let Err(e) = setup_project(&scratch) {
        eprintln!("token-budget: falhou — projeto temporário: {e}");
        return ExitCode::from(1);
    }
    let mut checks: Vec<(String, String, usize, usize)> = Vec::new();

    // cycle ok (silêncio no sucesso) e fail (só o essencial).
    let ok = run_cli(&engine, &scratch, &["cycle"]);
    checks.push((
        "cycle ok".into(),
        combine(&ok),
        tokens(&combine(&ok)),
        CYCLE_OK_BUDGET,
    ));
    let fail = run_cli(
        &engine,
        &scratch,
        &["cycle", "--expect", "tick==999 @frame 1"],
    );
    checks.push((
        "cycle fail".into(),
        combine(&fail),
        tokens(&combine(&fail)),
        CYCLE_FAIL_BUDGET,
    ));

    // state com 40 entidades (deve truncar dentro do orçamento padrão).
    let state = run_cli(&engine, &scratch, &["state"]);
    checks.push((
        "state".into(),
        combine(&state),
        tokens(&combine(&state)),
        STATE_BUDGET,
    ));
    let map = run_cli(&engine, &scratch, &["map"]);
    checks.push((
        "map".into(),
        combine(&map),
        tokens(&combine(&map)),
        MAP_BUDGET,
    ));
    let resume = run_cli(&engine, &scratch, &["resume"]);
    checks.push((
        "resume".into(),
        combine(&resume),
        tokens(&combine(&resume)),
        RESUME_BUDGET,
    ));

    // erro individual em projeto quebrado.
    let broken = scratch.join("broken");
    let _ = setup_broken(&broken);
    let err = run_cli(&engine, &broken, &["check"]);
    checks.push((
        "error".into(),
        combine(&err),
        tokens(&combine(&err)),
        ERROR_BUDGET,
    ));

    // filmstrip 4 frames: um mosaico PNG (não N imagens).
    let film = run_cli(
        &engine,
        &scratch,
        &[
            "filmstrip",
            "--frames",
            "0,10,20,30",
            "--out",
            "out/film.png",
        ],
    );
    if !film.status.success() || !scratch.join("out/film.png").is_file() {
        failures.push("filmstrip 4 frames não gerou PNG".into());
    } else {
        let bytes = fs::metadata(scratch.join("out/film.png"))
            .map(|m| m.len())
            .unwrap_or(0);
        println!("token-budget: filmstrip 4 frames → mosaico PNG ({bytes} bytes)");
    }

    for (name, _text, got, limit) in checks {
        if got > limit {
            failures.push(format!("{name} {got}/{limit} tokens"));
        } else {
            println!("token-budget: {name} {got}/{limit} tokens");
        }
    }
    let _ = fs::remove_dir_all(&scratch);
    if failures.is_empty() {
        println!("token-budget: ok");
        ExitCode::SUCCESS
    } else {
        for failure in failures {
            eprintln!("token-budget: acima do orçamento — {failure}");
        }
        ExitCode::from(1)
    }
}

fn budget_l0(root: &Path) -> Result<usize, usize> {
    let path = root.join("llms.txt");
    if !path.is_file() {
        return Ok(0);
    }
    let bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0) as usize;
    let got = bytes.div_ceil(4);
    if got > L0_TOKEN_BUDGET {
        Err(got)
    } else {
        Ok(got)
    }
}

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn combine(output: &std::process::Output) -> String {
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    text
}

pub(crate) fn engine_binary(root: &Path) -> Result<PathBuf, String> {
    let names = if cfg!(windows) {
        ["engine.exe", "engine.exe"]
    } else {
        ["engine", "engine"]
    };
    let candidates = [
        root.join("target/debug").join(names[0]),
        root.join("target/release").join(names[1]),
    ];
    if let Some(found) = candidates.iter().find(|p| p.is_file()) {
        return Ok(found.clone());
    }
    let status = Command::new("cargo")
        .args(["build", "-q", "-p", "app", "--bin", "engine"])
        .current_dir(root)
        .status()
        .map_err(|e| format!("não consegui rodar cargo build: {e}"))?;
    if !status.success() {
        return Err("cargo build -p app falhou".into());
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "binário target/debug/engine não encontrado".into())
}

fn run_cli(engine: &Path, dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(engine)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("executar engine")
}

fn setup_project(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir.join("scenes"))?;
    let mut scene = String::from("schema = 1\n");
    for i in 0..40 {
        scene.push_str(&format!(
            "[[entities]]\nkey = \"e{i}\"\ntags = [\"entity\"]\n[entities.components.transform]\nx = {i}\ny = {i}\n"
        ));
    }
    fs::write(dir.join("scenes/main.toml"), scene)?;
    fs::write(
        dir.join("engine.toml"),
        "name = \"budget\"\ntask = \"tarefa de exemplo\"\nscene = \"scenes/main.toml\"\n\n[auto]\ncheckpoint = false\n",
    )?;
    fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    )?;
    Ok(())
}

fn setup_broken(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::write(dir.join("engine.toml"), "name = \"broken\"\n")?;
    fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction update(dt) end\nfunction draw() gfx.clear(0) end end\n",
    )?;
    Ok(())
}
