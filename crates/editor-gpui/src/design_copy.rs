//! SCRIPTORIUM UI copy register and the text-affordance ban list.
//!
//! Contract: contracts/ui-contracts.md section 7. Pure module compiled
//! without `gpui` so the copy tests run on the default build. State glyphs
//! live here too: state is never carried by colour alone.

/// Phrases that must not survive anywhere in `crates/editor-gpui/src`.
pub const BANNED_COPY: &[&str] = &[
    "Loop and fps come from the animation metadata.",
    "Uses the Name above; choose a fresh name before importing.",
    "Creates assets/<name>.png + sidecar TOML.",
    "Document matches disk. Edits stay staged until Save.",
    "Ctrl+S saves. New / Import creates a sprite or imports PSD/PNG.",
    "This project runs from main.luau.",
    "Click an entity in the scene or the game.",
    "Select an entity in the outliner or stage.",
    "Select a tick above to inspect the event.",
    "Run a command or edit a file. Actions appear here.",
    "No actions yet. File edits, checks and trace events appear here.",
    "Waiting for the agent",
    "Click/drag stage to select and move",
    "320x180 scene space | click to select, drag to move Transform",
    "Live preview | runtime Juice engine | same seed, same pixels",
    "DRAW -> FRAMES -> PLAY -> SAVE",
    "Drop PSD/PNG to import",
    "1x",
];

// State glyphs (contract section 6): the glyph is the state, colour is a hint.
pub const STAMP_OK: &str = "[+]";
pub const STAMP_ERROR: &str = "[x]";
pub const STAMP_WARN: &str = "[!]";
pub const STAMP_INFO: &str = "[i]";
pub const STAMP_CHANGE: &str = "[~]";
pub const STAMP_NEW: &str = "[*]";
pub const STAMP_LIVE: &str = "[>]";
pub const STAMP_PAUSED: &str = "[||]";
pub const SELECT_PREFIX: &str = ">";
pub const RAIL_MARKER: &str = ">";

// Brand and surface names.
pub const GENFLUST: &str = "GENFLUST";
pub const LIVE: &str = "LIVE";
pub const PAUSED: &str = "PAUSED";
pub const SPRITES: &str = "SPRITES";
pub const VFX: &str = "VFX";
pub const SCENES: &str = "SCENES";

// Transport and verb buttons.
pub const PAUSE: &str = "Pause";
pub const RESUME: &str = "Resume";
pub const STEP: &str = "Step";
pub const RESTART: &str = "Restart";
pub const FIRE: &str = "Fire";
pub const RESET: &str = "Reset";
pub const SAVE: &str = "Save";
pub const RELOAD: &str = "Reload";
pub const UNDO: &str = "Undo";
pub const REDO: &str = "Redo";
pub const COMMANDS: &str = "Commands";
pub const VALIDATE: &str = "Validate";
pub const GUIDE: &str = "Guide";
pub const NEW_IMPORT: &str = "New / Import";
pub const CLOSE: &str = "Close";
pub const CREATE_SPRITE: &str = "Create sprite";
pub const IMPORT_FILE: &str = "Import file";
pub const APPLY: &str = "Apply";
pub const APPLY_RESOLUTION: &str = "Apply resolution";
pub const FORCE_SAVE: &str = "Force save";
pub const RELOAD_ASSET: &str = "Reload asset";

// Section titles.
pub const SCENE: &str = "Scene";
pub const COMPONENTS: &str = "Components";
pub const ENTITY: &str = "Entity";
pub const ASSETS: &str = "Assets";
pub const FILES: &str = "Files";
pub const LAYERS: &str = "Layers";
pub const OUTLINER: &str = "Outliner";
pub const INSERT_PRESET: &str = "Insert preset";
pub const MARKERS: &str = "Markers";
pub const AGENT: &str = "Agent";
pub const TIMELINE: &str = "Timeline";
pub const STAGE: &str = "Stage";
pub const SPRITE: &str = "Sprite";
pub const FRAMES: &str = "Frames";
pub const PALETTE: &str = "Palette";
pub const ANIMATIONS: &str = "Animations";
pub const QUICK_GUIDE: &str = "Quick guide";
pub const NEW_SPRITE: &str = "New sprite";
pub const IMPORT_PSD: &str = "Import PSD / PNG";
pub const PROJECT_RES: &str = "Project resolution";
pub const WORKBENCH: &str = "Workbench setup";
pub const PENDING_CHANGES: &str = "Pending changes";
pub const DIAGNOSTICS: &str = "Diagnostics";
pub const EFFECTS: &str = "Effects";
pub const COMPOSITION: &str = "Composition";
pub const DEPENDENCIES: &str = "Dependencies";

// Short state and affordance copy.
pub const READY: &str = "Ready";
pub const IN_SYNC: &str = "In sync";
pub const NO_SCENE: &str = "No scene";
pub const NO_ENTITY: &str = "No entity";
pub const NO_MATCH: &str = "No match";
pub const NO_TICK: &str = "No tick";
pub const NO_DIAGNOSTICS: &str = "No diagnostics";
pub const IDLE: &str = "Idle";
pub const LIVE_PREVIEW: &str = "Live preview";
pub const SELECT_FIRST: &str = "Select first";
pub const ADD_PLAYER: &str = "Add player";
pub const SELECT_ENTITY: &str = "Select entity";
pub const SCALE_ONE: &str = "1:1";
pub const DRAG_MOVE: &str = "Drag move";
pub const DRAW: &str = "Draw";
pub const PLAY: &str = "Play";

/// Every centralised UI text; each entry is tested for the copy limits.
pub const TEXTS: &[&str] = &[
    GENFLUST,
    LIVE,
    PAUSED,
    SPRITES,
    VFX,
    SCENES,
    PAUSE,
    RESUME,
    STEP,
    RESTART,
    FIRE,
    RESET,
    SAVE,
    RELOAD,
    UNDO,
    REDO,
    COMMANDS,
    VALIDATE,
    GUIDE,
    NEW_IMPORT,
    CLOSE,
    CREATE_SPRITE,
    IMPORT_FILE,
    APPLY,
    APPLY_RESOLUTION,
    FORCE_SAVE,
    RELOAD_ASSET,
    SCENE,
    COMPONENTS,
    ENTITY,
    ASSETS,
    FILES,
    LAYERS,
    OUTLINER,
    INSERT_PRESET,
    MARKERS,
    AGENT,
    TIMELINE,
    STAGE,
    SPRITE,
    FRAMES,
    PALETTE,
    ANIMATIONS,
    QUICK_GUIDE,
    NEW_SPRITE,
    IMPORT_PSD,
    PROJECT_RES,
    WORKBENCH,
    PENDING_CHANGES,
    DIAGNOSTICS,
    EFFECTS,
    COMPOSITION,
    DEPENDENCIES,
    READY,
    IN_SYNC,
    NO_SCENE,
    NO_ENTITY,
    NO_MATCH,
    NO_TICK,
    NO_DIAGNOSTICS,
    IDLE,
    LIVE_PREVIEW,
    SELECT_FIRST,
    ADD_PLAYER,
    SELECT_ENTITY,
    SCALE_ONE,
    DRAG_MOVE,
    DRAW,
    PLAY,
    STAMP_OK,
    STAMP_ERROR,
    STAMP_WARN,
    STAMP_INFO,
    STAMP_CHANGE,
    STAMP_NEW,
    STAMP_LIVE,
    STAMP_PAUSED,
];
