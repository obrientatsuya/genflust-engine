//! `engine` — composition root (ENGINE_VISION2 §3.3): o único lugar que
//! conhece impls concretas. Parseia flags e entrega ao CLI.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use core::DEFAULT_SEED;

fn usage() {
    eprintln!(
        "engine <run|state|log|replay|filmstrip|ascii|profile|bench|diff|check|screenshot|test|cycle|new|snapshot> [--window] [--log] [--record] [--overlay] [--select N] [--vsync on|off] [--stats] [--frames N|LISTA] [--frame N] [--seed S] [--filter FILTRO] [--full] [--out ARQUIVO] [--format toon|json|text] [--expect EXPR] [inputs.toon | a.png b.png | nome]"
    );
}

/// Uso inválido nunca vira valor silencioso (R18): erro + exit 2.
fn usage_error(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    usage();
    ExitCode::from(2)
}

fn parse_frame_list(value: &str) -> Result<Vec<u64>, String> {
    let mut frames = Vec::new();
    for part in value.split(',') {
        let frame = part
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("frame inválido: {part}"))?;
        frames.push(frame);
    }
    if frames.is_empty() {
        return Err("lista de frames vazia".to_string());
    }
    Ok(frames)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut command: Option<String> = None;
    let mut format = String::from("toon");
    let mut seed = DEFAULT_SEED;
    let mut seed_set = false;
    let mut frames = 1u64;
    let mut frames_set = false;
    let mut frame_list: Option<Vec<u64>> = None;
    let mut frame: Option<u64> = None;
    let mut out = PathBuf::from("out/screenshot.png");
    let mut out_set = false;
    let mut window = false;
    let mut vsync = true;
    let mut stats = false;
    let mut filter: Option<String> = None;
    let mut full = false;
    let mut log = false;
    let mut record = false;
    let mut replay: Option<PathBuf> = None;
    let mut diff: Vec<PathBuf> = Vec::new();
    let mut overlay = false;
    let mut select: Option<u64> = None;
    let mut expect: Vec<String> = Vec::new();
    let mut name: Option<String> = None;
    let mut snapshot_action: Option<String> = None;
    let mut snapshot_path: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "run" | "state" | "log" | "replay" | "filmstrip" | "ascii" | "profile" | "bench"
            | "diff" | "check" | "screenshot" | "test" | "cycle" | "new" | "snapshot" => {
                command = Some(arg)
            }
            "--window" => window = true,
            "--log" => log = true,
            "--record" => record = true,
            "--overlay" => overlay = true,
            "--expect" => match args.next() {
                Some(v) => expect.push(v),
                None => return usage_error("--expect exige uma expressão"),
            },
            "--select" => match args.next() {
                Some(v) => match v.parse::<u64>() {
                    Ok(id) => select = Some(id),
                    Err(_) => return usage_error(&format!("--select inválido: {v}")),
                },
                None => return usage_error("--select exige um id de entidade"),
            },
            "--full" => full = true,
            "--filter" => match args.next() {
                Some(v) => filter = Some(v),
                None => return usage_error("--filter exige um valor (tag:x|name:y|id:N)"),
            },
            "--vsync" => match args.next().as_deref() {
                Some("on") => vsync = true,
                Some("off") => vsync = false,
                Some(other) => return usage_error(&format!("--vsync inválido: {other}")),
                None => return usage_error("--vsync exige on|off"),
            },
            "--stats" => stats = true,
            "--format" => match args.next().as_deref() {
                Some("toon") => format = "toon".into(),
                Some("json") => format = "json".into(),
                Some("text") => format = "text".into(),
                Some(other) => return usage_error(&format!("--format inválido: {other}")),
                None => return usage_error("--format exige um valor"),
            },
            "--seed" => match args.next() {
                Some(v) => match v.parse() {
                    Ok(s) => {
                        seed = s;
                        seed_set = true;
                    }
                    Err(_) => return usage_error(&format!("--seed inválido: {v}")),
                },
                None => return usage_error("--seed exige um valor"),
            },
            "--frames" => match args.next() {
                Some(v) => {
                    let as_list = v.contains(',') || command.as_deref() == Some("filmstrip");
                    if as_list {
                        match parse_frame_list(&v) {
                            Ok(list) => {
                                frame_list = Some(list);
                                frames_set = true;
                            }
                            Err(e) => return usage_error(&format!("--frames inválido: {e}")),
                        }
                    } else {
                        match v.parse::<u64>() {
                            Ok(n) if n >= 1 => {
                                frames = n;
                                frames_set = true;
                            }
                            _ => return usage_error(&format!("--frames inválido: {v}")),
                        }
                    }
                }
                None => return usage_error("--frames exige um valor"),
            },
            "--frame" => match args.next() {
                Some(v) => match v.parse::<u64>() {
                    Ok(n) => frame = Some(n),
                    Err(_) => return usage_error(&format!("--frame inválido: {v}")),
                },
                None => return usage_error("--frame exige um valor"),
            },
            "--out" => match args.next() {
                Some(v) => {
                    out = PathBuf::from(v);
                    out_set = true;
                }
                None => return usage_error("--out exige um valor"),
            },
            other if command.as_deref() == Some("new") && name.is_none() => {
                name = Some(other.to_string());
            }
            other if command.as_deref() == Some("snapshot") && snapshot_action.is_none() => {
                snapshot_action = Some(other.to_string());
            }
            other if command.as_deref() == Some("snapshot") && snapshot_path.is_none() => {
                snapshot_path = Some(PathBuf::from(other));
            }
            other if command.as_deref() == Some("replay") && replay.is_none() => {
                replay = Some(PathBuf::from(other));
            }
            other if command.as_deref() == Some("diff") && diff.len() < 2 => {
                diff.push(PathBuf::from(other));
            }
            other => return usage_error(&format!("flag desconhecida: {other}")),
        }
    }

    let Some(cmd) = command else {
        return usage_error("falta o comando");
    };
    if record && !out_set {
        out = PathBuf::from("out/inputs.toon");
    }
    if cmd == "filmstrip" && !out_set {
        out = PathBuf::from("out/filmstrip.png");
    }
    if cmd == "replay" && replay.is_none() {
        return usage_error("replay exige o arquivo inputs.toon");
    }
    if cmd == "new" && name.is_none() {
        return usage_error("new exige o nome do projeto: engine new meu_jogo");
    }
    if cmd == "snapshot" && (snapshot_action.is_none() || snapshot_path.is_none()) {
        return usage_error("snapshot exige save|restore e um arquivo");
    }
    if cmd == "diff" && diff.len() != 2 {
        return usage_error("diff exige dois PNGs: engine diff a.png b.png");
    }
    if select.is_some() && !overlay {
        return usage_error("--select exige --overlay");
    }

    let root = match env::current_dir() {
        Ok(p) => p,
        Err(e) => return usage_error(&format!("não consegui obter o diretório atual: {e}")),
    };
    let command = match cmd.as_str() {
        "run" => cli::Command::Run,
        "state" => cli::Command::State,
        "log" => cli::Command::Log,
        "replay" => cli::Command::Replay,
        "filmstrip" => cli::Command::Filmstrip,
        "ascii" => cli::Command::Ascii,
        "profile" => cli::Command::Profile,
        "bench" => cli::Command::Bench,
        "diff" => cli::Command::Diff,
        "check" => cli::Command::Check,
        "test" => cli::Command::Test,
        "cycle" => cli::Command::Cycle,
        "new" => cli::Command::New,
        "snapshot" => cli::Command::Snapshot,
        _ => cli::Command::Screenshot,
    };
    let cli = cli::Cli {
        format,
        seed,
        seed_set,
        frames,
        frames_set,
        frame_list,
        frame,
        filter,
        full,
        log,
        out,
        out_set,
        record,
        replay,
        diff,
        overlay,
        select,
        window,
        vsync,
        stats,
        expect,
        name,
        snapshot_action,
        snapshot_path,
        command,
    };
    ExitCode::from(app::execute(cli, root) as u8)
}
