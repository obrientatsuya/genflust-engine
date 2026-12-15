//! Renderer de referência (software) atrás do contrato `api::Renderer`.
//!
//! O núcleo só conhece o command buffer; trocar por GPU ou por um fake não
//! muda a simulação (R9).

use std::path::Path;

use api::{Command, EngineError, Renderer, Sprite};

use crate::{Framebuffer, Palette, Raster, frame_hash, write_png};

pub struct SoftwareRenderer {
    framebuffer: Framebuffer,
    raster: Raster,
    palette: Palette,
}

impl SoftwareRenderer {
    pub fn new(palette: Palette) -> Self {
        Self::with_size(palette, api::WIDTH, api::HEIGHT)
    }

    pub fn with_size(palette: Palette, width: usize, height: usize) -> Self {
        Self {
            framebuffer: Framebuffer::with_size(width, height),
            raster: Raster::new(),
            palette,
        }
    }

    pub fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }
}

impl Renderer for SoftwareRenderer {
    fn draw(&mut self, commands: &[Command], sprites: &[Sprite]) -> Result<(), EngineError> {
        self.raster.exec(commands, sprites, &mut self.framebuffer);
        Ok(())
    }

    fn frame_hash(&self) -> u64 {
        frame_hash(&self.framebuffer)
    }

    fn save_png(&self, out: &Path) -> Result<(), EngineError> {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    "E103",
                    format!("não consegui criar {}: {e}", parent.display()),
                    "verifique permissões de escrita",
                )
            })?;
        }
        write_png(&self.framebuffer, &self.palette, out)
    }
}
