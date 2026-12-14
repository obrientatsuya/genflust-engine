//! Fase 4: snapshot atômico/checksum/identidade/retenção e checkpoint Git
//! isolado em engine/auto (opt-out, branch ocupada, sem git, conflitos).

mod common;

use std::process::Command;

use app::Project;
use common::{project, run_engine, scratch, write};

fn moving(dir: &std::path::Path) {
    write(
        dir,
        "engine.toml",
        "name = \"snap\"\n[input]\nright = [\"right\"]\n",
    );
    write(
        dir,
        "main.luau",
        r#"--!strict
function load() ent.new("player", 0, 0) end
function update(dt: number)
  local p = ent.each("player")[1]
  local x, y = ent.pos(p)
  local d = if input.down("right") then 1 else 0
  ent.set_pos(p, x + 1 + d, y)
end
function draw()
  gfx.clear(0)
  local p = ent.each("player")[1]
  local x, y = ent.pos(p)
  gfx.rect(math.floor(x), math.floor(y), 4, 4, 7)
end
"#,
    );
}

#[test]
fn snapshot_checksum_identity_atomic_and_input_state() {
    let dir = scratch("snap");
    moving(&dir);
    let path = dir.join("out/snap.toml");
    let mut p = Project::build(&dir, 42).unwrap();
    p.queue_input("right", true);
    p.run_frames(2).unwrap();
    p.save_snapshot(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("format = \"genflust-snapshot\""));
    assert!(text.contains("checksum ="));
    assert!(
        !dir.join("out")
            .read_dir()
            .unwrap()
            .any(|e| { e.unwrap().file_name().to_string_lossy().contains("tmp-") })
    );

    // Restaura input down + estado em projeto novo.
    let mut q = Project::build(&dir, 42).unwrap();
    q.restore_file(&path).unwrap();
    assert_eq!(q.clock.frame, 2);
    assert_eq!(q.frame_hash, p.frame_hash);
    assert!(
        q.input
            .lock()
            .unwrap()
            .snapshot_state()
            .0
            .contains(&"right".to_string())
    );

    // Checksum inválido = E045 sem mutar o projeto.
    let tampered = dir.join("out/tampered.toml");
    std::fs::write(&tampered, text.replace("frame_hash = ", "frame_hash = 1")).unwrap();
    let frame = q.clock.frame;
    let err = q.restore_file(&tampered).unwrap_err();
    assert_eq!(err.code, "E045");
    assert_eq!(q.clock.frame, frame);

    // Identidade de código divergente = E046.
    let original = std::fs::read_to_string(dir.join("main.luau")).unwrap();
    write(&dir, "main.luau", &format!("{original}\n-- mudou\n"));
    let mut r = Project::build(&dir, 42).unwrap();
    let err = r.restore_file(&path).unwrap_err();
    assert_eq!(err.code, "E046");
    assert_eq!(r.clock.frame, 0);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn snapshot_directory_retention_keeps_newest() {
    let dir = scratch("retention");
    moving(&dir);
    write(
        &dir,
        "engine.toml",
        "name = \"snap\"\n[snapshot]\nkeep = 2\n[input]\nright = [\"right\"]\n",
    );
    for _ in 0..3 {
        let out = run_engine(&dir, &["snapshot", "save", "out/snaps", "--frames", "1"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let mut files: Vec<String> = std::fs::read_dir(dir.join("out/snaps"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    files.sort();
    assert_eq!(files, vec!["snap-000002.toml", "snap-000003.toml"]);
    let restore = run_engine(&dir, &["snapshot", "restore", "out/snaps/snap-000003.toml"]);
    assert_eq!(restore.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&restore.stdout).contains("frame"));
    std::fs::remove_dir_all(&dir).ok();
}

fn git(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn git_out(dir: &std::path::Path, args: &[&str]) -> String {
    let out = git(dir, args);
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn init_repo(dir: &std::path::Path) {
    assert!(git(dir, &["init", "-q"]).status.success());
    let _ = git(dir, &["config", "user.email", "engine@test.local"]);
    let _ = git(dir, &["config", "user.name", "Engine Test"]);
    let _ = git(dir, &["config", "commit.gpgsign", "false"]);
    let _ = git(dir, &["add", "engine.toml", "main.luau"]);
    let commit = git(dir, &["commit", "-q", "-m", "initial"]);
    assert!(
        commit.status.success(),
        "{}",
        String::from_utf8_lossy(&commit.stderr)
    );
}

#[test]
fn git_checkpoint_is_isolated_and_respects_policy() {
    let dir = scratch("gitcp");
    project(&dir, "  ent.set(ent.each(\"player\")[1], \"tick\", 1)");
    init_repo(&dir);
    let head_before = String::from_utf8_lossy(&git(&dir, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_string();
    let branch_before =
        String::from_utf8_lossy(&git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).stdout)
            .trim()
            .to_string();
    // Trabalho do usuário: arquivo staged, segredo e artefato local.
    write(&dir, "notes.txt", "trabalho do usuario\n");
    write(&dir, ".env", "SECRET=1\n");
    write(&dir, "out/local.txt", "artefato\n");
    assert!(git(&dir, &["add", "notes.txt"]).status.success());

    let out = run_engine(&dir, &["cycle"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("cycle: ok"));
    assert!(
        stdout.contains("checkpoint: engine/auto"),
        "stdout: {stdout}"
    );
    assert_eq!(
        String::from_utf8_lossy(&git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).stdout).trim(),
        branch_before,
        "branch do usuário intacta"
    );
    assert_eq!(
        String::from_utf8_lossy(&git(&dir, &["rev-parse", "HEAD"]).stdout).trim(),
        head_before,
        "HEAD do usuário intacto"
    );
    let staged = git_out(&dir, &["diff", "--cached", "--name-only"]);
    assert!(
        staged.contains("notes.txt"),
        "index do usuário intacto: {staged}"
    );
    let tree = git_out(&dir, &["ls-tree", "-r", "engine/auto", "--name-only"]);
    assert!(tree.contains("main.luau"));
    assert!(!tree.contains(".env"), "segredo fora: {tree}");
    assert!(!tree.contains("out/"), "artefato fora: {tree}");
    assert!(
        !tree.contains("notes.txt"),
        "trabalho não-engine fora: {tree}"
    );
    let msg = git_out(&dir, &["log", "-1", "--format=%s%n%b", "engine/auto"]);
    assert!(msg.contains("engine: cycle ok"));
    assert!(msg.contains("checkpoint automático"));
    let commit1 = String::from_utf8_lossy(&git(&dir, &["rev-parse", "engine/auto"]).stdout)
        .trim()
        .to_string();

    // Sem mudanças: não cria checkpoint novo.
    let again = run_engine(&dir, &["cycle"]);
    assert_eq!(again.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&again.stdout).contains("checkpoint: engine/auto"));
    assert_eq!(
        String::from_utf8_lossy(&git(&dir, &["rev-parse", "engine/auto"]).stdout).trim(),
        commit1
    );

    // Opt-out por configuração.
    write(
        &dir,
        "engine.toml",
        "name = \"p4\"\n[auto]\ncheckpoint = false\n",
    );
    write(
        &dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    let opted = run_engine(&dir, &["cycle"]);
    assert_eq!(opted.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&opted.stdout).contains("checkpoint: engine/auto"));
    assert_eq!(
        String::from_utf8_lossy(&git(&dir, &["rev-parse", "engine/auto"]).stdout).trim(),
        commit1
    );
    // Opt-out por env funciona mesmo com config ligado.
    write(&dir, "engine.toml", "name = \"p4\"\n");
    write(
        &dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt) end\nfunction draw() gfx.clear(1) end\n",
    );
    let env_out = Command::new(common::engine())
        .arg("cycle")
        .current_dir(&dir)
        .env("ENGINE_AUTO_CHECKPOINT", "0")
        .output()
        .unwrap();
    assert_eq!(env_out.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&env_out.stdout).contains("checkpoint: engine/auto"));

    // Branch ocupada (lock) e conflito (MERGE_HEAD) pulam com diagnóstico.
    write(&dir, ".git/engine-auto.lock", "1");
    let busy = run_engine(&dir, &["cycle"]);
    assert_eq!(busy.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&busy.stderr).contains("checkpoint: pulado (branch_busy"));
    std::fs::remove_file(dir.join(".git/engine-auto.lock")).unwrap();
    write(&dir, ".git/MERGE_HEAD", "deadbeef\n");
    let conflict = run_engine(&dir, &["cycle"]);
    assert_eq!(conflict.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&conflict.stderr).contains("checkpoint: pulado (conflict"));
    std::fs::remove_file(dir.join(".git/MERGE_HEAD")).unwrap();
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn git_checkpoint_is_clear_without_git() {
    let dir = scratch("nogit");
    project(&dir, "");
    let out = run_engine(&dir, &["cycle"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("cycle: ok"));
    assert!(!String::from_utf8_lossy(&out.stdout).contains("checkpoint"));
    assert!(String::from_utf8_lossy(&out.stderr).is_empty());
    std::fs::remove_dir_all(&dir).ok();
}
