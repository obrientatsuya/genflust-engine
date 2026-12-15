//! Metadados espaciais (ENG-07-09): pivô, hitbox, sockets, slices e recorte
//! de tileset no sidecar compartilhado; nunca alteram pixels.
use std::path::PathBuf;

use api::EngineError;
use assets::{
    Slice, Socket, TilesetGrid, TilesetMeta, tileset_grid, validate_meta, validate_slice,
};

use crate::session::EditSession;

fn meta_edit_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    pub fn set_pivot(&mut self, pivot: Option<[f32; 2]>) -> Result<(), EngineError> {
        if let Some([x, y]) = pivot {
            let (w, h) = (self.width() as f32, self.height() as f32);
            if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 || x > w || y > h {
                return Err(meta_edit_err(
                    format!("pivot outside sprite: ({x},{y}) in {w}x{h}"),
                    "use finite coordinates inside the sprite size",
                ));
            }
        }
        self.edit("edit pivot", move |s| {
            s.doc.meta.pivot = pivot;
            Ok(())
        })
    }

    pub fn set_hitbox(&mut self, hitbox: Option<[f32; 4]>) -> Result<(), EngineError> {
        if let Some([x, y, w, h]) = hitbox {
            let (sw, sh) = (self.width() as f32, self.height() as f32);
            let valid = [x, y, w, h].iter().all(|v| v.is_finite())
                && w > 0.0
                && h > 0.0
                && x >= 0.0
                && y >= 0.0
                && x + w <= sw
                && y + h <= sh;
            if !valid {
                return Err(meta_edit_err(
                    format!("invalid hitbox: [{x},{y},{w},{h}] in {sw}x{sh}"),
                    "use x,y >= 0, w,h > 0 and x+w <= width, y+h <= height",
                ));
            }
        }
        self.edit("edit hitbox", move |s| {
            s.doc.meta.hitbox = hitbox;
            Ok(())
        })
    }

    pub fn add_socket(&mut self, name: &str, x: f32, y: f32) -> Result<(), EngineError> {
        self.validate_socket(name, x, y)?;
        if self.doc.meta.sockets.iter().any(|s| s.name == name) {
            return Err(meta_edit_err(
                format!("duplicate socket: {name}"),
                "choose another name or edit the existing socket",
            ));
        }
        let owned = name.to_string();
        self.edit("add socket", move |s| {
            s.doc.meta.sockets.push(Socket { name: owned, x, y });
            Ok(())
        })
    }

    pub fn set_socket(&mut self, name: &str, x: f32, y: f32) -> Result<(), EngineError> {
        self.validate_socket(name, x, y)?;
        let index = self
            .doc
            .meta
            .sockets
            .iter()
            .position(|s| s.name == name)
            .ok_or_else(|| {
                meta_edit_err(
                    format!("socket not found: {name}"),
                    "add the socket before editing",
                )
            })?;
        self.edit("edit socket", move |s| {
            s.doc.meta.sockets[index].x = x;
            s.doc.meta.sockets[index].y = y;
            Ok(())
        })
    }

    /// Remover socket usado por `ent.attach`/cena gera diagnóstico concreto.
    pub fn remove_socket(&mut self, name: &str) -> Result<(), EngineError> {
        let Some(index) = self.doc.meta.sockets.iter().position(|s| s.name == name) else {
            return Err(meta_edit_err(
                format!("socket not found: {name}"),
                "use an existing socket",
            ));
        };
        if let Some((file, line)) = self.socket_usage(name) {
            return Err(meta_edit_err(
                format!("socket '{name}' in use at {file}:{line}; remove the reference first"),
                "change the socket in attach/scene or keep it in the asset",
            ));
        }
        self.edit("remove socket", move |s| {
            s.doc.meta.sockets.remove(index);
            Ok(())
        })
    }

    /// Procura uso conhecido do socket em cenas e scripts do projeto.
    pub fn socket_usage(&self, name: &str) -> Option<(String, usize)> {
        let mut files = Vec::new();
        let main = self.root.join("main.luau");
        if main.is_file() {
            files.push(main);
        }
        let mut controllers = Vec::new();
        crate::document::collect_luau(&self.root.join("controllers"), &mut controllers);
        files.extend(controllers);
        if let Ok(entries) = std::fs::read_dir(self.root.join("scenes")) {
            let mut scenes: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
                .collect();
            scenes.sort();
            files.extend(scenes);
        }
        files.sort();
        for file in files {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let needle = format!("\"{name}\"");
            for (i, line) in text.lines().enumerate() {
                let trimmed = line.trim();
                let relevant = trimmed.contains("attach")
                    || trimmed.starts_with("socket")
                    || trimmed.contains("socket =");
                if relevant && line.contains(&needle) {
                    let rel = file
                        .strip_prefix(&self.root)
                        .unwrap_or(&file)
                        .to_string_lossy()
                        .replace('\\', "/");
                    return Some((rel, i + 1));
                }
            }
        }
        None
    }

    pub fn add_slice(
        &mut self,
        name: &str,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        margin: [u32; 4],
    ) -> Result<(), EngineError> {
        if !assets::valid_name(name) || name.is_empty() {
            return Err(meta_edit_err(
                format!("invalid slice name: {name:?}"),
                "use lower_snake_case without spaces",
            ));
        }
        if self.doc.meta.slices.iter().any(|s| s.name == name) {
            return Err(meta_edit_err(
                format!("duplicate slice: {name}"),
                "choose another name or edit the existing slice",
            ));
        }
        let slice = Slice {
            name: name.to_string(),
            x,
            y,
            w,
            h,
            margin,
        };
        validate_slice(&slice, self.width(), self.height())
            .map_err(|e| meta_edit_err(e.msg, "fit x/y/w/h/margins to the sprite"))?;
        self.edit("add slice", move |s| {
            s.doc.meta.slices.push(slice);
            Ok(())
        })
    }

    pub fn set_slice_margin(&mut self, name: &str, margin: [u32; 4]) -> Result<(), EngineError> {
        let index = self
            .doc
            .meta
            .slices
            .iter()
            .position(|s| s.name == name)
            .ok_or_else(|| {
                meta_edit_err(format!("slice not found: {name}"), "use an existing slice")
            })?;
        let mut candidate = self.doc.meta.slices[index].clone();
        candidate.margin = margin;
        validate_slice(&candidate, self.width(), self.height())
            .map_err(|e| meta_edit_err(e.msg, "margens left+right <= w e top+bottom <= h"))?;
        self.edit("edit slice margins", move |s| {
            s.doc.meta.slices[index].margin = margin;
            Ok(())
        })
    }

    pub fn remove_slice(&mut self, name: &str) -> Result<(), EngineError> {
        let index = self
            .doc
            .meta
            .slices
            .iter()
            .position(|s| s.name == name)
            .ok_or_else(|| {
                meta_edit_err(format!("slice not found: {name}"), "use an existing slice")
            })?;
        self.edit("remove slice", move |s| {
            s.doc.meta.slices.remove(index);
            Ok(())
        })
    }

    /// Configura o recorte do tileset no sidecar e valida contra o PNG.
    pub fn set_tileset(
        &mut self,
        tile_width: u32,
        tile_height: u32,
        margin_x: u32,
        margin_y: u32,
        spacing: u32,
        first_index: u32,
    ) -> Result<TilesetGrid, EngineError> {
        let meta = TilesetMeta {
            tile_width,
            tile_height,
            margin_x,
            margin_y,
            spacing,
            first_index,
        };
        let grid = tileset_grid(&meta, self.width(), self.height())?;
        self.edit("edit tileset", move |s| {
            s.doc.meta.tileset = Some(meta);
            Ok(())
        })?;
        Ok(grid)
    }

    pub fn validate_metadata(&self) -> Result<(), EngineError> {
        validate_meta(&self.doc.meta, self.width(), self.height()).map_err(|e| {
            EngineError::new(
                "E153",
                e.msg,
                "fix the metadata in the editor before saving",
            )
        })?;
        if let Some([x, y, w, h]) = self.doc.meta.hitbox {
            let (sw, sh) = (self.width() as f32, self.height() as f32);
            if x < 0.0 || y < 0.0 || w <= 0.0 || h <= 0.0 || x + w > sw || y + h > sh {
                return Err(meta_edit_err(
                    format!("hitbox fora do sprite: [{x},{y},{w},{h}]"),
                    "fit hitbox within sprite bounds",
                ));
            }
        }
        Ok(())
    }

    fn validate_socket(&self, name: &str, x: f32, y: f32) -> Result<(), EngineError> {
        if !assets::valid_name(name) || name.is_empty() {
            return Err(meta_edit_err(
                format!("invalid socket name: {name:?}"),
                "use lower_snake_case without spaces",
            ));
        }
        let (w, h) = (self.width() as f32, self.height() as f32);
        if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 || x > w || y > h {
            return Err(meta_edit_err(
                format!("socket outside sprite: ({x},{y}) in {w}x{h}"),
                "use coordinates inside the sprite",
            ));
        }
        Ok(())
    }
}
