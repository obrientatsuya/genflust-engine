//! Semantic diffs for Live View: turn scene TOML edits into readable agent
//! actions (component add, attribute change, entity add) and classify other
//! project file changes. Pure functions, unit-tested.
use std::collections::BTreeMap;

use live::agent::AgentAction;

pub fn diff_scene(old: &str, new: &str) -> Vec<AgentAction> {
    let Ok(old_doc) = toml::from_str::<toml::Value>(old) else {
        return vec![AgentAction::new("scene_change", "", "scene updated")];
    };
    let Ok(new_doc) = toml::from_str::<toml::Value>(new) else {
        return vec![AgentAction::new("scene_change", "", "scene updated")];
    };
    let old_entities = entities(&old_doc);
    let new_entities = entities(&new_doc);
    let mut actions = Vec::new();
    for (key, new_entity) in &new_entities {
        let Some(old_entity) = old_entities.get(key) else {
            let preset = new_entity
                .get("preset")
                .and_then(|v| v.as_str())
                .map(|p| format!(" ({p})"))
                .unwrap_or_default();
            actions.push(AgentAction::new(
                "entity_add",
                key,
                &format!("new entity{preset}"),
            ));
            continue;
        };
        diff_entity(key, old_entity, new_entity, &mut actions);
    }
    for key in old_entities.keys() {
        if !new_entities.contains_key(key) {
            actions.push(AgentAction::new("entity_remove", key, "removed entity"));
        }
    }
    if actions.is_empty() && old != new {
        actions.push(AgentAction::new("scene_change", "", "scene updated"));
    }
    actions
}

fn entities(doc: &toml::Value) -> BTreeMap<String, &toml::Value> {
    let mut map = BTreeMap::new();
    if let Some(list) = doc.get("entities").and_then(|v| v.as_array()) {
        for entity in list {
            if let Some(key) = entity.get("key").and_then(|v| v.as_str()) {
                map.insert(key.to_string(), entity);
            }
        }
    }
    map
}

fn diff_entity(key: &str, old: &toml::Value, new: &toml::Value, out: &mut Vec<AgentAction>) {
    let old_comps = old.get("components").and_then(|v| v.as_table());
    let new_comps = new.get("components").and_then(|v| v.as_table());
    if let Some(table) = new_comps {
        for (comp, new_val) in table {
            let Some(new_table) = new_val.as_table() else {
                continue;
            };
            let old_table = old_comps
                .and_then(|t| t.get(comp))
                .and_then(|v| v.as_table());
            if old_table.is_none() && !old_comps.is_some_and(|t| t.contains_key(comp)) {
                let summary = table_summary(new_table);
                let detail = if summary.is_empty() {
                    format!("{comp} added")
                } else {
                    format!("{comp} {summary}")
                };
                out.push(AgentAction::new("component_add", key, &detail));
                continue;
            }
            let old_table = old_table.cloned().unwrap_or_default();
            for (field, new_field) in new_table {
                let old_field = old_table.get(field);
                if old_field == Some(new_field) {
                    continue;
                }
                let before = old_field.map(render).unwrap_or_else(|| "-".into());
                let after = render(new_field);
                let label = if comp == "props" {
                    field.clone()
                } else {
                    format!("{comp}.{field}")
                };
                out.push(AgentAction::new(
                    "prop_change",
                    key,
                    &format!("{label} {before} -> {after}"),
                ));
            }
            for field in old_table.keys() {
                if !new_table.contains_key(field) {
                    out.push(AgentAction::new(
                        "prop_change",
                        key,
                        &format!("{comp}.{field} removed"),
                    ));
                }
            }
        }
        if let Some(old_table) = old_comps {
            for comp in old_table.keys() {
                if !table.contains_key(comp) {
                    out.push(AgentAction::new(
                        "component_remove",
                        key,
                        &format!("{comp} removed"),
                    ));
                }
            }
        }
    }
    if let (Some(a), Some(b)) = (
        old.get("controller").and_then(|v| v.as_table()),
        new.get("controller").and_then(|v| v.as_table()),
    ) && a != b
    {
        let before = a.get("module").and_then(|v| v.as_str()).unwrap_or("-");
        let after = b.get("module").and_then(|v| v.as_str()).unwrap_or("-");
        out.push(AgentAction::new(
            "prop_change",
            key,
            &format!("controller.module {before} -> {after}"),
        ));
    }
}

fn table_summary(table: &toml::map::Map<String, toml::Value>) -> String {
    table
        .iter()
        .filter(|(_, v)| !v.is_table() && !v.is_array())
        .map(|(k, v)| format!("{k}={}", render(v)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn render(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => {
            if f.fract() == 0.0 {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        toml::Value::Boolean(b) => b.to_string(),
        other => other.to_string(),
    }
}

/// Classify a project file path into a user-facing action when there is no
/// structural TOML diff (new/deleted files, Luau scripts, tests, assets).
pub fn file_action(rel: &str, new_file: bool, deleted: bool) -> AgentAction {
    if deleted {
        return AgentAction::new("file_change", rel, "removed");
    }
    let kind = if rel.starts_with("tests/") && rel.ends_with(".luau") {
        if new_file { "test_add" } else { "test_change" }
    } else if rel.starts_with("controllers/") || rel == "main.luau" || rel.starts_with("systems/") {
        "code_change"
    } else if rel.starts_with("assets/") {
        "file_change"
    } else if rel == "engine.toml" {
        "scene_change"
    } else {
        "file_change"
    };
    let detail = if new_file {
        "new file"
    } else if rel.starts_with("tests/") {
        "test scenario updated"
    } else if rel.starts_with("controllers/") || rel == "main.luau" {
        "script updated"
    } else {
        "file updated"
    };
    AgentAction::new(kind, rel, detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENE: &str = r#"schema = 1
name = "level1"

[[entities]]
key = "enemy1"
preset = "enemy"
[entities.components.transform]
x = 83
y = 136
[entities.components.props]
speed = 1
alive = 1
"#;

    #[test]
    fn scene_diff_reports_attribute_change_and_component_add() {
        let new = SCENE.replace("speed = 1", "speed = 3").replace(
            "[entities.components.props]",
            "[entities.components.velocity]\nvx = 2.0\nvy = 0.0\n[entities.components.props]",
        );
        let actions = diff_scene(SCENE, &new);
        assert!(
            actions.iter().any(|a| a.kind == "component_add"
                && a.target == "enemy1"
                && a.detail.contains("velocity")),
            "{actions:?}"
        );
        assert!(
            actions.iter().any(|a| a.kind == "prop_change"
                && a.target == "enemy1"
                && a.detail == "speed 1 -> 3"
                && a.tone() == "change"),
            "{actions:?}"
        );
    }

    #[test]
    fn scene_diff_reports_new_entities_and_file_classification() {
        let with_entity = format!("{SCENE}\n[[entities]]\nkey = \"bomb1\"\npreset = \"bomb\"\n");
        let actions = diff_scene(SCENE, &with_entity);
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "entity_add" && a.target == "bomb1")
        );
        let test = file_action("tests/speed.luau", true, false);
        assert_eq!(test.kind, "test_add");
        assert_eq!(test.tone(), "new");
        let code = file_action("controllers/player.luau", false, false);
        assert_eq!(code.kind, "code_change");
        assert_eq!(code.tone(), "change");
        assert_eq!(file_action("out/x", false, true).detail, "removed");
        assert!(diff_scene(SCENE, SCENE).is_empty());
    }
}
