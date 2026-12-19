//! Concrete runtime->TOML persistence plans: show old/new values, accept only
//! selected changes and reject transient runtime data or numeric handles.

use api::EngineError;

use super::scene_doc_diff::doc_diff;
use super::scene_doc_types::{LOGICAL_SLOTS, SceneDiffEntry, SceneDoc, scene_err};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeValue {
    pub entity: String,
    pub component: String,
    pub field: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistEntry {
    pub entity: String,
    pub component: String,
    pub field: String,
    pub old: Option<String>,
    pub new: String,
}

impl SceneDoc {
    /// Build a concrete runtime->TOML diff plan. Only schema fields, props,
    /// controller fields/state and kit references are accepted; transient
    /// runtime data and numeric handles are rejected (never persisted).
    pub fn plan_persist(&self, values: &[RuntimeValue]) -> Result<Vec<PersistEntry>, EngineError> {
        let views = self.entities();
        let mut entries = Vec::new();
        for rv in values {
            if is_transient(&rv.component, &rv.field) {
                return Err(scene_err(
                    format!(
                        "transient runtime value cannot be persisted: {}.{}.{}",
                        rv.entity, rv.component, rv.field
                    ),
                    "persist only schema fields, props, controller state or entity-key references",
                ));
            }
            let Some(view) = views.iter().find(|e| e.key == rv.entity) else {
                return Err(scene_err(
                    format!("runtime entity not in scene: {}", rv.entity),
                    "use the entity key from the scene (no runtime handles)",
                ));
            };
            let old = if rv.component == "reference" {
                if !LOGICAL_SLOTS.contains(&rv.field.as_str()) {
                    return Err(EngineError::new(
                        "E038",
                        format!("logical reference slot not in kit schema: {}", rv.field),
                        format!("use one of: {}", LOGICAL_SLOTS.join(", ")),
                    ));
                }
                if rv.value.parse::<i64>().is_ok() {
                    return Err(scene_err(
                        format!(
                            "runtime handle {} cannot be persisted as a reference",
                            rv.value
                        ),
                        "use the target entity key (string), not a runtime ID",
                    ));
                }
                view.references.get(&rv.field).cloned()
            } else {
                view.components
                    .iter()
                    .find(|c| c.name == rv.component)
                    .and_then(|c| c.fields.iter().find(|f| f.name == rv.field))
                    .map(|f| f.value.clone())
            };
            if rv.component != "reference"
                && rv.component != "props"
                && rv.component != "controller"
                && !matches!(
                    rv.component.as_str(),
                    "transform" | "sprite" | "velocity" | "collider"
                )
            {
                return Err(scene_err(
                    format!(
                        "component cannot be persisted from runtime: {}",
                        rv.component
                    ),
                    "use a schema component, props, controller or reference",
                ));
            }
            entries.push(PersistEntry {
                entity: rv.entity.clone(),
                component: rv.component.clone(),
                field: rv.field.clone(),
                old,
                new: rv.value.clone(),
            });
        }
        Ok(entries)
    }

    /// Apply only the selected entries of a persist plan, returning the
    /// concrete old->new TOML diff. Unselected runtime values stay out.
    pub fn apply_persist(
        &mut self,
        entries: &[PersistEntry],
        selected: &[usize],
    ) -> Result<Vec<SceneDiffEntry>, EngineError> {
        let mut candidate = self.clone();
        for &index in selected {
            let entry = entries.get(index).ok_or_else(|| {
                scene_err(
                    format!("persist selection index out of range: {index}"),
                    "select entries from the plan",
                )
            })?;
            if entry.component == "reference" {
                candidate.set_reference(&entry.entity, &entry.field, Some(&entry.new))?;
            } else {
                candidate.set_field(&entry.entity, &entry.component, &entry.field, &entry.new)?;
            }
        }
        let diff = doc_diff(&self.doc, &candidate.doc);
        self.commit(candidate.doc)?;
        Ok(diff)
    }
}

fn is_transient(component: &str, field: &str) -> bool {
    matches!(
        component,
        "runtime" | "id" | "gen" | "handle" | "lifecycle" | "frame"
    ) || matches!(
        field,
        "id" | "gen" | "generation" | "handle" | "raw" | "raw_id" | "frame"
    )
}
