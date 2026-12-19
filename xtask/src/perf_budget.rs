//! `cargo xtask perf-budget --machine <nome> [--report] [--out file]`
//! (ENGINE_VISION2 §3.6/§9 fase 6): compares `engine bench` fps against the
//! declared baseline (95% floor) with warm-up/sampling fields, or prints a
//! boot/binary/memory report against the 100ms/5MB/30MB targets.
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

use crate::token_budget::engine_binary;

#[path = "perf_report.rs"]
mod perf_report;

#[derive(Debug, Clone)]
pub(super) struct Machine {
    pub(super) fps: f64,
    pub(super) warmup_frames: u64,
    pub(super) sample_frames: u64,
    pub(super) profile: String,
    pub(super) hardware: String,
    pub(super) tier: String,
}

fn parse_machines(root: &Path) -> Vec<(String, Machine)> {
    let text = fs::read_to_string(root.join("perf").join("baselines.toml")).unwrap_or_default();
    let mut out: Vec<(String, Machine)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix("[machines.") {
            let name = name.strip_suffix(']').unwrap_or(name).trim().to_string();
            out.push((
                name,
                Machine {
                    fps: 1000.0,
                    warmup_frames: 0,
                    sample_frames: 300,
                    profile: "dev".into(),
                    hardware: "undeclared".into(),
                    tier: "mid".into(),
                },
            ));
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some((_, machine)) = out.last_mut() else {
            continue;
        };
        let key = key.trim();
        let value = value.trim().trim_matches('"');
        match key {
            "headless_fps" => machine.fps = value.parse().unwrap_or(1000.0),
            "warmup_frames" => machine.warmup_frames = value.parse().unwrap_or(0),
            "sample_frames" => machine.sample_frames = value.parse().unwrap_or(300),
            "profile" => machine.profile = value.to_string(),
            "hardware" => machine.hardware = value.to_string(),
            "tier" => machine.tier = value.to_string(),
            _ => {}
        }
    }
    out
}

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let machine_name = match args.iter().position(|a| a == "--machine") {
        Some(i) => match args.get(i + 1) {
            Some(name) => name.clone(),
            None => return usage("perf-budget: --machine exige um nome"),
        },
        None => {
            return usage(
                "perf-budget: declare a máquina: cargo xtask perf-budget --machine <nome>",
            );
        }
    };
    let machines = parse_machines(root);
    let Some((_, machine)) = machines.iter().find(|(name, _)| name == &machine_name) else {
        eprintln!("perf-budget: máquina '{machine_name}' sem baseline em perf/baselines.toml");
        return ExitCode::from(2);
    };
    if args.iter().any(|a| a == "--report") {
        return perf_report::report(root, machine, args);
    }
    let engine = match binary_for(root, &machine.profile) {
        Ok(path) => path,
        Err(e) => {
            eprintln!("perf-budget: {e}");
            return ExitCode::from(1);
        }
    };
    let project = root.join("examples").join("hello");
    if machine.warmup_frames > 0 {
        let warm = bench(&engine, &project, machine.warmup_frames);
        if let Err(e) = warm {
            eprintln!("perf-budget: warm-up falhou: {e}");
            return ExitCode::from(1);
        }
    }
    let mut runs = Vec::new();
    for _ in 0..2 {
        match bench(&engine, &project, machine.sample_frames) {
            Ok(fps) => runs.push(fps),
            Err(e) => {
                eprintln!("perf-budget: {e}");
                return ExitCode::from(1);
            }
        }
    }
    let fps = runs[0].min(runs[1]);
    let spread = (runs[0] - runs[1]).abs();
    let floor = machine.fps * 0.95;
    if fps < floor {
        eprintln!(
            "perf-budget: falhou — máquina {machine_name} ({} / {} / tier {}) fps={:.1} runs=[{:.1},{:.1}] spread={:.1} < piso {:.1} (baseline {:.1})",
            machine.hardware,
            machine.profile,
            machine.tier,
            fps,
            runs[0],
            runs[1],
            spread,
            floor,
            machine.fps
        );
        return ExitCode::from(1);
    }
    println!(
        "perf-budget: ok — máquina {machine_name} ({} / {} / tier {}) fps={:.1} runs=[{:.1},{:.1}] spread={:.1} baseline={:.1} piso={:.1} warmup={} sample={}",
        machine.hardware,
        machine.profile,
        machine.tier,
        fps,
        runs[0],
        runs[1],
        spread,
        machine.fps,
        floor,
        machine.warmup_frames,
        machine.sample_frames
    );
    ExitCode::SUCCESS
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    eprintln!("baseline em perf/baselines.toml: [machines.<nome>] headless_fps = N");
    ExitCode::from(2)
}

fn bench(engine: &Path, project: &Path, frames: u64) -> Result<f64, String> {
    let output = Command::new(engine)
        .args(["bench", "--frames", &frames.to_string()])
        .current_dir(project)
        .output()
        .map_err(|e| format!("não consegui rodar engine bench: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "engine bench falhou: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_field(&text, "fps")
        .or_else(|| parse_bench_row(&text))
        .ok_or_else(|| format!("bench sem fps na saída: {text}"))
}

pub(super) fn parse_bench_row(text: &str) -> Option<f64> {
    let row = text
        .lines()
        .find(|line| line.starts_with("  ") && line.contains(','))?;
    row.trim().split(',').nth(1)?.trim().parse().ok()
}

pub(super) fn parse_field(text: &str, key: &str) -> Option<f64> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(&format!("{key}:")) {
            return rest.trim().parse().ok();
        }
    }
    None
}

pub(super) fn binary_for(root: &Path, profile: &str) -> Result<std::path::PathBuf, String> {
    if profile == "release" {
        let path = root.join(if cfg!(windows) {
            "target/release/engine.exe"
        } else {
            "target/release/engine"
        });
        if path.is_file() {
            return Ok(path);
        }
        return Err(
            "binário release ausente: rode cargo build --release -p app --bin engine".into(),
        );
    }
    engine_binary(root)
}
