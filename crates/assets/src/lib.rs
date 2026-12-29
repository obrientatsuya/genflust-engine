//! Assets (ENGINE_VISION2 §4.8): PNG → sprites indexados, registro por nome e
//! placeholders automáticos. Fonte da verdade: PNG + TOML; `.pak` é futuro.
mod animation;
pub mod atlas;
mod autotile;
mod meta;
mod meta_bin;
mod meta_check;
mod meta_io;
mod pak_assets;
mod pak_assets_read;
mod pathfind;
mod png;
mod registry;
mod registry_maps;
mod tilemap;

pub use png::load_png;

pub use animation::{FrameSample, frame_sequence, frame_ticks, sample_animation};
pub use autotile::{
    Autotile, AutotileRule, DIRS, dirs_for_mask, mask_for_dirs, resolve, resolve_or_base,
    rule_warnings,
};
pub use meta::{
    Animation, AssetMeta, Layer, LoopMode, Ramp, Slice, Socket, TilesetMeta, TimelineTag,
    normalise_meta,
};
pub use meta_check::{
    TilesetGrid, crop_err, tileset_grid, valid_name, validate_meta, validate_slice,
};
pub use meta_io::{fnv1a, hash_hex, load_sidecar, orphan_sidecars, png_dimensions, render_sidecar};
pub use pak_assets::{PackAssets, export as export_pack};
pub use pak_assets_read::registry_from_pak;
pub use pathfind::{DEFAULT_MAX_NODES, MAX_NODES_LIMIT, NavGrid, NavRequest};
pub use registry::Registry;
pub use tilemap::{
    TILEMAP_SCHEMA, TileMap, bake_tilemap, load_maps_dir, load_tilemap, render_tilemap, tile_count,
    validate_against_tileset, validate_tilemap,
};
