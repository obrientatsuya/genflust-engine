//! Interactive Live View (`engine live --window`, feature `editor`):
//! wraps `Project` in the `LiveBackend` boundary, watches project files for
//! hot reload / scene rebuild, and ingests agent/Live View actions.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use api::EngineError;
use editor_gpui::live_backend::{LiveBackend, LiveFrame, LiveOverlay};
use live::agent::AgentAction;

use crate::Project;
use crate::devcmd::Watcher;
use crate::live_feed::LiveFeed;

const POLL_MS: u64 = 200;

pub(crate) fn run(root: &Path, seed: u64, calm: bool) -> Result<(), EngineError> {
    let name = cli::EngineConfig::load(root)
        .map(|c| c.name)
        .unwrap_or_else(|_| "project".into());
    let backend = ProjectBackend::new(root, seed)?;
    editor_gpui::live_backend::run_live_window(Box::new(backend), root, &name, calm)
}

pub(crate) struct ProjectBackend {
    root: PathBuf,
    seed: u64,
    project: Project,
    watcher: Watcher,
    feed: LiveFeed,
    scene_path: Option<PathBuf>,
    scene_hash: u64,
    pending: Vec<AgentAction>,
    last_poll: Instant,
    broken: bool,
}

impl ProjectBackend {
    pub(crate) fn new(root: &Path, seed: u64) -> Result<Self, EngineError> {
        let project = Project::build(root, seed)?;
        let watcher = Watcher::new(root)?;
        let feed = LiveFeed::new(root);
        let scene_path = scene_path(root);
        let scene_hash = scene_path.as_deref().map(hash_file).unwrap_or(0);
        Ok(Self {
            root: root.to_path_buf(),
            seed,
            project,
            watcher,
            feed,
            scene_path,
            scene_hash,
            pending: Vec::new(),
            last_poll: Instant::now(),
            broken: false,
        })
    }

    fn poll_changes(&mut self) {
        let actions = self.feed.poll();
        self.pending.extend(actions);
        if self.watcher.changed() {
            self.watcher.refresh();
            let new_scene_hash = self.scene_path.as_deref().map(hash_file).unwrap_or(0);
            if new_scene_hash != self.scene_hash {
                self.scene_hash = new_scene_hash;
                self.rebuild();
            } else if self.broken {
                self.rebuild();
            } else if let Err(err) = self.project.hot_reload() {
                self.push_error(&err);
            }
        }
    }

    fn rebuild(&mut self) {
        match Project::build(&self.root, self.seed) {
            Ok(project) => {
                self.project = project;
                self.broken = false;
            }
            Err(err) => {
                self.push_error(&err);
                self.broken = true;
            }
        }
    }

    fn push_error(&mut self, err: &EngineError) {
        let mut action = AgentAction::new(
            "error",
            err.code,
            &format!("{} | fix: {}", err.msg, err.fix),
        );
        action.tone = Some("error".into());
        self.pending.push(action);
    }
}

impl LiveBackend for ProjectBackend {
    fn tick(&mut self, dt_ms: u32) {
        if self.last_poll.elapsed() >= Duration::from_millis(POLL_MS) {
            self.last_poll = Instant::now();
            self.poll_changes();
        }
        // dt_ms == 0 asks the backend to poll observation sources without
        // advancing simulation (paused Live View keeps watching the agent).
        if dt_ms == 0 || self.broken {
            return;
        }
        if let Err(err) = self.project.run_frames(1) {
            self.push_error(&err);
            self.broken = true;
        }
    }

    fn frame(&self) -> LiveFrame {
        let fb = self.project.framebuffer();
        let palette = self.project.palette();
        let colors: Vec<u32> = (0..palette.colors.len())
            .map(|i| {
                let c = palette.rgba(i as u8);
                (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
            })
            .collect();
        let overlays = self
            .project
            .live_boxes()
            .into_iter()
            .map(|(key, x, y, w, h)| LiveOverlay { key, x, y, w, h })
            .collect();
        LiveFrame {
            tick: self.project.clock.frame,
            width: fb.width as u32,
            height: fb.height as u32,
            pixels: fb.pixels().to_vec(),
            colors,
            overlays,
        }
    }

    fn queue_input(&mut self, key: &str, down: bool) {
        self.project.queue_input(key, down);
    }

    fn restart(&mut self) {
        self.broken = false;
        self.scene_hash = self.scene_path.as_deref().map(hash_file).unwrap_or(0);
        self.watcher.refresh();
        self.last_poll = Instant::now();
        match Project::build(&self.root, self.seed) {
            Ok(project) => self.project = project,
            Err(err) => {
                self.push_error(&err);
                self.broken = true;
            }
        }
    }

    fn drain_actions(&mut self) -> Vec<AgentAction> {
        let mut out = std::mem::take(&mut self.pending);
        let tick = self.project.clock.frame;
        for action in &mut out {
            if action.tick == 0 {
                action.tick = tick;
            }
        }
        out
    }
}

fn scene_path(root: &Path) -> Option<PathBuf> {
    let config = cli::EngineConfig::load(root).ok()?;
    config.scene.map(|rel| root.join(rel))
}

fn hash_file(path: &Path) -> u64 {
    std::fs::read(path)
        .map(|bytes| crate::fingerprint::fnv1a(&bytes))
        .unwrap_or(0)
}
