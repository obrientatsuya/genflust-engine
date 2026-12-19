//! Atomic batch staging at the structural boundary: validate on a clone,
//! preview the concrete TOML diff and commit once (single undo entry).
use std::collections::BTreeMap;

use api::EngineError;

use super::scene_doc_diff::doc_diff;
use super::scene_doc_types::{SceneDiffEntry, SceneDoc, SceneOp, scene_err};

#[derive(Debug, Clone)]
pub struct SceneBatchPreview {
    pub diff: Vec<SceneDiffEntry>,
    pub candidate: SceneDoc,
}

impl SceneDoc {
    /// Validate a batch on a clone and return the concrete TOML diff. The
    /// document is never mutated while the batch is only being previewed.
    pub fn preview_batch(&self, ops: &[SceneOp]) -> Result<SceneBatchPreview, EngineError> {
        let mut candidate = self.clone();
        let before = self.doc.clone();
        apply_ops(&mut candidate, ops)?;
        let diff = doc_diff(&before, &candidate.doc);
        Ok(SceneBatchPreview { diff, candidate })
    }

    /// Concrete pending document diff (original disk baseline -> current doc).
    pub fn pending_diff(&self) -> Vec<SceneDiffEntry> {
        doc_diff(&self.original_doc, &self.doc)
    }

    /// Discard unsaved edits, returning the document to the disk baseline
    /// (kept in undo history so the action itself is reversible).
    pub fn discard_changes(&mut self) {
        if self.doc != self.original_doc {
            self.undo.push(self.doc.clone());
            self.redo.clear();
            self.doc = self.original_doc.clone();
        }
    }

    /// Apply a validated batch once at the structural boundary (push one undo
    /// entry). Any failure leaves the document completely untouched.
    pub fn apply_batch(&mut self, ops: &[SceneOp]) -> Result<Vec<SceneDiffEntry>, EngineError> {
        let mut candidate = self.clone();
        apply_ops(&mut candidate, ops)?;
        let diff = doc_diff(&self.doc, &candidate.doc);
        self.commit(candidate.doc)?;
        Ok(diff)
    }
}

fn apply_ops(doc: &mut SceneDoc, ops: &[SceneOp]) -> Result<(), EngineError> {
    for op in ops {
        match op {
            SceneOp::SetField {
                key,
                comp,
                field,
                value,
            } => {
                doc.set_field(key, comp, field, value)?;
            }
            SceneOp::AddComponent { key, comp } => {
                doc.add_component(key, comp)?;
            }
            SceneOp::RemoveComponent { key, comp } => {
                doc.remove_component(key, comp)?;
            }
            SceneOp::InsertEntity { key, preset, x, y } => {
                let pos = match (x, y) {
                    (Some(x), Some(y)) => Some((*x, *y)),
                    _ => None,
                };
                doc.insert_entity(key, preset, pos)?;
            }
            SceneOp::RemoveEntity { key } => {
                doc.remove_entity(key)?;
            }
            SceneOp::SetTransform { key, x, y } => {
                doc.set_transform(key, *x, *y)?;
            }
            SceneOp::SetReference { key, slot, target } => {
                doc.set_reference(key, slot, target.as_deref())?;
            }
            SceneOp::SetParent {
                key,
                parent,
                socket,
                align,
                policy,
            } => {
                doc.set_parent(
                    key,
                    parent.as_deref(),
                    socket.as_deref(),
                    *align,
                    policy.as_deref(),
                )?;
            }
            SceneOp::AddMessage {
                key,
                name,
                target,
                payload,
            } => {
                doc.add_message(key, name, target, payload.clone())?;
            }
            SceneOp::RemoveMessage { key, index } => {
                doc.remove_message(key, *index)?;
            }
            SceneOp::SetController {
                key,
                module,
                events,
                state,
            } => {
                if let Some(module) = module {
                    let events = events.clone().unwrap_or_default();
                    let state = convert_state(state)?;
                    doc.set_controller(key, module, events, state)?;
                } else if let Some(events) = events {
                    doc.set_controller_events(key, events.clone())?;
                } else if let Some(state) = state {
                    let state = convert_state(&Some(state.clone()))?;
                    doc.set_controller_state(key, state)?;
                }
            }
        }
    }
    Ok(())
}

fn convert_state(
    state: &Option<BTreeMap<String, toml::Value>>,
) -> Result<BTreeMap<String, core::PropValue>, EngineError> {
    let mut out = BTreeMap::new();
    let Some(state) = state else {
        return Ok(out);
    };
    for (key, value) in state {
        let prop = match value {
            toml::Value::Boolean(b) => core::PropValue::Bool(*b),
            toml::Value::Integer(i) => core::PropValue::Int(*i),
            toml::Value::Float(f) if f.is_finite() => core::PropValue::Float(*f),
            toml::Value::String(s) => core::PropValue::Str(s.clone()),
            _ => {
                return Err(scene_err(
                    format!("controller state value must be serializable scalar: {key}"),
                    "use bool, number or text",
                ));
            }
        };
        out.insert(key.clone(), prop);
    }
    Ok(out)
}
