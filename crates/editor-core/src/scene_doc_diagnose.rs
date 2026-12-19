//! Causal diagnostics: point a runtime error at the editable entity, field or
//! connection it actually names; never infer links that are not present.
use api::EngineError;

use super::scene_doc_types::SceneDoc;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneDiagnosticPointer {
    pub entity: String,
    pub component: Option<String>,
    pub field: Option<String>,
    pub relation: Option<String>,
    pub evidence: String,
    pub fix: String,
}

impl SceneDoc {
    /// Point a runtime error at the editable entity/field/connection it names.
    /// Never invents a link: without a matching entity key in the error (or an
    /// explicit origin key) it returns an empty list.
    pub fn locate_error(&self, error: &EngineError) -> Vec<SceneDiagnosticPointer> {
        self.locate_error_for(error, None)
    }

    pub fn locate_error_for(
        &self,
        error: &EngineError,
        origin_key: Option<&str>,
    ) -> Vec<SceneDiagnosticPointer> {
        let views = self.entities();
        let msg_lower = error.msg.to_lowercase();
        let mut matched: Vec<String> = Vec::new();
        for view in &views {
            if contains_token(&error.msg, &view.key) {
                matched.push(view.key.clone());
            }
        }
        if matched.is_empty()
            && let Some(origin) = origin_key
            && views.iter().any(|v| v.key == origin)
        {
            matched.push(origin.to_string());
        }
        let matching: Vec<_> = matched
            .into_iter()
            .filter_map(|key| views.iter().find(|v| v.key == key).cloned())
            .collect();
        let mut pointers = Vec::new();
        for view in matching {
            let mut component = None;
            let mut field = None;
            let mut relation = None;
            let tokens = [
                ("transform", "transform"),
                ("sprite", "sprite"),
                ("velocity", "velocity"),
                ("collider", "collider"),
                ("controller", "controller"),
                ("props", "props"),
                ("message", "messages"),
                ("mensagem", "messages"),
                ("reference", "references"),
                ("referência", "references"),
                ("parent", "parent"),
                ("socket", "socket"),
                ("preset", "preset"),
            ];
            for (needle, name) in tokens {
                if msg_lower.contains(needle) {
                    match name {
                        "messages" | "references" | "parent" | "socket" | "preset" => {
                            if relation.is_none() {
                                relation = Some(name.to_string());
                            }
                        }
                        _ => {
                            if component.is_none() && view.components.iter().any(|c| c.name == name)
                            {
                                component = Some(name.to_string());
                            }
                        }
                    }
                }
            }
            if let Some(_comp) = &component {
                // Exact `comp.field` token wins; otherwise only unique field
                // names actually present on that component are considered.
                for c in &view.components {
                    for f in &c.fields {
                        let compound = format!("{}.{}", c.name, f.name);
                        if error.msg.contains(&compound) {
                            component = Some(c.name.clone());
                            field = Some(f.name.clone());
                            break;
                        }
                    }
                    if field.is_some() {
                        break;
                    }
                }
                if field.is_none() {
                    let hits: Vec<(String, String)> = view
                        .components
                        .iter()
                        .filter(|c| Some(&c.name) == component.as_ref())
                        .flat_map(|c| {
                            c.fields.iter().filter_map(|f| {
                                if contains_token(&error.msg, &f.name) {
                                    Some((c.name.clone(), f.name.clone()))
                                } else {
                                    None
                                }
                            })
                        })
                        .collect();
                    if hits.len() == 1 {
                        component = Some(hits[0].0.clone());
                        field = Some(hits[0].1.clone());
                    }
                }
            }
            if error.code == "E035" {
                component = Some("controller".into());
                field = Some("module".into());
            }
            pointers.push(SceneDiagnosticPointer {
                entity: view.key.clone(),
                component,
                field,
                relation,
                evidence: format!("{}: {}", error.code, error.msg),
                fix: error.fix.clone(),
            });
        }
        pointers
    }
}

fn contains_token(haystack: &str, token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let tbytes = token.as_bytes();
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(token) {
        let idx = start + pos;
        let before_ok =
            idx == 0 || !(bytes[idx - 1].is_ascii_alphanumeric() || bytes[idx - 1] == b'_');
        let end = idx + tbytes.len();
        let after_ok =
            end >= bytes.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}
