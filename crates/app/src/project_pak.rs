//! Packaged project runtime (ENG-10-02): when cwd has `game.pak` and no
//! `engine.toml`, `Project::build` loads config, palette, scenes, bytecode
//! scripts and the lazy asset atlas directly from the pak. Sources are not
//! required and disabled modules are not instantiated.
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use api::EngineError;
use core::{GameBus, Rng};
use ecs::World;
use events::EventBus;
use gfx::{Framebuffer, Palette, Raster};
use input::InputState;
use pak::{EntryKind, Pak};
use script::{PakSource, ScriptHost};

use super::{BuildResult, Project};
use crate::project_mount::{apply_asset_sockets, available_features, wire_tick};

/// True when the directory is a clean packaged project (no source config).
pub(crate) fn is_package(root: &Path) -> bool {
    !root.join("engine.toml").exists() && root.join("game.pak").exists()
}

pub(crate) fn open_pak(root: &Path) -> Result<Arc<Pak>, EngineError> {
    Pak::open(&root.join("game.pak")).map(Arc::new)
}

/// Test scenario logical names (`tests/*.luau`) from source dir or pak.
pub(crate) fn test_names(root: &Path) -> Result<Vec<String>, EngineError> {
    if is_package(root) {
        let pak = open_pak(root)?;
        let mut names: Vec<String> = pak
            .entries()
            .iter()
            .filter(|e| e.kind == EntryKind::Test)
            .map(|e| e.name.clone())
            .collect();
        names.sort();
        return Ok(names);
    }
    let dir = root.join("tests");
    let mut names = Vec::new();
    if dir.is_dir() {
        let mut paths: Vec<_> = std::fs::read_dir(&dir)
            .map_err(|e| {
                EngineError::new(
                    "E120",
                    format!("não consegui ler {}: {e}", dir.display()),
                    "verifique permissões de tests/",
                )
            })?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("luau"))
            .collect();
        paths.sort();
        for path in paths {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                names.push(format!("tests/{name}"));
            }
        }
    }
    Ok(names)
}

fn entry_text(pak: &Pak, name: &str) -> Result<String, EngineError> {
    let bytes = pak.entry(name)?;
    String::from_utf8(bytes.to_vec()).map_err(|_| {
        EngineError::new(
            "E174",
            format!("{name} não é UTF-8"),
            "reconstrua o pak com engine build",
        )
    })
}

pub(crate) fn build(root: &Path, seed: u64) -> BuildResult {
    let pak = open_pak(root)?;
    let meta = crate::pak_meta::PakMeta::parse(&entry_text(&pak, "pak.toml")?)?;
    meta.check_compatible(&script::runtime_version())?;
    let config = cli::EngineConfig::parse(&entry_text(&pak, "engine.toml")?)?;
    let available = available_features();
    config.validate_features(&available)?;
    registry::resolve(&config.features, &available)?;
    crate::plugins::validate_native(&config, &available)?;
    for feature in &config.features {
        if !meta.features.contains(feature) {
            return Err(EngineError::new(
                "E025",
                format!("módulo '{feature}' não está presente no pak"),
                format!(
                    "reconstrua com engine build incluindo {feature} ou remova-o de engine.toml"
                ),
            ));
        }
    }
    let invariants = if pak.contains("invariants.toml") {
        crate::invariants::InvariantSet::from_toml(&entry_text(&pak, "invariants.toml")?)?
    } else {
        crate::invariants::InvariantSet::default()
    };
    let palette = Palette::from_bytes(&pak.entry("palette.bin")?)?;
    let (res_w, res_h) = config.resolution();
    let world = Arc::new(Mutex::new(mount_pak_scene(&pak, &config)?));
    let registry = assets::registry_from_pak(pak.clone())?;
    apply_asset_sockets(&world, &registry)?;

    let rng = Arc::new(Mutex::new(Rng::new(seed)));
    let commands = Arc::new(Mutex::new(Vec::new()));
    let registry = Arc::new(Mutex::new(registry));
    let input = Arc::new(Mutex::new(InputState::with_bindings(config.input.clone())));
    let in_draw = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let bus = Arc::new(Mutex::new(GameBus::new(4096)));
    let has_audio = config.features.iter().any(|f| f == "audio");
    let has_juice = config.features.iter().any(|f| f == "juice");
    let audio = has_audio.then(|| Arc::new(Mutex::new(audio::Mixer::new())));
    let juice = if has_juice {
        let mut state = juice::Juice::new();
        state.set_effects(load_pak_vfx(&pak)?);
        state.set_audio_available(has_audio);
        Some(Arc::new(Mutex::new(state)))
    } else {
        None
    };
    let source = Arc::new(PakSource::new(pak.clone()));
    let host = Rc::new(ScriptHost::new_with_source_limit(
        source,
        root.to_path_buf(),
        world.clone(),
        rng.clone(),
        commands.clone(),
        registry.clone(),
        input.clone(),
        in_draw,
        bus.clone(),
        juice.clone(),
        audio.clone(),
        config.script.memory_limit_bytes(),
    )?);
    let tick = wire_tick(&host, &commands, &input, &world, &bus);
    let plugins = if config.plugins.enabled.is_empty() {
        crate::plugins::PluginHost::default()
    } else {
        crate::plugins::PluginHost::load_pak(&pak, &config, &host)?
    };
    let code_hash = entry_digest(&pak, &[EntryKind::Bytecode, EntryKind::Test]);
    let assets_hash = entry_digest(&pak, &[EntryKind::AssetIndex, EntryKind::Atlas]);
    Ok(Project {
        palette,
        world,
        registry,
        rng: rng.clone(),
        scene: config.scene.clone().unwrap_or_default(),
        input,
        events: EventBus::default(),
        bus,
        last_entities: std::collections::BTreeSet::new(),
        host,
        clock: core::Clock::new(),
        tick,
        framebuffer: Framebuffer::with_size(res_w as usize, res_h as usize),
        raster: Raster::new(),
        commands,
        root: root.to_path_buf(),
        capture: None,
        profile: None,
        overlay: None,
        loaded: false,
        seed,
        frame_hash: 0,
        trace: Vec::new(),
        invariants,
        rewind: None,
        code_hash,
        assets_hash,
        plugins,
        juice,
        audio,
        pak: Some(pak),
    })
}

fn mount_pak_scene(pak: &Pak, config: &cli::EngineConfig) -> Result<World, EngineError> {
    let mut world = World::new();
    let Some(scene_path) = &config.scene else {
        return Ok(world);
    };
    let key = scene_path.replace('\\', "/");
    let text = entry_text(pak, &key)?;
    let scene = core::Scene::from_toml(&text, &key)?;
    scene.mount(&mut world, Path::new(&key))?;
    Ok(world)
}

fn load_pak_vfx(pak: &Pak) -> Result<BTreeMap<String, juice::VfxDoc>, EngineError> {
    let mut docs = BTreeMap::new();
    for info in pak.entries().iter().filter(|e| e.kind == EntryKind::Vfx) {
        let stem = info
            .name
            .rsplit('/')
            .next()
            .unwrap_or(&info.name)
            .trim_end_matches(".toml")
            .to_string();
        let text = entry_text(pak, &info.name)?;
        docs.insert(stem.clone(), juice::load_vfx_text(&stem, &text)?);
    }
    Ok(docs)
}

fn entry_digest(pak: &Pak, kinds: &[EntryKind]) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for entry in pak.entries() {
        if !kinds.contains(&entry.kind) {
            continue;
        }
        for byte in entry.name.bytes().chain(entry.checksum.to_le_bytes()) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    format!("{hash:016x}")
}
