//! `engine build` (ENG-10-01): validates with the same check core, compiles
//! Luau bytecode, derives atlas/binary asset metadata, then writes a
//! deterministic `game.pak`, package directory and manifest. `--target`
//! selects linux|windows metadata and `--profile` dev|release (invalid values
//! are E177); sources PNG/TOML/Luau are never replaced.
use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};
use cli::EngineConfig;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    target: Option<&str>,
    profile: Option<&str>,
) -> Result<i32, EngineError> {
    let target = validate_target(target)?;
    let profile = validate_profile(profile)?;
    let mut events = events::EventBus::default();
    let (errors, _missing) = crate::check::collect_check(root, &mut events, core::DEFAULT_SEED)?;
    if !errors.is_empty() {
        let rows = errors
            .iter()
            .map(|e| {
                vec![
                    Value::s(e.code),
                    Value::s(&e.file),
                    Value::i(e.line as i64),
                    Value::s(&e.msg),
                    Value::s(&e.fix),
                ]
            })
            .collect();
        eprint!("{}", fmt.format("errors", &cli::errors_value(rows)));
        return Ok(1);
    }
    let config = EngineConfig::load(root)?;
    let mut files = Vec::new();
    collect_files(root, root, &mut files)?;
    files.sort();
    let source_hash = aggregate_hash(&files);
    let built = crate::build_pack::assemble(root, &config, target, profile, &source_hash)?;
    let package_dir = root.join("out/build").join(&config.name);
    std::fs::create_dir_all(&package_dir).map_err(|e| build_io("out/build", &e))?;
    let pak_path = package_dir.join("game.pak");
    std::fs::write(&pak_path, &built.bytes).map_err(|e| {
        EngineError::new(
            "E144",
            format!("could not write {}: {e}", pak_path.display()),
            "check permissions in out/build/",
        )
    })?;
    let manifest = manifest_value(
        &config,
        &files,
        target,
        profile,
        &built,
        package_dir.strip_prefix(root).unwrap_or(&package_dir),
    );
    let manifest_text = fmt.format("manifest", &manifest);
    write_manifest(&root.join("out/build/manifest.toon"), &manifest_text)?;
    write_manifest(&package_dir.join("manifest.toon"), &manifest_text)?;
    println!(
        "build: ok ({} files, {} entries, pak {}, manifest out/build/manifest.toon)",
        files.len(),
        built.entries,
        built.hash
    );
    Ok(0)
}

fn validate_target(target: Option<&str>) -> Result<&str, EngineError> {
    let value = target.unwrap_or(if cfg!(windows) { "windows" } else { "linux" });
    match value {
        "linux" | "windows" => Ok(value),
        other => Err(EngineError::new(
            "E177",
            format!("invalid --target: {other}"),
            "use --target linux or --target windows",
        )),
    }
}

fn validate_profile(profile: Option<&str>) -> Result<&str, EngineError> {
    let value = profile.unwrap_or("release");
    match value {
        "dev" | "release" => Ok(value),
        other => Err(EngineError::new(
            "E177",
            format!("invalid --profile: {other}"),
            "use --profile dev or --profile release",
        )),
    }
}

fn manifest_value(
    config: &EngineConfig,
    files: &[(String, u64, u64)],
    target: &str,
    profile: &str,
    built: &crate::build_pack::BuiltPak,
    package_dir: &Path,
) -> Value {
    let rows: Vec<Vec<Value>> = files
        .iter()
        .map(|(rel, bytes, hash)| {
            vec![
                Value::s(rel),
                Value::i(*bytes as i64),
                Value::s(format!("{hash:016x}")),
            ]
        })
        .collect();
    let table = Value::table(vec!["path".into(), "bytes".into(), "hash".into()], rows);
    let features = Value::table(
        vec!["feature".into()],
        built
            .meta
            .features
            .iter()
            .map(|f| vec![Value::s(f.clone())])
            .collect(),
    );
    let modules = Value::table(
        vec!["module".into()],
        built
            .meta
            .modules
            .iter()
            .map(|m| vec![Value::s(m.clone())])
            .collect(),
    );
    Value::map(vec![
        ("name".into(), Value::s(config.name.clone())),
        (
            "scene".into(),
            Value::s(config.scene.clone().unwrap_or_default()),
        ),
        (
            "api_version".into(),
            Value::s(schema::ENGINE_API_VERSION.to_string()),
        ),
        ("scene_schema".into(), Value::i(schema::SCENE_SCHEMA as i64)),
        ("target".into(), Value::s(target)),
        ("profile".into(), Value::s(profile)),
        (
            "luau_version".into(),
            Value::s(built.meta.luau_version.clone()),
        ),
        (
            "engine_version".into(),
            Value::s(built.meta.engine_version.clone()),
        ),
        (
            "source_hash".into(),
            Value::s(built.meta.source_hash.clone()),
        ),
        ("pak_hash".into(), Value::s(built.hash.clone())),
        ("pak_bytes".into(), Value::i(built.bytes.len() as i64)),
        ("pak_entries".into(), Value::i(built.entries as i64)),
        (
            "package_dir".into(),
            Value::s(package_dir.to_string_lossy().replace('\\', "/")),
        ),
        ("pak".into(), Value::s("game.pak")),
        ("features".into(), features),
        ("modules".into(), modules),
        ("files".into(), table),
    ])
}

fn write_manifest(path: &Path, text: &str) -> Result<(), EngineError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| build_io("out/build", &e))?;
    }
    std::fs::write(path, text).map_err(|e| {
        EngineError::new(
            "E144",
            format!("could not write build manifest {}: {e}", path.display()),
            "check permissions in out/build/",
        )
    })
}

fn aggregate_hash(files: &[(String, u64, u64)]) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for (rel, bytes, file_hash) in files {
        for byte in rel
            .bytes()
            .chain(bytes.to_le_bytes())
            .chain(file_hash.to_le_bytes())
        {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    format!("{hash:016x}")
}

fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, u64, u64)>,
) -> Result<(), EngineError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| io_err(dir, &e))?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if matches!(name, "out" | "target" | ".git" | ".gitnexus") {
                continue;
            }
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            let bytes = std::fs::read(&path).map_err(|e| io_err(&path, &e))?;
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let mut hash = 0xcbf29ce484222325u64;
            for b in &bytes {
                hash ^= u64::from(*b);
                hash = hash.wrapping_mul(0x100000001b3);
            }
            out.push((rel, bytes.len() as u64, hash));
        }
    }
    Ok(())
}

fn build_io(what: &str, e: &std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("could not create {what}: {e}"),
        "check permissions in out/",
    )
}

fn io_err(path: &Path, e: &std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("could not read {}: {e}", path.display()),
        "check project file permissions",
    )
}
