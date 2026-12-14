//! Validação do grafo de dados do projeto (ENG-04-02-S01): todas as cenas
//! (não só a ativa), controllers referenciados, sockets/parents via probe,
//! invariantes, manifests de plugins e sugestões "did you mean".

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use api::EngineError;
use core::Scene;
use ecs::World;

use crate::plugins;
use crate::suggest;

pub const PRESETS: &[&str] = &[
    "player",
    "enemy",
    "npc",
    "wall",
    "brick",
    "bomb",
    "explosion",
    "powerup",
    "exit",
    "static",
    "speaker",
    "empty",
    "relay",
];

pub struct GraphResult {
    pub errors: Vec<EngineError>,
    /// Nomes de sprites referenciados em todas as cenas.
    pub sprite_assets: BTreeSet<String>,
}

pub fn validate(root: &Path, config: &cli::EngineConfig) -> Result<GraphResult, EngineError> {
    let mut errors = Vec::new();
    let mut sprite_assets = BTreeSet::new();
    let controllers = controller_names(root);
    let controller_refs: Vec<&str> = controllers.iter().map(String::as_str).collect();
    let scenes_dir = root.join("scenes");
    for path in scene_files(&scenes_dir) {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        errors.extend(component_schema_errors(&rel, &path));
        match Scene::load(&path) {
            Err(mut err) => {
                if err.code == "E033"
                    && let Some(unknown) = err.msg.split("preset desconhecido:").nth(1)
                {
                    let unknown = unknown.trim();
                    let hint = suggest::suggestion(unknown, PRESETS);
                    if !hint.is_empty() {
                        err.fix = format!("{} ({hint})", err.fix);
                    }
                }
                errors.push(err);
            }
            Ok(scene) => {
                for entity in &scene.entities {
                    if let Some(controller) = &entity.controller
                        && !root
                            .join("controllers")
                            .join(format!("{}.luau", controller.module))
                            .is_file()
                    {
                        let hint = suggest::suggestion(&controller.module, &controller_refs);
                        errors.push(
                            EngineError::new(
                                "E035",
                                format!(
                                    "cena {rel}: entidade {}: controller inexistente: {}",
                                    entity.key, controller.module
                                ),
                                if hint.is_empty() {
                                    format!(
                                        "crie controllers/{}.luau ou ajuste module",
                                        controller.module
                                    )
                                } else {
                                    format!("crie controllers/{}.luau ({hint})", controller.module)
                                },
                            )
                            .at(&rel, 0),
                        );
                    }
                    if let Some(sprite) = &entity.components.sprite {
                        sprite_assets.insert(sprite.asset.clone());
                    }
                }
                if let Err(mut err) = scene.mount(&mut World::new(), &path) {
                    if err.file.is_empty() {
                        err.file = rel.clone();
                    }
                    errors.push(err);
                }
            }
        }
    }
    if let Err(err) = crate::invariants::InvariantSet::load(root) {
        errors.push(err);
    }
    plugins_graph(root, config, &mut errors);
    dedup(&mut errors);
    Ok(GraphResult {
        errors,
        sprite_assets,
    })
}

/// Validação dos componentes declarados contra o registro único de schema
/// (R14): componente desconhecido = E031 com sugestão e fix acionável.
fn component_schema_errors(rel: &str, path: &Path) -> Vec<EngineError> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = toml::from_str::<toml::Value>(&text) else {
        return Vec::new(); // erro de TOML vem de Scene::load
    };
    let registry = schema::SchemaRegistry::builtin();
    let known: Vec<&str> = registry.components.iter().map(|c| c.name).collect();
    let scene_supported = ["transform", "sprite", "velocity", "collider", "props"];
    let mut errors = Vec::new();
    let Some(entities) = value.get("entities").and_then(|v| v.as_array()) else {
        return errors;
    };
    for entity in entities {
        let Some(components) = entity.get("components").and_then(|v| v.as_table()) else {
            continue;
        };
        let key = entity
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("<sem key>");
        for name in components.keys() {
            if !scene_supported.contains(&name.as_str()) && known.contains(&name.as_str()) {
                errors.push(
                    EngineError::new(
                        "E031",
                        format!(
                            "cena {rel}: entidade {key}: componente '{name}' não é declarado em entidades de cena"
                        ),
                        format!(
                            "use [entities.components.*] com: {}",
                            scene_supported.join(", ")
                        ),
                    )
                    .at(rel, 0),
                );
                continue;
            }
            if !known.contains(&name.as_str()) {
                let hint = suggest::suggestion(name, &known);
                errors.push(
                    EngineError::new(
                        "E031",
                        format!("cena {rel}: entidade {key}: componente desconhecido: {name}"),
                        if hint.is_empty() {
                            format!(
                                "use um componente do schema: {}",
                                scene_supported.join(", ")
                            )
                        } else {
                            format!("{hint}; use um de: {}", scene_supported.join(", "))
                        },
                    )
                    .at(rel, 0),
                );
            }
        }
    }
    errors
}

fn plugins_graph(root: &Path, config: &cli::EngineConfig, errors: &mut Vec<EngineError>) {
    let installed = match plugins::scan_manifests(root) {
        Ok(map) => map,
        Err(err) => {
            errors.push(err);
            return;
        }
    };
    for (dir, manifest) in installed.values() {
        if let Err(err) = plugins::validate_manifest(root, dir, manifest) {
            // Plugin opcional inválido ainda é erro de check (diagnóstico
            // preventivo); runtime desativa se opcional.
            errors.push(err);
        }
        for dep in &manifest.requires {
            if !installed.contains_key(dep)
                && config.plugins.enabled.iter().any(|e| e == &manifest.name)
            {
                errors.push(EngineError::new(
                    "E094",
                    format!("plugin {} exige plugin ausente: {dep}", manifest.name),
                    format!("instale plugins/{dep} ou remova requires"),
                ));
            }
        }
    }
    if !config.plugins.enabled.is_empty()
        && let Err(err) = plugins::resolve_order(&config.plugins.enabled, &installed)
    {
        errors.push(err);
    }
}

fn scene_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(read) => read
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
            .collect(),
        Err(_) => Vec::new(),
    };
    files.sort();
    files
}

fn controller_names(root: &Path) -> Vec<String> {
    let dir = root.join("controllers");
    let mut names = Vec::new();
    let Ok(read) = std::fs::read_dir(&dir) else {
        return names;
    };
    let mut paths: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && path.extension().and_then(|e| e.to_str()) == Some("luau")
        {
            names.push(stem.to_string());
        }
    }
    names
}

fn dedup(errors: &mut Vec<EngineError>) {
    let mut seen = BTreeSet::new();
    errors.retain(|e| seen.insert((e.code, e.file.clone(), e.line, e.msg.clone())));
}
