//! Paleta, ramps e remapeamento (ENG-07-08): mudar cor de entrada é distinto
//! de remapear índices de pixels; toda mudança registra escopo e é reversível.
use api::EngineError;
use assets::Ramp;
use gfx::{Palette, Rgba};

use crate::session::EditSession;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeScope {
    pub kind: &'static str,
    pub colors_changed: usize,
    pub pixels_changed: usize,
    pub frames_affected: usize,
    pub layers_affected: usize,
    pub dropped: Vec<(u8, usize)>,
}

fn pal_err(msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    /// Muda a definição de uma entrada de cor; índices de pixels não mudam.
    pub fn edit_color(&mut self, index: usize, color: Rgba) -> Result<ChangeScope, EngineError> {
        if index >= 32 {
            return Err(pal_err(
                format!("índice de paleta inválido: {index}"),
                "use 0..31; crie uma entrada não existe fora da paleta",
            ));
        }
        let changed = self.doc.palette.colors[index] != color;
        self.edit("editar cor da paleta", move |s| {
            s.doc.palette.colors[index] = color;
            Ok(())
        })?;
        self.palette_dirty |= changed;
        let scope = ChangeScope {
            kind: "palette_entry",
            colors_changed: usize::from(changed),
            pixels_changed: 0,
            frames_affected: 0,
            layers_affected: 0,
            dropped: Vec::new(),
        };
        self.last_scope = Some(scope.clone());
        Ok(scope)
    }

    /// Troca a paleta inteira (definições de cor): conserva todos os índices.
    pub fn swap_palette(&mut self, palette: Palette) -> Result<ChangeScope, EngineError> {
        let changed = (0..32)
            .filter(|&i| self.doc.palette.colors[i] != palette.colors[i])
            .count();
        if changed == 0 {
            return Ok(ChangeScope {
                kind: "palette_swap",
                colors_changed: 0,
                pixels_changed: 0,
                frames_affected: 0,
                layers_affected: 0,
                dropped: Vec::new(),
            });
        }
        self.edit("trocar paleta", move |s| {
            s.doc.palette = palette;
            Ok(())
        })?;
        self.palette_dirty = true;
        let scope = ChangeScope {
            kind: "palette_swap",
            colors_changed: changed,
            pixels_changed: 0,
            frames_affected: 0,
            layers_affected: 0,
            dropped: Vec::new(),
        };
        self.last_scope = Some(scope.clone());
        Ok(scope)
    }

    pub fn add_ramp(&mut self, name: &str, colors: Vec<u8>) -> Result<(), EngineError> {
        if !assets::valid_name(name) || name.is_empty() {
            return Err(pal_err(
                format!("nome de ramp inválido: {name:?}"),
                "use lower_snake_case sem espaços",
            ));
        }
        if self.doc.meta.ramps.iter().any(|r| r.name == name) {
            return Err(pal_err(
                format!("ramp duplicada: {name}"),
                "escolha outro nome ou edite a ramp existente",
            ));
        }
        validate_ramp_colors(&colors)?;
        let owned = name.to_string();
        self.edit("adicionar ramp", move |s| {
            s.doc.meta.ramps.push(Ramp {
                name: owned,
                colors,
            });
            Ok(())
        })
    }

    pub fn set_ramp_colors(&mut self, name: &str, colors: Vec<u8>) -> Result<(), EngineError> {
        validate_ramp_colors(&colors)?;
        let index = self
            .doc
            .meta
            .ramps
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| {
                pal_err(
                    format!("ramp não encontrada: {name}"),
                    "use uma ramp existente",
                )
            })?;
        self.edit("editar ramp", move |s| {
            s.doc.meta.ramps[index].colors = colors;
            Ok(())
        })
    }

    pub fn remove_ramp(&mut self, name: &str) -> Result<(), EngineError> {
        let index = self
            .doc
            .meta
            .ramps
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| {
                pal_err(
                    format!("ramp não encontrada: {name}"),
                    "use uma ramp existente",
                )
            })?;
        self.edit("remover ramp", move |s| {
            s.doc.meta.ramps.remove(index);
            Ok(())
        })
    }
}

fn validate_ramp_colors(colors: &[u8]) -> Result<(), EngineError> {
    if colors.is_empty() || colors.iter().any(|&c| c >= 32) {
        return Err(pal_err(
            "ramp precisa de cores 0..31 e não pode ser vazia",
            "use índices de paleta existentes (0..31)",
        ));
    }
    Ok(())
}

/// Serializa a paleta no mesmo formato textual aceito por `Palette::load`.
pub fn render_palette(palette: &Palette) -> String {
    let mut out = String::new();
    for (index, color) in palette.colors.iter().enumerate() {
        out.push_str(&format!(
            "{index} {:02x}{:02x}{:02x}\n",
            color.r, color.g, color.b
        ));
    }
    out
}
