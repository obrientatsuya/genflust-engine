//! `engine assets` (ENGINE_VISION2 §4.8 fase 6): catálogo de assets por nome
//! com tamanho, frames, tags, pivô/hitbox e animações dos sidecars TOML.

use std::path::Path;

use api::{EngineError, Formatter, Value};
use core::DEFAULT_SEED;

use crate::Project;

pub fn run(root: &Path, fmt: &dyn Formatter, full: bool) -> Result<i32, EngineError> {
    let project = Project::build(root, DEFAULT_SEED)?;
    let registry = project.registry.lock().expect("poisoned");
    let mut rows = Vec::new();
    for name in registry.names() {
        let Some(index) = registry.resolve(name) else {
            continue;
        };
        let Some(sprite) = registry.sprite(index) else {
            continue;
        };
        let meta = registry.meta(name).cloned().unwrap_or_default();
        let pivot = meta
            .pivot
            .map(|p| format!("{},{}", p[0], p[1]))
            .unwrap_or_default();
        let hitbox = meta
            .hitbox
            .map(|h| format!("{},{},{},{}", h[0], h[1], h[2], h[3]))
            .unwrap_or_default();
        let mut row = vec![
            Value::s(name),
            Value::i(sprite.width as i64),
            Value::i(sprite.height as i64),
            Value::i(meta.frames.max(1) as i64),
            Value::i(meta.fps.max(8) as i64),
            Value::s(meta.tags.join(",")),
            Value::s(pivot),
            Value::s(hitbox),
        ];
        if full {
            let animations = meta
                .animations
                .iter()
                .map(|a| format!("{}:{}-{}@{}", a.name, a.from, a.to, a.fps))
                .collect::<Vec<_>>()
                .join(",");
            row.push(Value::s(animations));
        }
        rows.push(row);
    }
    let mut fields = vec![
        "name".into(),
        "w".into(),
        "h".into(),
        "frames".into(),
        "fps".into(),
        "tags".into(),
        "pivot".into(),
        "hitbox".into(),
    ];
    if full {
        fields.push("animations".into());
    }
    print!("{}", fmt.format("assets", &Value::table(fields, rows)));
    Ok(0)
}
