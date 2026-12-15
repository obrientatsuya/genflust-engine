//! Sprite creation and import: blank sprites with custom size/frame count,
//! PNG images and PSD merged composites. Imported colors extend the project
//! palette up to 255 entries, then map the rest to nearest palette colors.
use std::collections::HashMap;
use std::path::Path;

use api::{EngineError, TRANSPARENT};
use assets::{AssetMeta, Layer};
use gfx::{MAX_PALETTE_COLORS, Palette, Rgba};

use crate::document::{project_palette, validate_project, validate_sprite_name};
use crate::history::History;
use crate::pixels::Symmetry;
use crate::session::{EditSession, OnionSkin, Tool};

use super::import_psd::parse_psd;

#[derive(Debug, Clone)]
pub struct RawImage {
    pub width: u32,
    pub height: u32,
    /// RGBA8 pixels, row-major.
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSummary {
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub added_colors: usize,
}

struct Imported {
    summary: ImportSummary,
    frames: Vec<Vec<u8>>,
}

pub(super) fn import_err(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E170",
        msg,
        "use a .psd (8-bit RGB/RGBA/Grayscale) or .png file inside the editor limits",
    )
}

/// Load an image path as RGBA8 (PSD merged composite or PNG).
pub fn load_import_image(path: &Path) -> Result<RawImage, EngineError> {
    let bytes = std::fs::read(path).map_err(|e| {
        EngineError::new(
            "E170",
            format!("could not read {}: {e}", path.display()),
            "check the file path and permissions",
        )
    })?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "psd" => parse_psd(&bytes),
        "png" => super::import_png::decode_png(&bytes),
        other => Err(import_err(format!(
            "unsupported import format '.{other}' (use .psd or .png)"
        ))),
    }
}

fn map_image_to_palette(
    image: &RawImage,
    frames: u32,
    palette: &mut Palette,
) -> Result<Imported, EngineError> {
    if frames == 0 || frames > 256 {
        return Err(import_err("frames must be 1..256"));
    }
    if image.rgba.len() != (image.width as usize * image.height as usize * 4)
        || image.width == 0
        || image.height == 0
    {
        return Err(import_err("invalid image buffer dimensions"));
    }
    if !image.width.is_multiple_of(frames) {
        return Err(import_err(format!(
            "image width {} is not divisible into {frames} frames",
            image.width
        )));
    }
    let fw = image.width / frames;
    let h = image.height as usize;
    let fw_usize = fw as usize;
    let mut out = vec![vec![TRANSPARENT; fw_usize * h]; frames as usize];
    let mut cache: HashMap<(u8, u8, u8), u8> = HashMap::new();
    let mut added = 0usize;
    for (frame, out_frame) in out.iter_mut().enumerate() {
        for y in 0..h {
            for fx in 0..fw_usize {
                let sx = frame * fw_usize + fx;
                let o = (y * image.width as usize + sx) * 4;
                let a = image.rgba[o + 3];
                if a < 128 {
                    continue;
                }
                let rgb = (image.rgba[o], image.rgba[o + 1], image.rgba[o + 2]);
                let index = if let Some(&idx) = cache.get(&rgb) {
                    idx
                } else {
                    let color = Rgba::rgb(rgb.0, rgb.1, rgb.2);
                    let idx = match palette.exact_index(color) {
                        Some(idx) => idx,
                        None if palette.len() < MAX_PALETTE_COLORS => {
                            let idx = palette.add_color(color).map_err(|e| import_err(e.msg))?;
                            added += 1;
                            idx
                        }
                        None => palette.nearest(color),
                    };
                    cache.insert(rgb, idx);
                    idx
                };
                out_frame[y * fw_usize + fx] = index;
            }
        }
    }
    Ok(Imported {
        summary: ImportSummary {
            width: fw,
            height: image.height,
            frames,
            added_colors: added,
        },
        frames: out,
    })
}

impl EditSession {
    /// Create a blank sprite with a custom width/height and frame count.
    pub fn create_blank_frames(
        root: &Path,
        name: &str,
        width: u32,
        height: u32,
        frames: u32,
    ) -> Result<Self, EngineError> {
        validate_project(root)?;
        validate_sprite_name(name)?;
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return Err(EngineError::new(
                "E153",
                format!("invalid sprite size: {width}x{height}"),
                "use dimensions between 1 and 4096",
            ));
        }
        if frames == 0 || frames > 256 {
            return Err(EngineError::new(
                "E153",
                format!("invalid frame count: {frames}"),
                "use 1..256 frames",
            ));
        }
        let png_path = root.join("assets").join(format!("{name}.png"));
        if png_path.exists() {
            return Err(EngineError::new(
                "E151",
                format!("sprite already exists: {name}"),
                "choose another name or open the existing sprite",
            )
            .at(format!("assets/{name}.png"), 0));
        }
        let palette = project_palette(root)?;
        let meta = AssetMeta {
            frames,
            fps: 8,
            frame_width: (frames > 1).then_some(width),
            frame_height: (frames > 1).then_some(height),
            ..AssetMeta::default()
        };
        let len = (width as usize) * (height as usize);
        let frames_vec = vec![vec![vec![TRANSPARENT; len]]; frames as usize];
        Ok(Self::from_import_parts(
            root, name, width, height, frames_vec, meta, palette, false,
        ))
    }

    /// Create a sprite by importing PSD/PNG pixels (split horizontally into
    /// `frames` frames when `frames > 1`).
    pub fn create_imported_frames(
        root: &Path,
        name: &str,
        source: &Path,
        frames: u32,
    ) -> Result<(Self, ImportSummary), EngineError> {
        validate_project(root)?;
        validate_sprite_name(name)?;
        let png_path = root.join("assets").join(format!("{name}.png"));
        if png_path.exists() {
            return Err(EngineError::new(
                "E151",
                format!("sprite already exists: {name}"),
                "choose another name or open the existing sprite",
            )
            .at(format!("assets/{name}.png"), 0));
        }
        let image = load_import_image(source)?;
        let mut palette = project_palette(root)?;
        let imported = map_image_to_palette(&image, frames, &mut palette)?;
        let summary = imported.summary.clone();
        let palette_dirty = summary.added_colors > 0;
        let meta = AssetMeta {
            frames,
            fps: 8,
            frame_width: (frames > 1).then_some(summary.width),
            frame_height: (frames > 1).then_some(summary.height),
            ..AssetMeta::default()
        };
        let layered = imported
            .frames
            .into_iter()
            .map(|frame| vec![frame])
            .collect();
        let session = Self::from_import_parts(
            root,
            name,
            summary.width,
            summary.height,
            layered,
            meta,
            palette,
            palette_dirty,
        );
        Ok((session, summary))
    }

    #[allow(clippy::too_many_arguments)]
    fn from_import_parts(
        root: &Path,
        name: &str,
        width: u32,
        height: u32,
        frames: Vec<Vec<Vec<u8>>>,
        meta: AssetMeta,
        palette: Palette,
        palette_dirty: bool,
    ) -> Self {
        let png_path = root.join("assets").join(format!("{name}.png"));
        let sidecar_path = png_path.with_extension("toml");
        let pixels = frames
            .first()
            .and_then(|f| f.first())
            .cloned()
            .unwrap_or_else(|| vec![TRANSPARENT; (width * height) as usize]);
        let doc = crate::SpriteDocument {
            name: name.to_string(),
            png_path,
            sidecar_path,
            width,
            height,
            pixels,
            meta,
            palette,
            revision: String::new(),
        };
        Self {
            root: root.to_path_buf(),
            doc,
            layers: vec![Layer {
                name: "base".into(),
                visible: true,
            }],
            frames,
            active_frame: 0,
            active_layer: 0,
            selection: None,
            tool: Tool::Pencil,
            color: 1,
            symmetry: Symmetry::default(),
            history: History::new(),
            clipboard: None,
            onion: OnionSkin::default(),
            move_fill: TRANSPARENT,
            warnings: Vec::new(),
            palette_dirty,
            last_scope: None,
            pending: None,
        }
    }
}
