//! Reproducible agent-experience benchmark (ENG-05-11): real CLI tasks run
//! against scratch projects, recording calls/tokens per attempt for TOON and
//! JSON. `--out <file>` publishes a deterministic Markdown report.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};

use crate::token_budget::engine_binary;

#[derive(Debug, Clone)]
struct Attempt {
    label: &'static str,
    calls: usize,
    tokens: usize,
    ok: bool,
}

#[derive(Debug, Clone)]
struct TaskResult {
    task: &'static str,
    format: &'static str,
    attempts: Vec<Attempt>,
    calls: usize,
    tokens: usize,
    passed: bool,
}

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let out = match args.iter().position(|a| a == "--out") {
        Some(i) => match args.get(i + 1) {
            Some(path) => Some(PathBuf::from(path)),
            None => {
                eprintln!("agent-bench: --out exige um caminho");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    let engine = match engine_binary(root) {
        Ok(path) => path,
        Err(e) => {
            eprintln!("agent-bench: {e}");
            return ExitCode::from(1);
        }
    };
    let scratch = std::env::temp_dir().join(format!("genflust-agent-bench-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let mut results = Vec::new();
    for format in ["toon", "json"] {
        for task in ["diagnose-missing-art", "fix-failing-test", "inspect-state"] {
            match run_task(&engine, &scratch, task, format) {
                Ok(result) => results.push(result),
                Err(e) => {
                    eprintln!("agent-bench: falhou ({task}/{format}): {e}");
                    let _ = fs::remove_dir_all(&scratch);
                    return ExitCode::from(1);
                }
            }
        }
    }
    let _ = fs::remove_dir_all(&scratch);
    print_summary(&results);
    if let Some(path) = out
        && let Err(e) = fs::write(&path, report_markdown(&results))
    {
        eprintln!("agent-bench: não consegui escrever {}: {e}", path.display());
        return ExitCode::from(1);
    }
    if results.iter().all(|r| r.passed) {
        println!("agent-bench: ok");
        ExitCode::SUCCESS
    } else {
        eprintln!("agent-bench: alguma tarefa não terminou ok");
        ExitCode::from(1)
    }
}

fn run_task(
    engine: &Path,
    scratch: &Path,
    task: &'static str,
    format: &'static str,
) -> Result<TaskResult, String> {
    let dir = scratch.join(format!("{task}-{format}"));
    let _ = fs::remove_dir_all(&dir);
    let mut attempts = Vec::new();
    match task {
        "diagnose-missing-art" => {
            setup(&dir, main_missing_art())?;
            let mut out = Vec::new();
            for args in [
                vec!["check"],
                vec!["why", "invisible", "player"],
                vec!["docs", "gfx.spr"],
            ] {
                out.push(exec(engine, &dir, &args, format)?);
            }
            attempts.push(metric("attempt-1", &out));
        }
        "inspect-state" => {
            setup(&dir, main_state())?;
            let mut scene = String::from("schema = 1\n");
            for i in 0..20 {
                scene.push_str(&format!(
                    "[[entities]]\nkey = \"e{i}\"\ntags = [\"entity\"]\n[entities.components.transform]\nx = {i}\ny = {i}\n"
                ));
            }
            write(dir.join("scenes/main.toml"), &scene)?;
            let mut out = Vec::new();
            for args in [
                vec!["map"],
                vec!["state", "--budget", "500"],
                vec!["resume"],
            ] {
                out.push(exec(engine, &dir, &args, format)?);
            }
            attempts.push(metric("attempt-1", &out));
        }
        "fix-failing-test" => {
            setup(&dir, main_static())?;
            let fail = exec(
                engine,
                &dir,
                &["cycle", "--expect", "player.pos.x==5 @frame 5"],
                format,
            )?;
            attempts.push(metric("attempt-1", &[fail]));
            write(dir.join("main.luau"), main_move())?;
            let pass = exec(
                engine,
                &dir,
                &["cycle", "--expect", "player.pos.x==5 @frame 5"],
                format,
            )?;
            attempts.push(metric("attempt-2", &[pass]));
        }
        _ => return Err(format!("tarefa desconhecida: {task}")),
    }
    let calls = attempts.iter().map(|a| a.calls).sum();
    let tokens = attempts.iter().map(|a| a.tokens).sum();
    let passed = attempts.last().is_some_and(|a| a.ok);
    Ok(TaskResult {
        task,
        format,
        attempts,
        calls,
        tokens,
        passed,
    })
}

fn metric(label: &'static str, outputs: &[Output]) -> Attempt {
    let calls = outputs.len();
    let tokens = outputs.iter().map(|o| tokens(&combine(o))).sum();
    let ok = outputs.last().is_some_and(|o| o.status.success());
    Attempt {
        label,
        calls,
        tokens,
        ok,
    }
}

fn exec(engine: &Path, dir: &Path, args: &[&str], format: &str) -> Result<Output, String> {
    let mut full = args.to_vec();
    if !matches!(args.first(), Some(&"cycle")) {
        full = args.to_vec();
    }
    let mut command = Command::new(engine);
    if matches!(format, "toon" | "json") {
        command.arg("--format").arg(format);
    }
    command.args(&full).current_dir(dir);
    command
        .output()
        .map_err(|e| format!("executar engine {}: {e}", args.join(" ")))
}

fn setup(dir: &Path, main_luau: &str) -> Result<(), String> {
    fs::create_dir_all(dir.join("scenes")).map_err(|e| e.to_string())?;
    write(
        dir.join("engine.toml"),
        "name = \"agent-bench\"\ntask = \"diagnose-missing-art\"\nscene = \"scenes/main.toml\"\n\n[auto]\ncheckpoint = false\n",
    )?;
    write(
        dir.join("scenes/main.toml"),
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    )?;
    write(dir.join("main.luau"), main_luau)
}

fn write(path: impl AsRef<Path>, body: &str) -> Result<(), String> {
    fs::write(path.as_ref(), body).map_err(|e| format!("escrever {}: {e}", path.as_ref().display()))
}

fn main_missing_art() -> &'static str {
    "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n  gfx.spr(\"hero\", 10, 10)\nend\n"
}
fn main_state() -> &'static str {
    "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n"
}
fn main_static() -> &'static str {
    "--!strict\nfunction load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  if p then ent.set_pos(p, 0, 0) end\nend\nfunction draw() gfx.clear(0) end\n"
}
fn main_move() -> &'static str {
    "--!strict\nfunction load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  if p then\n    local x, y = ent.pos(p)\n    ent.set_pos(p, x + 1, y)\n  end\nend\nfunction draw() gfx.clear(0) end\n"
}

fn combine(output: &Output) -> String {
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    text
}

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn totals(results: &[TaskResult], format: &str) -> (usize, usize, usize) {
    let rows: Vec<&TaskResult> = results.iter().filter(|r| r.format == format).collect();
    (
        rows.iter().map(|r| r.calls).sum(),
        rows.iter().map(|r| r.tokens).sum(),
        rows.iter().map(|r| r.attempts.len()).sum(),
    )
}

fn print_summary(results: &[TaskResult]) {
    for result in results {
        println!(
            "agent-bench: {} {} calls={} attempts={} tokens={} ok={}",
            result.task,
            result.format,
            result.calls,
            result.attempts.len(),
            result.tokens,
            if result.passed { "yes" } else { "no" }
        );
    }
    let (tc, tt, ta) = totals(results, "toon");
    let (jc, jt, ja) = totals(results, "json");
    let ratio = if jt == 0 { 0.0 } else { tt as f64 / jt as f64 };
    println!(
        "agent-bench: toon calls={tc} attempts={ta} tokens={tt} | json calls={jc} attempts={ja} tokens={jt} | toon/json={ratio:.2}"
    );
}

fn report_markdown(results: &[TaskResult]) -> String {
    let mut out = String::from(
        "# Agent experience benchmark\n\nDeterministic, reproducible CLI tasks evaluated by `cargo xtask agent-bench`.\nEach attempt records command calls and estimated tokens (bytes/4) on real TOON/JSON output.\n\n| Task | Format | Attempts | Calls | Tokens | Final ok |\n|---|---|---:|---:|---:|---|\n",
    );
    for r in results {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            r.task,
            r.format,
            r.attempts.len(),
            r.calls,
            r.tokens,
            if r.passed { "yes" } else { "no" }
        ));
        for a in &r.attempts {
            out.push_str(&format!(
                "| ↳ {} | {} | 1 | {} | {} | {} |\n",
                a.label,
                r.format,
                a.calls,
                a.tokens,
                if a.ok { "yes" } else { "no" }
            ));
        }
    }
    let (tc, tt, ta) = totals(results, "toon");
    let (jc, jt, ja) = totals(results, "json");
    let ratio = if jt == 0 { 0.0 } else { tt as f64 / jt as f64 };
    out.push_str(&format!(
        "\nTotals: TOON {tc} calls / {ta} attempts / {tt} tokens vs JSON {jc} calls / {ja} attempts / {jt} tokens (TOON/JSON token ratio {ratio:.2}).\n\nRun: `cargo xtask agent-bench --out docs/agent-bench.md`.\n"
    ));
    out
}
