//! xtask — ferramentas de desenvolvimento e CI (AGENTS.md §9, §13).
//! Uso: `cargo xtask <arch-check|token-budget|perf-budget|search>`.

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod agent_bench;
mod arch;
mod perf_budget;
mod release;
mod search;
mod sha256;
mod site;
mod token_budget;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("arch-check") => arch::run(&root()),
        Some("token-budget") => token_budget::run(&root()),
        Some("perf-budget") => perf_budget::run(&root(), &args.collect::<Vec<String>>()),
        Some("agent-bench") => agent_bench::run(&root(), &args.collect::<Vec<String>>()),
        Some("release") => release::run(&root(), &args.collect::<Vec<String>>()),
        Some("site") => site::run(&root(), &args.collect::<Vec<String>>()),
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
    eprintln!(
        "uso: cargo xtask <arch-check|token-budget|perf-budget|agent-bench|search|release|site>"
    );
}

/// Raiz do workspace: o diretório que contém o Cargo.toml raiz (pai do xtask).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask fora do workspace")
        .to_path_buf()
}
