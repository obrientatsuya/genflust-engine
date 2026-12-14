//! Modelo do comando parseado (ENGINE_VISION2 §5). A execução e a composição
//! ficam no `app`; este crate só descreve a entrada e a saída.

use std::path::PathBuf;

pub struct Cli {
    pub format: String,
    pub seed: u64,
    pub seed_set: bool,
    pub frames: u64,
    pub frames_set: bool,
    pub frame_list: Option<Vec<u64>>,
    pub frame: Option<u64>,
    pub filter: Option<String>,
    pub full: bool,
    pub out: PathBuf,
    pub out_set: bool,
    pub record: bool,
    pub replay: Option<PathBuf>,
    pub diff: Vec<PathBuf>,
    pub overlay: bool,
    pub select: Option<u64>,
    pub window: bool,
    pub log: bool,
    pub vsync: bool,
    pub stats: bool,
    /// `engine test/cycle --expect "expr @frame N"` (repetível).
    pub expect: Vec<String>,
    /// `engine new <nome>`.
    pub name: Option<String>,
    /// `engine snapshot save|restore <arquivo>`.
    pub snapshot_action: Option<String>,
    pub snapshot_path: Option<PathBuf>,
    pub command: Command,
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Run,
    State,
    Log,
    Replay,
    Filmstrip,
    Ascii,
    Profile,
    Bench,
    Diff,
    Screenshot,
    Check,
    Test,
    Cycle,
    New,
    Snapshot,
}
