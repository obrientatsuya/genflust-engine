//! `engine build` (phase 9 headless preflight): validates the project with the
//! same check core and writes a deterministic manifest of source inputs. No
//! editor/GUI step is ever required; distribution bytecode/.pak packaging is
//! layered on top in phase 10.
use std::path::{Path, PathBuf};

use api::{EngineError, Formatter, Value};
use cli::EngineConfig;

pub fn run(root: &Path, fmt: &dyn Formatter) -> Result<i32, EngineError> {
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
        config
            .features
            .iter()
            .map(|f| vec![Value::s(f.clone())])
            .collect(),
    );
    let manifest = Value::map(vec![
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
        ("features".into(), features),
        ("files".into(), table),
    ]);
    let out_dir = root.join("out/build");
    std::fs::create_dir_all(&out_dir).map_err(|e| {
        EngineError::new(
            "E144",
            format!("could not create out/build: {e}"),
            "check permissions in out/",
        )
    })?;
    let manifest_path = out_dir.join("manifest.toon");
    std::fs::write(&manifest_path, fmt.format("manifest", &manifest)).map_err(|e| {
        EngineError::new(
            "E144",
            format!("could not write build manifest: {e}"),
            "check permissions in out/build/",
        )
    })?;
    println!(
        "build: ok ({} files, manifest out/build/manifest.toon)",
        files.len()
    );
    Ok(0)
}

fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, u64, u64)>,
) -> Result<(), EngineError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| io_err(dir, e))?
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
            let bytes = std::fs::read(&path).map_err(|e| io_err(&path, e))?;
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

fn io_err(path: &Path, e: std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("could not read {}: {e}", path.display()),
        "check project file permissions",
    )
}
