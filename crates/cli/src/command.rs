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
    /// `engine rewind <frames>` (quantidade a voltar).
    pub rewind_back: Option<u64>,
    /// `engine why <pergunta>` (palavras unidas).
    pub query: String,
    /// `engine eval "<luau>"`.
    pub eval_code: Option<String>,
    /// `engine plugin add|rm|list|info [nome]`.
    pub plugin_action: Option<String>,
    pub plugin_name: Option<String>,
    /// `engine playtest/dev --timeout <ms>`.
    pub timeout_ms: Option<u64>,
    /// `engine api --emit api|d.luau|editor|docs`.
    pub emit: Option<String>,
    /// Orçamento de saída em tokens (padrão 500; `--full` desliga).
    pub budget: usize,
    pub budget_set: bool,
    /// Delta `--since last` (state/log).
    pub since: bool,
    /// Página 1-based de saída truncada.
    pub page: usize,
    /// `engine live --theme <tema>` e `--calm`.
    pub theme: Option<String>,
    pub calm: bool,
    /// `engine telemetry on|off|export` / `engine mcp install <agente>`.
    pub action: Option<String>,
    pub action_arg: Option<String>,
    /// `engine new --template platformer|topdown|shmup|puzzle`.
    pub template: Option<String>,
    /// Posicionais extras (`engine art todo <nome> <tamanho> <frames> <desc>`).
    pub extra: Vec<String>,
    /// `engine record --fps N --scale N` e `engine live --sound`.
    pub fps: u32,
    pub scale: u32,
    pub sound: bool,
    /// engine edit sprite <name> --size WxH / --import file.psd.
    pub size: Option<String>,
    pub import: Option<PathBuf>,
    /// engine new <name> --resolution WxH.
    pub resolution: Option<String>,
    /// engine build --target linux|windows / --profile dev|release.
    pub target: Option<String>,
    pub profile: Option<String>,
    /// `engine net` (host/join headless): identidade e endere?os manuais.
    pub net_player: u8,
    pub net_players: u8,
    pub net_bind: Option<String>,
    pub net_peers: Vec<String>,
    pub net_dht_bootstrap: Vec<String>,
    pub net_stun: Vec<String>,
    pub net_relay: Option<String>,
    pub net_turn: Option<String>,
    pub net_turn_user: Option<String>,
    pub net_turn_pass: Option<String>,
    pub net_room: Option<String>,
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
    Api,
    Eval,
    Dev,
    Rewind,
    Playtest,
    Why,
    Plugin,
    Map,
    Status,
    Resume,
    Docs,
    Examples,
    Search,
    Telemetry,
    Mcp,
    Live,
    Assets,
    Art,
    Scaffold,
    Edit,
    Record,
    Build,
    Board,
    Net,
}
