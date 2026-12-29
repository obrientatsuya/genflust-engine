//! `cargo xtask release [--target linux|windows] [--out DIR] [--no-build]
//! [--verify]` (ENG-10-03/05): builds the host distribution package with
//! provenance, SHA-256 checksums, optional luau-analyze tool and verifies a
//! clean install outside the workspace (run/test/replay on a built game).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::sha256;

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let mut out = root.join("out/release");
    let mut no_build = false;
    let mut verify = false;
    let mut target = if cfg!(windows) { "windows" } else { "linux" }.to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--no-build" => no_build = true,
            "--verify" => verify = true,
            "--out" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return fail("release: --out exige um diretório");
                };
                out = PathBuf::from(v);
                if !out.is_absolute() {
                    out = root.join(out);
                }
            }
            "--target" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return fail("release: --target exige linux|windows");
                };
                target = v.clone();
            }
            other => return fail(&format!("release: argumento desconhecido: {other}")),
        }
        i += 1;
    }
    let host = if cfg!(windows) { "windows" } else { "linux" };
    if target != host {
        return fail(&format!(
            "release: --target {target} não é o host {host}; rode na matriz Linux/Windows (CI)"
        ));
    }
    if !no_build {
        let status = Command::new("cargo")
            .current_dir(root)
            .args(["build", "-p", "app", "--release", "--locked"])
            .status();
        match status {
            Ok(s) if s.success() => {}
            _ => return fail("release: cargo build --release falhou"),
        }
    }
    let exe_name = if cfg!(windows) {
        "engine.exe"
    } else {
        "engine"
    };
    let built = root.join("target/release").join(exe_name);
    if !built.is_file() {
        return fail(&format!(
            "release: binário ausente em {} (rode sem --no-build)",
            built.display()
        ));
    }
    let version = env!("CARGO_PKG_VERSION");
    let dir = out.join(format!("genflust-{version}-{target}"));
    if let Err(e) = fs::create_dir_all(&dir) {
        return fail(&format!(
            "release: não consegui criar {}: {e}",
            dir.display()
        ));
    }
    if let Err(e) = fs::copy(&built, dir.join(exe_name)) {
        return fail(&format!("release: não consegui copiar binário: {e}"));
    }
    let mut files: Vec<(String, u64, String)> = Vec::new();
    let mut record = |rel: &str, bytes: &[u8]| {
        files.push((rel.to_string(), bytes.len() as u64, sha256::hex(bytes)));
    };
    if let Ok(bytes) = fs::read(&built) {
        record(exe_name, &bytes);
    }
    let detect = if cfg!(windows) {
        "windows-x64"
    } else {
        "linux-x64"
    };
    let tool_src = root
        .join("tools/luau-analyze")
        .join(detect)
        .join(if cfg!(windows) {
            "luau-analyze.exe"
        } else {
            "luau-analyze"
        });
    let mut optional_tools = Vec::new();
    if tool_src.is_file() {
        let tool_name = if cfg!(windows) {
            "tools/luau-analyze.exe"
        } else {
            "tools/luau-analyze"
        };
        let dest = dir.join(tool_name);
        if let Some(parent) = dest.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            return fail(&format!("release: tools dir: {e}"));
        }
        if let Err(e) = fs::copy(&tool_src, &dest) {
            return fail(&format!("release: copiar ferramenta: {e}"));
        }
        if let Ok(bytes) = fs::read(&dest) {
            record(tool_name, &bytes);
        }
        optional_tools.push(format!("{tool_name},present"));
    } else {
        optional_tools.push("luau-analyze,absent".to_string());
    }
    if let Ok(bytes) = fs::read(root.join("tools/luau-analyze/LICENSE.txt"))
        && tool_src.is_file()
    {
        let _ = fs::create_dir_all(dir.join("tools"));
        let dest = dir.join("tools/LICENSE.luau.txt");
        if fs::write(&dest, &bytes).is_ok() {
            record("tools/LICENSE.luau.txt", &bytes);
        }
    }
    if let Ok(bytes) = fs::read(root.join("llms.txt"))
        && fs::write(dir.join("llms.txt"), &bytes).is_ok()
    {
        record("llms.txt", &bytes);
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let checksums: String = files
        .iter()
        .map(|(rel, _, hash)| format!("{hash}  {rel}\n"))
        .collect();
    let _ = fs::write(dir.join("checksums.sha256"), &checksums);
    let commit = git_commit(root);
    let rustc = rustc_version();
    let lock_hash = fs::read(root.join("Cargo.lock"))
        .map(|b| sha256::hex(&b))
        .unwrap_or_else(|_| "missing".into());
    let rows: Vec<String> = files
        .iter()
        .map(|(rel, bytes, hash)| format!("  {rel},{bytes},{hash}"))
        .collect();
    let provenance = format!(
        "name: genflust-engine\nversion: {version}\ntarget: {target}\nprofile: release\nrustc: {rustc}\ncommit: {commit}\nlock_sha256: {lock_hash}\nlto: fat\ncodegen_units: 1\nopt_level: 3\npanic: abort\nstrip: true\nfiles[{}]{{path,bytes,sha256}}:\n{}\noptional_tools[{}]{{tool,status}}:\n{}\n",
        files.len(),
        rows.join("\n"),
        optional_tools.len(),
        optional_tools
            .iter()
            .map(|t| format!("  {t}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    if let Err(e) = fs::write(dir.join("provenance.toon"), &provenance) {
        return fail(&format!("release: provenance: {e}"));
    }
    if verify && let Err(e) = verify_clean(root, &dir, exe_name) {
        return fail(&format!("release: clean install falhou: {e}"));
    }
    println!(
        "release: ok {} ({} files, sha256 {})",
        dir.display(),
        files.len() + 2,
        files
            .iter()
            .find(|f| f.0 == exe_name)
            .map(|f| f.2.clone())
            .unwrap_or_default()
    );
    if verify {
        println!("release: verify ok (clean install run/test/replay)");
    }
    ExitCode::SUCCESS
}

fn git_commit(root: &Path) -> String {
    if let Ok(v) = std::env::var("GITHUB_SHA") {
        return v;
    }
    Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn rustc_version() -> String {
    Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().replace(' ', "_"))
        .unwrap_or_else(|| "unknown".into())
}

fn verify_clean(root: &Path, package: &Path, exe_name: &str) -> Result<(), String> {
    let engine = package.join(exe_name);
    let tmp = std::env::temp_dir().join(format!("genflust-release-verify-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let src = tmp.join("src");
    copy_tree(&root.join("examples/hello"), &src).map_err(|e| format!("copy hello: {e}"))?;
    exec_ok(Command::new(&engine).current_dir(&src).args(["build"]))?;
    let clean = tmp.join("clean");
    fs::create_dir_all(&clean).map_err(|e| format!("clean dir: {e}"))?;
    fs::copy(&engine, clean.join(exe_name)).map_err(|e| format!("copy engine: {e}"))?;
    let pak = src.join("out/build/hello/game.pak");
    fs::copy(&pak, clean.join("game.pak")).map_err(|e| format!("copy pak: {e}"))?;
    exec_ok(
        Command::new(clean.join(exe_name))
            .current_dir(&clean)
            .args(["run", "--frames", "5"]),
    )?;
    exec_ok(
        Command::new(clean.join(exe_name))
            .current_dir(&clean)
            .args(["test"]),
    )?;
    exec_ok(
        Command::new(clean.join(exe_name))
            .current_dir(&clean)
            .args(["run", "--frames", "20", "--record", "--out", "out/in.toon"]),
    )?;
    exec_ok(
        Command::new(clean.join(exe_name))
            .current_dir(&clean)
            .args(["replay", "out/in.toon"]),
    )?;
    let _ = fs::remove_dir_all(&tmp);
    Ok(())
}

fn exec_ok(cmd: &mut Command) -> Result<(), String> {
    let out = cmd.output().map_err(|e| format!("exec: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{}: {} {}",
            cmd.get_program().to_string_lossy(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)?.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            if entry.file_name() != "out" {
                copy_tree(&from, &to)?;
            }
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    ExitCode::from(1)
}
