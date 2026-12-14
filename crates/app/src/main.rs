//! `engine` composition root (ENGINE_VISION2 §3.3): o único lugar que
//! conhece impls concretas. Parseia flags e entrega ao CLI.

mod args;
mod args_flags;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = match args::parse(env::args().skip(1)) {
        Ok(cli) => cli,
        Err(code) => return code,
    };
    let root = match env::current_dir() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("não consegui obter o diretório atual: {e}");
            return ExitCode::from(2);
        }
    };
    ExitCode::from(app::execute(cli, root) as u8)
}
