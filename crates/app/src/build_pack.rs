//! Deterministic `.pak` assembly for `engine build` (ENG-10-01/02): validates
//! sources via check, compiles Luau to bytecode, derives atlas + binary asset
//! metadata, and includes only modules enabled by the project's features and
//! plugins. PNG/TOML/Luau sources are never modified.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use api::EngineError;
use cli::EngineConfig;
use pak::{EntryKind, PakBuilder};

use crate::pak_meta::PakMeta;

pub struct BuiltPak {
    pub bytes: Vec<u8>,
    pub hash: String,
    pub entries: usize,
    pub meta: PakMeta,
}

pub fn assemble(
    root: &Path,
    config: &EngineConfig,
    target: &str,
    profile: &str,
    source_hash: &str,
) -> Result<BuiltPak, EngineError> {
    let palette = match &config.palette {
        Some(p) => gfx::Palette::load(&crate::project::project_path(root, p)?)?,
        None => gfx::Palette::default(),
    };
    let registry = crate::project_mount::load_assets(root, &palette)?;
    let pack_assets = assets::export_pack(&registry)?;
    let mut builder = PakBuilder::new();
    let feature_set: BTreeSet<&str> = config.features.iter().map(String::as_str).collect();
    let meta = PakMeta {
        schema: crate::pak_meta::PAK_META_SCHEMA,
        engine_version: env!("CARGO_PKG_VERSION").to_string(),
        luau_version: script::runtime_version(),
        target: target.to_string(),
        profile: profile.to_string(),
        features: sorted_unique(&config.features),
        modules: std::iter::once("core".to_string())
            .chain(sorted_unique(&config.features))
            .collect(),
        api_version: schema::ENGINE_API_VERSION.to_string(),
        scene_schema: schema::SCENE_SCHEMA,
        source_hash: source_hash.to_string(),
    };
    builder.add(
        EntryKind::Config,
        "engine.toml",
        std::fs::read(root.join("engine.toml")).map_err(|e| io_err(root, &e))?,
    )?;
    builder.add(EntryKind::Palette, "palette.bin", palette.to_bytes())?;
    builder.add(EntryKind::AssetIndex, "assets.bin", pack_assets.index)?;
    builder.add(EntryKind::Atlas, "atlas.bin", pack_assets.atlas)?;
    for rel in [
        "invariants.toml",
        "llms.txt",
        "AGENTS.md",
        "TASK.md",
        "ART_TODO.md",
    ] {
        let path = root.join(rel);
        if path.is_file() {
            builder.add(
                EntryKind::Text,
                rel,
                std::fs::read(&path).map_err(|e| io_err(&path, &e))?,
            )?;
        }
    }
    add_text_dir(&mut builder, root, "scenes", &["toml"], EntryKind::Scene)?;
    if let Some(scene) = &config.scene {
        add_extra_file(&mut builder, root, key_of(scene), scene, EntryKind::Scene)?;
    }
    if feature_set.contains("juice") {
        add_text_dir(&mut builder, root, "vfx", &["toml"], EntryKind::Vfx)?;
    }
    add_script_file(
        &mut builder,
        root,
        "main.luau",
        "main.luau",
        EntryKind::Bytecode,
    )?;
    add_controller_scripts(&mut builder, root)?;
    add_test_scripts(&mut builder, root)?;
    add_enabled_plugins(&mut builder, root, &config.plugins.enabled)?;
    builder.add(EntryKind::Meta, "pak.toml", meta.render()?.into_bytes())?;
    let entries = builder.entries_len();
    let bytes = builder.build()?;
    let hash = format!("{:016x}", fnv1a(&bytes));
    Ok(BuiltPak {
        bytes,
        hash,
        entries,
        meta,
    })
}

fn sorted_unique(values: &[String]) -> Vec<String> {
    let mut out = values.to_vec();
    out.sort();
    out.dedup();
    out
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn key_of(rel: &str) -> String {
    rel.replace('\\', "/").trim_start_matches("./").to_string()
}

fn add_text_dir(
    builder: &mut PakBuilder,
    root: &Path,
    dir: &str,
    exts: &[&str],
    kind: EntryKind,
) -> Result<(), EngineError> {
    let mut files = Vec::new();
    walk_files(&root.join(dir), &mut files)?;
    files.sort();
    for path in files {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !exts.contains(&ext) {
            continue;
        }
        let rel = rel_path(root, &path);
        let bytes = std::fs::read(&path).map_err(|e| io_err(&path, &e))?;
        builder.add(kind, &rel, bytes)?;
    }
    Ok(())
}

fn add_extra_file(
    builder: &mut PakBuilder,
    root: &Path,
    key: String,
    rel: &str,
    kind: EntryKind,
) -> Result<(), EngineError> {
    if builder.contains(&key) {
        return Ok(());
    }
    let path = root.join(rel);
    if !path.is_file() {
        return Err(ErrorFix::missing_scene(rel));
    }
    let bytes = std::fs::read(&path).map_err(|e| io_err(&path, &e))?;
    builder.add(kind, &key, bytes)?;
    Ok(())
}

struct ErrorFix;
impl ErrorFix {
    fn missing_scene(rel: &str) -> EngineError {
        EngineError::new(
            "E144",
            format!("scene file missing during build: {rel}"),
            "fix scene path in engine.toml or run engine check",
        )
    }
}

fn add_script_file(
    builder: &mut PakBuilder,
    root: &Path,
    rel: &str,
    key: &str,
    kind: EntryKind,
) -> Result<(), EngineError> {
    let path = root.join(rel);
    let source = std::fs::read_to_string(&path).map_err(|e| io_err(&path, &e))?;
    let bytecode = script::compile_chunk(rel, &source)?;
    builder.add(kind, key, bytecode)?;
    Ok(())
}

fn add_controller_scripts(builder: &mut PakBuilder, root: &Path) -> Result<(), EngineError> {
    let mut files = Vec::new();
    walk_files(&root.join("controllers"), &mut files)?;
    files.sort();
    for path in files {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "luau" | "lua") {
            continue;
        }
        let rel = rel_path(root, &path);
        let key = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let key = key
            .strip_suffix(".lua")
            .map(|b| format!("{b}.luau"))
            .unwrap_or(key);
        add_script_file(builder, root, &rel, &key, EntryKind::Bytecode)?;
    }
    Ok(())
}

fn add_test_scripts(builder: &mut PakBuilder, root: &Path) -> Result<(), EngineError> {
    let mut files = Vec::new();
    walk_files(&root.join("tests"), &mut files)?;
    files.sort();
    for path in files {
        if path.extension().and_then(|e| e.to_str()) != Some("luau") {
            continue;
        }
        let rel = rel_path(root, &path);
        add_script_file(builder, root, &rel, &rel, EntryKind::Test)?;
    }
    Ok(())
}

fn add_enabled_plugins(
    builder: &mut PakBuilder,
    root: &Path,
    enabled: &[String],
) -> Result<(), EngineError> {
    let names = sorted_unique(enabled);
    for name in names {
        let dir = root.join("plugins").join(&name);
        let manifest = dir.join("plugin.toml");
        if !manifest.is_file() {
            return Err(EngineError::new(
                "E094",
                format!("plugin habilitado não encontrado: {name}"),
                format!("crie plugins/{name}/plugin.toml ou remova de [plugins] enabled"),
            ));
        }
        let mut files = Vec::new();
        walk_files(&dir, &mut files)?;
        files.sort();
        for path in files {
            let rel = rel_path(root, &path);
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            match ext {
                "luau" | "lua" => add_script_file(builder, root, &rel, &rel, EntryKind::Bytecode)?,
                "toml" | "txt" | "md" => {
                    let bytes = std::fs::read(&path).map_err(|e| io_err(&path, &e))?;
                    builder.add(EntryKind::Text, &rel, bytes)?;
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), EngineError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| io_err(dir, &e))?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk_files(&path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn io_err(path: &Path, e: &std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("could not read {}: {e}", path.display()),
        "check project file permissions",
    )
}
