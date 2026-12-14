//! xtask — ferramentas de desenvolvimento e CI (AGENTS.md §9, §13).
//! Uso: `cargo xtask <arch-check|token-budget|perf-budget|search>`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod arch;
mod search;

const L0_TOKEN_BUDGET: usize = 3000;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("arch-check") => arch::run(&root()),
        Some("token-budget") => token_budget(),
        Some("perf-budget") => perf_budget(args.collect()),
        Some("search") => search::run(&args.collect::<Vec<String>>(), &root()),
        Some(other) => {
            eprintln!("comando desconhecido: {other}\n");
            usage();
            ExitCode::from(2)
        }
        None => {
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!("uso: cargo xtask <arch-check|token-budget|perf-budget|search>");
}

/// Raiz do workspace: o diretório que contém o Cargo.toml raiz (pai do xtask).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask fora do workspace")
        .to_path_buf()
}

/// L0 (`llms.txt`): estimativa de tokens = bytes / 4 (sem tokenizer, como
/// ferramentas de estimativa usam). Budget: 3k tokens.
fn token_budget() -> ExitCode {
    let path = root().join("llms.txt");
    if !path.is_file() {
        println!("token-budget: ok — llms.txt ainda não existe (0 tokens)");
        return ExitCode::SUCCESS;
    }
    let bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let tokens = (bytes as f64 * 0.25).ceil() as usize;
    println!("token-budget: llms.txt ≈{tokens} tokens (orçamento {L0_TOKEN_BUDGET})");
    if tokens > L0_TOKEN_BUDGET {
        eprintln!("token-budget: falhou — llms.txt acima do orçamento");
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// Perf-budget: roda em máquina declarada (baseline em `perf/baselines.toml`),
/// nunca em runner compartilhado — variância alta demais para a meta de 5%.
fn perf_budget(args: Vec<String>) -> ExitCode {
    let machine = args
        .iter()
        .position(|a| a == "--machine")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let Some(machine) = machine else {
        eprintln!("perf-budget: declare a máquina: cargo xtask perf-budget --machine <nome>");
        eprintln!("baseline esperada em perf/baselines.toml: [machines.<nome>] headless_fps = N");
        return ExitCode::from(2);
    };
    let baseline = baseline_fps(&machine);
    match baseline {
        Some(fps) => println!("perf-budget: máquina '{machine}', baseline {fps} fps headless"),
        None => println!("perf-budget: máquina '{machine}' sem baseline em perf/baselines.toml"),
    }
    println!("perf-budget: ok — nenhum benchmark registrado (engine bench chega na fase 2)");
    ExitCode::SUCCESS
}

/// Lê `perf/baselines.toml` e devolve o headless_fps da máquina, se declarada.
fn baseline_fps(machine: &str) -> Option<u64> {
    let text = fs::read_to_string(root().join("perf").join("baselines.toml")).ok()?;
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
