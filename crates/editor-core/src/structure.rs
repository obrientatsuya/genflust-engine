//! Camadas e frames (ENG-07-06/07): operações estruturais reversíveis com
//! identidade estável e metadados sem referências pendentes.
use api::{EngineError, TRANSPARENT};
use assets::Layer;

use crate::frames::move_index;
use crate::session::EditSession;

fn idx_err(msg: String, fix: &str) -> EngineError {
    EngineError::new("E153", msg, fix)
}

impl EditSession {
    pub fn add_layer(&mut self, name: &str) -> Result<usize, EngineError> {
        self.validate_new_layer_name(name)?;
        let layer_name = name.to_string();
        self.edit("adicionar camada", move |s| {
            let len = (s.width() as usize) * (s.height() as usize);
            let at = (s.active_layer + 1).min(s.layers.len());
            s.layers.insert(
                at,
                Layer {
                    name: layer_name,
                    visible: true,
                },
            );
            for frame in &mut s.frames {
                frame.insert(at, vec![TRANSPARENT; len]);
            }
            s.active_layer = at;
            Ok(at)
        })
    }

    pub fn remove_layer(&mut self, index: usize) -> Result<(), EngineError> {
        if index >= self.layers.len() {
            return Err(idx_err(
                format!("camada {index} não existe"),
                "use um índice de 0..layers-1",
            ));
        }
        if self.layers.len() <= 1 {
            return Err(idx_err(
                "não é possível remover a última camada".into(),
                "mantenha ao menos uma camada no documento",
            ));
        }
        self.edit("remover camada", move |s| {
            let old_active = s.active_layer;
            s.layers.remove(index);
            for frame in &mut s.frames {
                frame.remove(index);
            }
            s.active_layer = if old_active == index {
                index.min(s.layers.len() - 1)
            } else if old_active > index {
                old_active - 1
            } else {
                old_active
            };
            Ok(())
        })
    }

    pub fn move_layer(&mut self, from: usize, to: usize) -> Result<(), EngineError> {
        if from >= self.layers.len() || to >= self.layers.len() {
            return Err(idx_err(
                format!(
                    "índice de camada fora de 0..{}",
                    self.layers.len().saturating_sub(1)
                ),
                "use índices válidos de camada",
            ));
        }
        if from == to {
            return Ok(());
        }
        self.edit("reordenar camadas", move |s| {
            let layer = s.layers.remove(from);
            s.layers.insert(to, layer);
            for frame in &mut s.frames {
                let buffers = frame.remove(from);
                frame.insert(to, buffers);
            }
            s.active_layer = move_index(s.active_layer, from, to);
            Ok(())
        })
    }

    pub fn set_layer_visible(&mut self, index: usize, visible: bool) -> Result<(), EngineError> {
        if index >= self.layers.len() {
            return Err(idx_err(
                format!("camada {index} não existe"),
                "use um índice de 0..layers-1",
            ));
        }
        self.edit("visibilidade da camada", move |s| {
            s.layers[index].visible = visible;
            Ok(())
        })
    }
}
