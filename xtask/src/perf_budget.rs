//! `cargo xtask perf-budget --machine <nome>` (ENGINE_VISION2 §3.6/§9 fase 6):
//! roda `engine bench` headless no projeto de referência e falha se o fps
//! cair mais de 5% do baseline declarado para a máquina. Nunca roda no CI
//! compartilhado; o workflow é manual/self-hosted.

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

use crate::token_budget::engine_binary;

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let machine = match args.iter().position(|a| a == "--machine") {
        Some(i) => match args.get(i + 1) {
            Some(name) => name.clone(),
            None => {
                eprintln!("perf-budget: --machine exige um nome");
                return ExitCode::from(2);
            }
        },
        None => {
            eprintln!("perf-budget: declare a máquina: cargo xtask perf-budget --machine <nome>");
            eprintln!("baseline em perf/baselines.toml: [machines.<nome>] headless_fps = N");
            return ExitCode::from(2);
        }
    };
    let Some(baseline) = baseline_fps(root, &machine) else {
        eprintln!("perf-budget: máquina '{machine}' sem baseline em perf/baselines.toml");
        return ExitCode::from(2);
    };
    let engine = match engine_binary(root) {
        Ok(path) => path,
        Err(e) => {
            eprintln!("perf-budget: {e}");
            return ExitCode::from(1);
        }
    };
    let project = root.join("examples").join("hello");
    let output = match Command::new(&engine)
        .args(["bench", "--frames", "300"])
        .current_dir(&project)
        .output()
    {
        Ok(output) => output,
        Err(e) => {
            eprintln!("perf-budget: não consegui rodar engine bench: {e}");
            return ExitCode::from(1);
        }
    };
    if !output.status.success() {
        eprintln!(
            "perf-budget: engine bench falhou: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        return ExitCode::from(1);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(fps) = parse_field(&text, "fps").or_else(|| parse_bench_row(&text)) else {
        eprintln!("perf-budget: bench sem fps na saída: {text}");
        return ExitCode::from(1);
    };
    let floor = baseline as f64 * 0.95;
    if fps < floor {
        eprintln!(
            "perf-budget: falhou — máquina {machine}: {fps:.1} fps < 95% de {baseline} ({floor:.1})"
        );
        return ExitCode::from(1);
    }
    println!(
        "perf-budget: ok — máquina {machine}: {fps:.1} fps (baseline {baseline}, piso {floor:.1})"
    );
    ExitCode::SUCCESS
}

fn parse_bench_row(text: &str) -> Option<f64> {
    let row = text
        .lines()
        .find(|line| line.starts_with("  ") && line.contains(','))?;
    row.trim().split(',').nth(1)?.trim().parse().ok()
}

fn parse_field(text: &str, key: &str) -> Option<f64> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(&format!("{key}:")) {
            return rest.trim().parse().ok();
        }
    }
    None
}

fn baseline_fps(root: &Path, machine: &str) -> Option<u64> {
    let text = fs::read_to_string(root.join("perf").join("baselines.toml")).ok()?;
    let mut current = String::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix("[machines.") {
            current = name.strip_suffix(']').unwrap_or(name).to_string();
        } else if current == machine
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "headless_fps"
        {
            return value.trim().parse().ok();
        }
    }
    None
}
