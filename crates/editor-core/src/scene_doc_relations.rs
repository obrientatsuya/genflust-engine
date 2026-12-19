//! Relations and communication editing: spatial parent/socket/policy, logical
//! kit references (never spatial) and message routes validated with the same
//! runtime contract (`core::validate_message`, E019).

use api::EngineError;

use super::scene_doc_types::{LOGICAL_SLOTS, SceneDoc, scene_err};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentPreview {
    pub child: String,
    pub parent: Option<String>,
    pub socket: Option<String>,
    pub align: bool,
    pub policy: String,
    pub summary: String,
}

impl SceneDoc {
    /// Edit a logical kit reference (`owner`, `target`, `equipped`). Logical
    /// references never touch Transform/parent and create no spatial relation.
    pub fn set_reference(
        &mut self,
        key: &str,
        slot: &str,
        target: Option<&str>,
    ) -> Result<String, EngineError> {
        if !LOGICAL_SLOTS.contains(&slot) {
            return Err(EngineError::new(
                "E038",
                format!("logical reference slot not in kit schema: {slot}"),
                format!("use one of: {}", LOGICAL_SLOTS.join(", ")),
            ));
        }
        if let Some(target) = target
            && !self
                .doc
                .get("entities")
                .and_then(|v| v.as_array())
                .is_some_and(|list| {
                    list.iter()
                        .any(|e| e.get("key").and_then(|k| k.as_str()) == Some(target))
                })
        {
            return Err(EngineError::new(
                "E038",
                format!(
                    "entidade {key}: referência lógica '{slot}' aponta para inexistente: {target}"
                ),
                "declare the target entity or clear the reference",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = super::scene_doc_raw::entity_mut(&mut candidate, key)?;
        let table = entity
            .as_table_mut()
            .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
        match target {
            Some(target) => {
                let refs = table
                    .entry("references".to_string())
                    .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
                    .as_table_mut()
                    .ok_or_else(|| scene_err("references is not a table", "fix scene TOML"))?;
                refs.insert(slot.to_string(), toml::Value::String(target.to_string()));
            }
            None => {
                if let Some(refs) = table.get_mut("references").and_then(|v| v.as_table_mut()) {
                    refs.remove(slot);
                    if refs.is_empty() {
                        table.remove("references");
                    }
                }
            }
        }
        self.commit(candidate)?;
        Ok(match target {
            Some(target) => format!("{key}.{slot} = {target}"),
            None => format!("{key}.{slot} cleared"),
        })
    }

    /// Preview a spatial link (parent, socket, alignment, removal policy) and
    /// validate it without changing the document.
    pub fn preview_parent(
        &self,
        key: &str,
        parent: Option<&str>,
        socket: Option<&str>,
        align: bool,
        policy: Option<&str>,
    ) -> Result<ParentPreview, EngineError> {
        let candidate = self.parent_candidate(key, parent, socket, align, policy)?;
        let policy_text = policy.unwrap_or("detach").to_string();
        let summary = match parent {
            Some(parent) => format!(
                "{key} -> parent {parent}{}{} (remove_policy {})",
                socket
                    .map(|s| format!(" via socket {s}"))
                    .unwrap_or_default(),
                if align {
                    " aligned"
                } else {
                    " preserving world"
                },
                policy_text
            ),
            None => format!("{key} becomes root (detach parent; remove_policy cleared)"),
        };
        let _ = candidate;
        Ok(ParentPreview {
            child: key.into(),
            parent: parent.map(str::to_string),
            socket: socket.map(str::to_string),
            align,
            policy: policy_text,
            summary,
        })
    }

    /// Apply a spatial parent/socket/alignment/removal policy. Cycles and
    /// missing sockets are rejected before the document is changed.
    pub fn set_parent(
        &mut self,
        key: &str,
        parent: Option<&str>,
        socket: Option<&str>,
        align: bool,
        policy: Option<&str>,
    ) -> Result<String, EngineError> {
        let preview = self.preview_parent(key, parent, socket, align, policy)?;
        let candidate = self.parent_candidate(key, parent, socket, align, policy)?;
        self.commit(candidate)?;
        Ok(preview.summary)
    }

    pub fn detach(&mut self, key: &str) -> Result<String, EngineError> {
        self.set_parent(key, None, None, false, None)
    }

    fn parent_candidate(
        &self,
        key: &str,
        parent: Option<&str>,
        socket: Option<&str>,
        align: bool,
        policy: Option<&str>,
    ) -> Result<toml::Value, EngineError> {
        if let Some(policy) = policy
            && !matches!(policy, "detach" | "destroy")
        {
            return Err(EngineError::new(
                "E153",
                format!("invalid remove policy: {policy}"),
                "use detach or destroy",
            ));
        }
        if parent.is_none() && (socket.is_some() || align || policy.is_some()) {
            return Err(EngineError::new(
                "E018",
                format!("{key}: socket/align/policy require a parent"),
                "set parent or use detach",
            ));
        }
        let mut candidate = self.doc.clone();
        let entity = super::scene_doc_raw::entity_mut(&mut candidate, key)?;
        let table = entity
            .as_table_mut()
            .ok_or_else(|| scene_err("entity is not a table", "fix scene TOML"))?;
        match parent {
            Some(parent) => {
                table.insert("parent".into(), toml::Value::String(parent.to_string()));
                match socket {
                    Some(socket) => {
                        table.insert("socket".into(), toml::Value::String(socket.to_string()));
                    }
                    None => {
                        table.remove("socket");
                    }
                }
                if align {
                    table.insert("attach_align".into(), toml::Value::Boolean(true));
                } else {
                    table.remove("attach_align");
                }
                match policy {
                    Some(p) => {
                        table.insert("remove_policy".into(), toml::Value::String(p.to_string()));
                    }
                    None => {
                        table.remove("remove_policy");
                    }
                }
            }
            None => {
                table.remove("parent");
                table.remove("socket");
                table.remove("attach_align");
                table.remove("remove_policy");
            }
        }
        // Validate the candidate on a temporary SceneDoc-like pass without
        // mutating self (commit is only called by set_parent after validation).
        let errors = super::scene_doc_validate::diagnostics_for(&self.root, &self.rel, &candidate);
        if let Some(err) = errors.into_iter().next() {
            return Err(err);
        }
        Ok(candidate)
    }

    /// Describe what happens to children when `key` is removed (detach keeps
    /// the last world transform; destroy removes the child on the same barrier).
    pub fn preview_removal(&self, key: &str) -> Vec<String> {
        self.entities()
            .into_iter()
            .filter(|e| e.parent.as_deref() == Some(key))
            .map(|e| {
                let policy = e.remove_policy.as_deref().unwrap_or("detach");
                format!(
                    "{}: {} ({})",
                    e.key,
                    if policy == "destroy" {
                        "removed with parent"
                    } else {
                        "kept at world transform"
                    },
                    policy
                )
            })
            .collect()
    }
}
