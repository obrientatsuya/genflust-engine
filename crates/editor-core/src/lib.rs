//! Núcleo do editor opcional (ENGINE_VISION2 §6.4): shell, painéis, canvas e
//! sessão de edição de sprite independentes de UI e do runtime do jogo. A UI
//! GPUI (`editor-gpui`) consome estes tipos; CLI/headless é a verdade.

mod canvas;
mod document;
mod editor_tools;
mod frames;
mod history;
mod import;
mod import_png;
mod import_psd;
mod keymap;
mod meta_edit;
mod paint;
mod palette_ops;
mod palette_remap;
mod persist;
mod pixels;
mod preview;
mod save;
mod scene_doc;
mod scene_doc_controller;
mod scene_doc_diagnose;
mod scene_doc_diff;
mod scene_doc_edit;
mod scene_doc_entities;
mod scene_doc_field;
mod scene_doc_messages;
mod scene_doc_ops;
mod scene_doc_override;
mod scene_doc_persist;
mod scene_doc_raw;
mod scene_doc_relations;
mod scene_doc_types;
mod scene_doc_validate;
mod scene_doc_values;
mod scene_doc_view;
mod scene_doc_view_controller;
mod scene_doc_view_fields;
mod selection;
mod selection_ops;
mod session;
mod session_ops;
mod shell;
mod shell_extra;
mod structure;
mod tileset_edit;
mod timeline;
mod vfx_edit;
mod vfx_edit_fx;
mod vfx_history;
mod vfx_session;
mod workspace;

pub use assets::LoopMode;
pub use canvas::{CanvasAction, CanvasState, MAX_ZOOM, MIN_ZOOM};
pub use document::{
    SpriteDocument, diagnose_references, open_sprite, references_sprite, validate_project,
    validate_sprite_name,
};
pub use editor_tools::{EditorToolHost, SceneDataInspector};
pub use history::{DEFAULT_HISTORY_BYTES, History, SessionSnapshot};
pub use import::{ImportSummary, RawImage, load_import_image};
pub use keymap::CanvasKeymap;
pub use palette_ops::{ChangeScope, render_palette};
pub use palette_remap::RemapPolicy;
pub use persist::{ConflictPolicy, sidecar_snapshot};
pub use pixels::{Symmetry, TRANSPARENT, ellipse_points, flood_fill, line_points, rect_points};
pub use preview::{Preview, preview_1x, preview_scaled};
pub use scene_doc_diagnose::SceneDiagnosticPointer;
pub use scene_doc_ops::SceneBatchPreview;
pub use scene_doc_persist::{PersistEntry, RuntimeValue};
pub use scene_doc_relations::ParentPreview;
pub use scene_doc_types::{
    ADDABLE_COMPONENTS, ComponentChoice, FieldOrigin, FieldSpecView, LOGICAL_SLOTS, MAX_HISTORY,
    SceneComponentView, SceneDiffEntry, SceneDoc, SceneEntityView, SceneFieldView, SceneMarker,
    SceneMessageView, SceneOp,
};
pub use selection::{Clipboard, Selection};
pub use session::{EditSession, OnionSkin, Tool};
pub use shell::{Panel, ShellAction, ShellState};
pub use tileset_edit::TileMapSession;
pub use timeline::{OnionLayer, TimelinePreview};
pub use vfx_edit::{CompositionStep, CurveProperty};
pub use vfx_history::{VFX_HISTORY_BYTES, VfxHistory};
pub use vfx_session::{VfxIssue, VfxSession};
pub use workspace::Workspace;
