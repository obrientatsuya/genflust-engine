//! Shared diagnostics for scene documents: schema field rules (same as check),
//! core loader/validation and controller module existence. Returns structured
//! errors with stable codes and fixes; the inspector shows these verbatim.
use std::path::Path;

use api::EngineError;

use super::scene_doc_types::render_doc;

pub(crate) fn diagnostics_for(root: &Path, rel: &str, doc: &toml::Value) -> Vec<EngineError> {
    let mut errors = schema::scene_check::schema_errors(rel, doc);
    if let Some(schema) = doc.get("schema").and_then(|v| v.as_integer())
        && schema != 1
    {
        errors.push(
            EngineError::new(
                "E032",
                format!("scene {rel}: schema {schema} not supported"),
                "use schema = 1",
            )
            .at(rel, 0),
        );
        return errors;
    }
    let text = match render_doc(doc) {
        Ok(text) => text,
        Err(err) => {
            errors.push(err.at(rel, 0));
            return errors;
        }
    };
    let mut scene: core::Scene = match toml::from_str(&text) {
        Ok(scene) => scene,
        Err(err) => {
            errors.push(
                EngineError::new(
                    "E153",
                    format!("scene validation failed: {err}"),
                    "fix entity or component fields",
                )
                .at(rel, 0),
            );
            return errors;
        }
    };
    if let Err(err) = scene.resolve_presets() {
        errors.push(err.at(rel, 0));
        return errors;
    }
    if let Err(err) = scene.validate() {
        errors.push(err.at(rel, 0));
    }
    for entity in &scene.entities {
        let Some(controller) = &entity.controller else {
            continue;
        };
        if controller.module.trim().is_empty() {
            continue;
        }
        if !root
            .join("controllers")
            .join(format!("{}.luau", controller.module))
            .is_file()
        {
            errors.push(
                EngineError::new(
                    "E035",
                    format!(
                        "cena {rel}: entidade {}: controller inexistente: {}",
                        entity.key, controller.module
                    ),
                    format!(
                        "crie controllers/{}.luau ou ajuste module",
                        controller.module
                    ),
                )
                .at(rel, 0),
            );
        }
    }
    errors
}
