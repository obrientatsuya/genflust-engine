//! Performance report (ENG-06-03): boot, release binary size and idle RSS
//! compared against the 100 ms / 5 MB / 30 MB targets.
use super::{Machine, binary_for};

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

pub(super) fn report(root: &Path, machine: &Machine, args: &[String]) -> ExitCode {
    let engine = match binary_for(root, &machine.profile) {
        Ok(path) => path,
        Err(e) => {
            eprintln!("perf-report: {e}");
            return ExitCode::from(1);
        }
    };
    let release_rel = if cfg!(windows) {
        "target/release/engine.exe"
    } else {
        "target/release/engine"
    };
    let binary = root.join(release_rel);
    let (binary_label, binary_bytes) = match fs::metadata(&binary) {
        Ok(meta) => (release_rel.to_string(), meta.len()),
        Err(_) => ("target/release/engine (ausente)".into(), 0),
    };
    let runtime_bin = engine
        .strip_prefix(root)
        .unwrap_or(&engine)
        .to_string_lossy()
        .replace('\\', "/");
    let project = root.join("examples").join("hello");
    let mut boot_ms = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        let output = Command::new(&engine)
            .args(["check"])
            .current_dir(&project)
            .output();
        if output.as_ref().is_ok_and(|o| o.status.success()) {
            boot_ms.push(start.elapsed().as_secs_f64() * 1000.0);
        }
    }
    boot_ms.sort_by(|a, b| a.total_cmp(b));
    let boot = boot_ms.get(boot_ms.len() / 2).copied().unwrap_or(f64::NAN);
    let rss = sample_idle_rss(&engine, &project);
    let binary_mb = binary_bytes as f64 / (1024.0 * 1024.0);
    let mut out = String::new();
    out.push_str(&format!(
        "# Performance report — {}\n\nhardware: {} · profile: {} · tier: {}\n\n",
        machine.hardware, machine.hardware, machine.profile, machine.tier
    ));
    out.push_str("| Metric | Observed | Target | Status |\n|---|---:|---:|---|\n");
    out.push_str(&format!(
        "| Binary size (release) | {:.2} MB | <= 5 MB | {} |\n",
        binary_mb,
        if binary_bytes > 0 && binary_mb <= 5.0 {
            "ok"
        } else {
            "over/absent"
        }
    ));
    out.push_str(&format!(
        "| Boot (`engine check`, median of 5) | {:.2} ms | <= 100 ms | {} |\n",
        boot,
        if boot <= 100.0 { "ok" } else { "over" }
    ));
    match rss {
        Some(kb) => out.push_str(&format!(
            "| Idle RSS (`engine run` headless) | {:.2} MB | <= 30 MB | {} |\n",
            kb as f64 / 1024.0,
            if kb <= 30 * 1024 { "ok" } else { "over" }
        )),
        None => out.push_str("| Idle RSS | unavailable on this host | <= 30 MB | unknown |\n"),
    }
    out.push_str(&format!(
        "| Headless fps baseline | {:.0} | 95% floor = {:.0} | declared |\n",
        machine.fps,
        machine.fps * 0.95
    ));
    out.push_str(&format!(
        "| Sample policy | warmup {} + sample {} ×2, profile {} | — | declared |\n",
        machine.warmup_frames, machine.sample_frames, machine.profile
    ));
    out.push_str(&format!(
        "release binary: `{binary_label}` · boot/RSS binary: `{runtime_bin}`\n"
    ));
    if let Some(i) = args.iter().position(|a| a == "--out")
        && let Some(path) = args.get(i + 1)
        && let Err(e) = fs::write(path, &out)
    {
        eprintln!("perf-report: não consegui escrever {path}: {e}");
        return ExitCode::from(1);
    }
    print!("{out}");
    ExitCode::SUCCESS
}

pub(super) fn sample_idle_rss(engine: &Path, project: &Path) -> Option<u64> {
    let mut child = Command::new(engine)
        .args(["run", "--frames", "1000000"])
        .current_dir(project)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let pid = child.id();
    let mut peak = None;
    for _ in 0..6 {
        std::thread::sleep(Duration::from_millis(80));
        if let Some(kb) = child_rss_kb(pid) {
            peak = Some(peak.unwrap_or(0u64).max(kb));
        }
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::io::stdout().flush();
    peak
}

/// Portable process RSS in KiB (Windows via PowerShell CIM, Linux via /proc).
fn child_rss_kb(pid: u32) -> Option<u64> {
    if cfg!(windows) {
        let script = format!("(Get-Process -Id {pid} -ErrorAction SilentlyContinue).WorkingSet64");
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        return text.trim().parse::<u64>().ok().map(|bytes| bytes / 1024);
    }
    if cfg!(target_os = "linux") {
        let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                return rest.split_whitespace().next()?.parse().ok();
            }
        }
    }
    None
}
