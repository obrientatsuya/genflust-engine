//! `engine dev` (ENG-04-04): watcher por polling de arquivos, hot reload
//! preservando dados compatíveis, pausa/recuperação em falha de script e
//! execução headless limitada por `--frames`/`--timeout` (viewer na feature
//! desktop usa o mesmo ciclo).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use api::{EngineError, Formatter};

use crate::Project;

pub struct Watcher {
    root: PathBuf,
    last: u64,
}

impl Watcher {
    pub fn new(root: &Path) -> Result<Self, EngineError> {
        let root = root.to_path_buf();
        let last = watch_hash(&root).map_err(watch_err)?;
        Ok(Self { root, last })
    }

    pub fn changed(&self) -> bool {
        watch_hash(&self.root)
            .map(|h| h != self.last)
            .unwrap_or(false)
    }

    pub fn refresh(&mut self) {
        if let Ok(h) = watch_hash(&self.root) {
            self.last = h;
        }
    }
}

fn watch_err(e: std::io::Error) -> EngineError {
    EngineError::new(
        "E140",
        format!("não consegui observar o projeto: {e}"),
        "verifique permissões da pasta do projeto",
    )
}

fn watch_hash(root: &Path) -> std::io::Result<u64> {
    let mut files = Vec::new();
    walk(root, root, &mut files)?;
    files.sort();
    let mut data = Vec::new();
    for rel in files {
        data.extend_from_slice(rel.to_string_lossy().as_bytes());
        data.push(0);
        if let Ok(bytes) = std::fs::read(root.join(&rel)) {
            data.extend_from_slice(&bytes);
        }
        data.push(0xff);
    }
    Ok(crate::fingerprint::fnv1a(&data))
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if matches!(
                name.as_str(),
                "out" | "target" | ".git" | ".gitnexus" | "node_modules"
            ) {
                continue;
            }
            walk(root, &path, out)?;
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_path_buf());
        }
    }
    Ok(())
}

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    seed: u64,
    frames: Option<u64>,
    timeout_ms: Option<u64>,
    overlay: bool,
    select: Option<u64>,
) -> Result<i32, EngineError> {
    let mut project = Project::build(root, seed)?;
    if overlay {
        project.set_overlay(select);
    }
    project.run_frames(0)?;
    let mut watcher = Watcher::new(root)?;
    let started = Instant::now();
    let deadline = timeout_ms.unwrap_or(5_000);
    let mut done = 0u64;
    let mut paused: Option<EngineError> = None;
    loop {
        if watcher.changed() {
            watcher.refresh();
            match project.hot_reload() {
                Ok(()) => {
                    if paused.take().is_some() {
                        println!("reload: recovered");
                    } else {
                        println!("reload: ok");
                    }
                }
                Err(err) => {
                    let _ = cli::report_error(&err, fmt);
                    paused = Some(err);
                }
            }
        }
        if let Some(err) = paused.as_ref() {
            if started.elapsed().as_millis() as u64 >= deadline {
                return Err(err.clone());
            }
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        if let Some(max) = frames
            && done >= max
        {
            break;
        }
        if started.elapsed().as_millis() as u64 >= deadline {
            break;
        }
        let backup = project.snapshot()?;
        if let Err(err) = project.run_frames(1) {
            let _ = project.restore(&backup);
            let _ = cli::report_error(&err, fmt);
            paused = Some(err);
            continue;
        }
        done += 1;
    }
    println!("dev: ok");
    Ok(0)
}
