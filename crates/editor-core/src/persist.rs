//! Persistência do editor (ENG-07-06/11): exporta PNG derivado (frames em
//! tira horizontal) + sidecar TOML + camadas PNG públicas, atomicamente e com
//! detecção de edição externa concorrente (E154/E155).
use std::path::{Path, PathBuf};

use api::EngineError;
use assets::{AssetMeta, hash_hex, load_sidecar, render_sidecar};
use cli::EngineConfig;
use gfx::encode_indexed_rgba_png;

use crate::document::revision_of;
use crate::palette_ops::render_palette;
use crate::save::{publish_pair, write_atomic};
use crate::session::EditSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    /// Recusa salvar se o disco mudou desde a abertura/último save (padrão).
    Fail,
    /// Sobrescreve explicitamente uma alteração externa.
    Overwrite,
}

impl EditSession {
    /// Salva com política segura (recusa sob conflito externo).
    pub fn save(&mut self) -> Result<(), EngineError> {
        self.save_with(ConflictPolicy::Fail)
    }

    pub fn save_with(&mut self, policy: ConflictPolicy) -> Result<(), EngineError> {
        self.cancel_gesture();
        self.sync_document();
        self.validate_metadata()?;
        validate_frames(self)?;
        let palette_path = self.palette_destination()?;
        let auto_palette = self.palette_dirty;
        check_conflict(self, policy)?;

        let frames = self.frames.len();
        let (width, height) = (self.width() as usize, self.height() as usize);
        let layer_meta = self.layers.clone();
        let mut meta = self.doc.meta.clone();
        meta.frames = frames as u32;
        meta.layers = layer_meta.clone();
        if frames > 1 {
            meta.frame_width = Some(width as u32);
            meta.frame_height = Some(height as u32);
        } else {
            meta.frame_width = None;
            meta.frame_height = None;
        }
        meta.image_hash = None;

        // Export de runtime: composição visível de cada frame (sem grid/onion).
        let strip_w = width * frames;
        let mut strip = vec![api::TRANSPARENT; strip_w * height];
        for f in 0..frames {
            let comp = self.composite(f);
            for y in 0..height {
                let src = &comp[y * width..(y + 1) * width];
                let dst_start = y * strip_w + f * width;
                strip[dst_start..dst_start + width].copy_from_slice(src);
            }
        }
        let png_bytes = encode_indexed_rgba_png(strip_w, height, &strip, &self.doc.palette)?;
        meta.image_hash = Some(hash_hex(&png_bytes));
        let sidecar = render_sidecar(&meta)?;

        // Camadas editáveis em PNG público: assets/layers/<sprite>/f<frame>_<layer>.png
        let layers_dir = self.root.join("assets").join("layers").join(&self.doc.name);
        for f in 0..frames {
            for (li, layer) in layer_meta.iter().enumerate() {
                let pixels = &self.frames[f][li];
                let bytes = encode_indexed_rgba_png(width, height, pixels, &self.doc.palette)?;
                let path = layers_dir.join(format!("f{f}_{}.png", layer.name));
                write_atomic(&path, &bytes)?;
            }
        }
        publish_pair(
            &self.doc.png_path,
            &png_bytes,
            &self.doc.sidecar_path,
            sidecar.as_bytes(),
            false,
        )?;
        if auto_palette {
            write_atomic(&palette_path, render_palette(&self.doc.palette).as_bytes())?;
        }
        self.doc.meta = meta;
        self.doc.revision = revision_of(&self.doc.png_path, &self.doc.sidecar_path)?;
        self.palette_dirty = false;
        Ok(())
    }

    /// Recarrega do disco, preservando uma edição textual externa do agente
    /// e descartando o histórico em memória (conciliação explícita).
    pub fn reload_external(&mut self) -> Result<(), EngineError> {
        let name = self.doc.name.clone();
        let fresh = EditSession::open(&self.root, &name)?;
        *self = fresh;
        Ok(())
    }

    fn palette_destination(&self) -> Result<PathBuf, EngineError> {
        if !self.palette_dirty {
            return Ok(PathBuf::new());
        }
        let config = EngineConfig::load(&self.root)?;
        if let Some(rel) = config.palette {
            let path = Path::new(&rel);
            if path.is_absolute()
                || path
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return Err(EngineError::new(
                    "E023",
                    format!("palette outside project: {rel}"),
                    "use a relative path inside project in engine.toml palette",
                ));
            }
            return Ok(self.root.join(path));
        }
        // No palette file configured yet: enable palette.txt automatically so
        // the editor remains usable without hand-editing engine.toml.
        let engine_path = self.root.join("engine.toml");
        let text = std::fs::read_to_string(&engine_path).map_err(|e| {
            EngineError::new(
                "E101",
                format!("could not read engine.toml: {e}"),
                "run from a project root with engine.toml",
            )
        })?;
        if !text
            .lines()
            .any(|line| line.trim_start().starts_with("palette"))
        {
            let mut lines: Vec<&str> = text.lines().collect();
            let insert_at = lines
                .iter()
                .position(|line| line.trim_start().starts_with('['))
                .unwrap_or(lines.len());
            lines.insert(insert_at, "palette = \"palette.txt\"");
            let mut next = lines.join("\n");
            next.push('\n');
            write_atomic(&engine_path, next.as_bytes())?;
        }
        Ok(self.root.join("palette.txt"))
    }
}

fn check_conflict(session: &EditSession, policy: ConflictPolicy) -> Result<(), EngineError> {
    if policy == ConflictPolicy::Overwrite {
        return Ok(());
    }
    if !session.doc.png_path.is_file() && !session.doc.sidecar_path.is_file() {
        return Ok(());
    }
    let current = revision_of(&session.doc.png_path, &session.doc.sidecar_path)?;
    if current == session.doc.revision {
        return Ok(());
    }
    // Diagnóstico concreto: quais arquivos existem e a revisão divergente.
    let sidecar_changed = load_sidecar(&session.doc.png_path)
        .ok()
        .flatten()
        .filter(|m| m != &session.doc.meta)
        .is_some();
    let detail = if sidecar_changed {
        "sidecar/metadata"
    } else {
        "PNG and/or sidecar"
    };
    Err(EngineError::new(
        "E154",
        format!(
            "concurrent external edit in {}: {detail} changed since open (revision {} != {current})",
            session.doc.name, session.doc.revision
        ),
        "reload the asset to reconcile an external change or save explicitly with ConflictPolicy::Overwrite",
    )
    .at(session.doc.sidecar_path.display().to_string(), 0))
}

fn validate_frames(session: &EditSession) -> Result<(), EngineError> {
    let len = session.width() as usize * session.height() as usize;
    if session.frames.is_empty() || session.layers.is_empty() {
        return Err(EngineError::new(
            "E153",
            "document has no frames or layers",
            "keep at least one frame and one layer",
        ));
    }
    for (fi, frame) in session.frames.iter().enumerate() {
        if frame.len() != session.layers.len() {
            return Err(EngineError::new(
                "E153",
                format!(
                    "frame {fi} has {} layers; expected {}",
                    frame.len(),
                    session.layers.len()
                ),
                "reopen the document or remove the inconsistent layer",
            ));
        }
        for (li, layer) in frame.iter().enumerate() {
            if layer.len() != len {
                return Err(EngineError::new(
                    "E153",
                    format!("layer {li} of frame {fi} has inconsistent size"),
                    "reopen the document before saving",
                ));
            }
            let palette_len = session.doc.palette.len();
            if layer
                .iter()
                .any(|&p| p != api::TRANSPARENT && p as usize >= palette_len)
            {
                return Err(EngineError::new(
                    "E153",
                    format!("invalid pixel index in frame {fi}, layer {li}"),
                    "pixels must be valid palette indices or transparent",
                ));
            }
        }
    }
    // `validate_meta` valida frame_durations/timeline/animações contra frames.
    assets::validate_meta(&session.doc.meta, session.width(), session.height()).map_err(|e| {
        EngineError::new(
            "E153",
            e.msg,
            "fix the metadata in the editor before saving",
        )
    })?;
    Ok(())
}

/// Ajuda de teste: lê os metadados do sidecar ao lado do PNG.
pub fn sidecar_snapshot(png: &Path) -> Result<Option<AssetMeta>, EngineError> {
    load_sidecar(png)
}
