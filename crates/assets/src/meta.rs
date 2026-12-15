//! Tipos do sidecar TOML de asset (ENGINE_VISION2 §4.8 / §6.1): animações,
//! fps, pivô, hitbox, camadas, sockets, slices, ramps, timeline e tileset.
//! Validação em `meta_check`, leitura/escrita em `meta_io`.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopMode {
    #[default]
    Forward,
    PingPong,
    Once,
}

impl LoopMode {
    pub fn label(self) -> &'static str {
        match self {
            LoopMode::Forward => "forward",
            LoopMode::PingPong => "ping_pong",
            LoopMode::Once => "once",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Animation {
    pub name: String,
    #[serde(default)]
    pub from: u32,
    #[serde(default)]
    pub to: u32,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default)]
    pub mode: LoopMode,
}

fn default_fps() -> u32 {
    8
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    #[serde(default = "default_true")]
    pub visible: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Socket {
    pub name: String,
    pub x: f32,
    pub y: f32,
}

/// Retângulo de slice com margens de 9-slice `[left, right, top, bottom]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slice {
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    #[serde(default)]
    pub margin: [u32; 4],
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Ramp {
    pub name: String,
    #[serde(default)]
    pub colors: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TimelineTag {
    pub name: String,
    #[serde(default)]
    pub from: u32,
    #[serde(default)]
    pub to: u32,
    #[serde(default)]
    pub mode: LoopMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TilesetMeta {
    pub tile_width: u32,
    pub tile_height: u32,
    #[serde(default)]
    pub margin_x: u32,
    #[serde(default)]
    pub margin_y: u32,
    #[serde(default)]
    pub spacing: u32,
    #[serde(default)]
    pub first_index: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetMeta {
    pub frames: u32,
    pub fps: u32,
    pub pivot: Option<[f32; 2]>,
    pub hitbox: Option<[f32; 4]>,
    pub tags: Vec<String>,
    #[serde(
        rename = "animation",
        alias = "animations",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub animations: Vec<Animation>,
    #[serde(
        rename = "layer",
        alias = "layers",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub layers: Vec<Layer>,
    #[serde(
        rename = "socket",
        alias = "sockets",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub sockets: Vec<Socket>,
    #[serde(
        rename = "slice",
        alias = "slices",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub slices: Vec<Slice>,
    #[serde(
        rename = "ramp",
        alias = "ramps",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub ramps: Vec<Ramp>,
    #[serde(
        rename = "timeline",
        alias = "timeline_tags",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub timeline: Vec<TimelineTag>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub frame_durations: Vec<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tileset: Option<TilesetMeta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_height: Option<u32>,
    /// FNV do PNG par (detecta par PNG/TOML inconsistente após escrita parcial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_hash: Option<String>,
}

/// Ajusta defaults históricos (frames/fps ausentes = 1/8).
pub fn normalise_meta(meta: &mut AssetMeta) {
    if meta.frames == 0 {
        meta.frames = 1;
    }
    if meta.fps == 0 {
        meta.fps = 8;
    }
}
