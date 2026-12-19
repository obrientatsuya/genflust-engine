//! Flatten scene TOML into (entity, component, field) -> value maps and produce
//! sorted, concrete old/new diff entries for batches and persistence plans.
use std::collections::BTreeMap;

use super::scene_doc_types::SceneDiffEntry;
use super::scene_doc_values::render;
pub(crate) fn flatten_doc(doc: &toml::Value) -> BTreeMap<(String, String, String), String> {
    let mut out = BTreeMap::new();
    let Some(list) = doc.get("entities").and_then(|v| v.as_array()) else {
        return out;
    };
    for entity in list {
        let key = entity
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        if let Some(table) = entity.as_table() {
            for (name, value) in table {
                match name.as_str() {
                    "components" => {
                        if let Some(comps) = value.as_table() {
                            for (comp, cv) in comps {
                                if let Some(ct) = cv.as_table() {
                                    for (field, fv) in ct {
                                        if !fv.is_table() && !fv.is_array() {
                                            out.insert(
                                                (key.clone(), comp.clone(), field.clone()),
                                                render(fv),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    "controller" => {
                        if let Some(ctrl) = value.as_table() {
                            for (field, fv) in ctrl {
                                if field == "state" {
                                    if let Some(st) = fv.as_table() {
                                        for (sk, sv) in st {
                                            out.insert(
                                                (key.clone(), "controller".into(), sk.clone()),
                                                render(sv),
                                            );
                                        }
                                    }
                                } else if !fv.is_table() {
                                    out.insert(
                                        (key.clone(), "controller".into(), field.clone()),
                                        render(fv),
                                    );
                                }
                            }
                        }
                    }
                    "references" => {
                        if let Some(refs) = value.as_table() {
                            for (slot, target) in refs {
                                if let Some(t) = target.as_str() {
                                    out.insert(
                                        (key.clone(), "reference".into(), slot.clone()),
                                        t.to_string(),
                                    );
                                }
                            }
                        }
                    }
                    "parent" | "socket" | "attach_align" | "remove_policy" => {
                        out.insert(
                            (key.clone(), "relation".into(), name.clone()),
                            render(value),
                        );
                    }
                    _ => {}
                }
            }
        }
    }
    out
}

pub(crate) fn doc_diff(before: &toml::Value, after: &toml::Value) -> Vec<SceneDiffEntry> {
    let a = flatten_doc(before);
    let b = flatten_doc(after);
    let mut keys: Vec<&(String, String, String)> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut diff = Vec::new();
    for k in keys {
        let old = a.get(k).cloned();
        let new = b.get(k).cloned();
        if old != new {
            diff.push(SceneDiffEntry {
                entity: k.0.clone(),
                component: k.1.clone(),
                field: k.2.clone(),
                old,
                new,
            });
        }
    }
    diff
}
