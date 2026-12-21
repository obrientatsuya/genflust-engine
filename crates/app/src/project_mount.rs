//! Setup do projeto (cena, assets, tick): funcoes de montagem separadas do
//! estado carregado para manter o modulo pequeno (R1).

use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use api::{Command, EngineError};
use assets::Registry;
use core::{GameBus, Scene, Tick};
use ecs::World;
use gfx::Palette;
use input::InputState;
use script::ScriptHost;

use cli::EngineConfig;

use crate::project::project_path;

/// Capacidades opcionais compiladas neste bin?rio (features Cargo).
pub(crate) fn available_features() -> Vec<&'static str> {
    let mut v = vec!["mcp", "live", "juice", "audio", "tilemap", "animation"];
    if cfg!(feature = "desktop") {
        v.push("window");
    }
    if cfg!(feature = "editor") {
        v.push("editor");
    }
    if cfg!(feature = "net") {
        v.push("net");
    }
    if cfg!(feature = "math-q32") {
        v.push("math-q32");
    }
    v
}

/// Carrega a cena (se houver) ANTES do primeiro tick; sem cena = implícita.
pub(crate) fn mount_scene(
    root: &Path,
    config: &EngineConfig,
) -> Result<Arc<Mutex<World>>, EngineError> {
    let world = Arc::new(Mutex::new(World::new()));
    if let Some(scene_path) = &config.scene {
        let path = project_path(root, scene_path)?;
        let scene = Scene::load(&path)?;
        scene.mount(&mut world.lock().expect("poisoned"), &path)?;
    }
    Ok(world)
}

/// Carrega `assets/*.png` para o runtime: falha no PRIMEIRO asset com problema
/// (fail fast); o diagnóstico completo de todos fica com o `check` (T1).
pub(crate) fn load_assets(root: &Path, palette: &Palette) -> Result<Registry, EngineError> {
    let mut registry = Registry::new();
    let assets_dir = root.join("assets");
    if assets_dir.is_dir() {
        let errors = registry.load_dir(&assets_dir, palette)?;
        if let Some(e) = errors.into_iter().next() {
            return Err(e);
        }
    }
    let maps_dir = root.join("maps");
    if maps_dir.is_dir()
        && let Some(e) = registry.load_maps(&maps_dir, palette).into_iter().next()
    {
        return Err(e);
    }
    Ok(registry)
}

/// Aplica sockets do sidecar dos assets às entidades da cena (ENG-07-09-S04):
/// `ent.attach` e consultas de socket passam a usar os metadados validados.
pub(crate) fn apply_asset_sockets(
    world: &Arc<Mutex<World>>,
    registry: &Registry,
) -> Result<(), EngineError> {
    let mut world = world.lock().expect("poisoned");
    let ids = world.active();
    for id in ids {
        let Ok(sprite) = world.sprite(id) else {
            continue;
        };
        let asset = sprite.asset.clone();
        let Some(meta) = registry.meta(&asset) else {
            continue;
        };
        for socket in &meta.sockets {
            if world.socket(id, &socket.name).is_some() {
                continue;
            }
            let fx = core::Fixed::from_f64(f64::from(socket.x)).map_err(|_| {
                EngineError::new(
                    "E153",
                    format!("socket '{}' do asset '{asset}' fora de Q16.16", socket.name),
                    "ajuste as coordenadas no editor/asset e rode engine check",
                )
            })?;
            let fy = core::Fixed::from_f64(f64::from(socket.y)).map_err(|_| {
                EngineError::new(
                    "E153",
                    format!("socket '{}' do asset '{asset}' fora de Q16.16", socket.name),
                    "ajuste as coordenadas no editor/asset e rode engine check",
                )
            })?;
            world.add_socket(id, &socket.name, fx, fy);
        }
    }
    Ok(())
}

/// Liga input, entrega, update, systems e draw ao tick (o core não conhece
/// Luau/física, R4).
pub(crate) fn wire_tick(
    host: &Rc<ScriptHost>,
    commands: &Arc<Mutex<Vec<Command>>>,
    input: &Arc<Mutex<InputState>>,
    world: &Arc<Mutex<World>>,
    bus: &Arc<Mutex<GameBus>>,
) -> Tick {
    let mut tick = Tick::new();
    {
        let input = input.clone();
        tick.set_input(Box::new(move || {
            input.lock().expect("poisoned").begin_frame();
            Ok(())
        }));
    }
    {
        let host = host.clone();
        tick.set_deliver(Box::new(move || host.deliver()));
    }
    {
        let host = host.clone();
        tick.set_update(Box::new(move || host.call_update()));
    }
    {
        let world = world.clone();
        let bus = bus.clone();
        let mut physics = physics::Physics::new();
        tick.set_systems(Box::new(move || {
            let mut world = world.lock().expect("poisoned");
            let mut bus = bus.lock().expect("poisoned");
            // Projects without colliders/velocity never pay the physics pass
            // (ENG-06-04-S04: decorative maps run without physics records).
            let needs_physics = world
                .active()
                .iter()
                .any(|e| world.collider(*e).is_ok() || world.velocity(*e).is_ok());
            if needs_physics {
                physics.step_default(&mut world, &mut bus)?;
            }
            world.apply_hierarchy();
            Ok(())
        }));
    }
    {
        let host = host.clone();
        let commands = commands.clone();
        tick.set_draw(Box::new(move || {
            commands.lock().expect("poisoned").clear();
            host.call_draw()
        }));
    }
    tick
}

/// Validação rápida sem simular (usada por `check`).
pub fn validate_world(world: &World) -> Vec<EngineError> {
    let mut errors = Vec::new();
    for e in world.active() {
        if matches!(world.lifecycle(e), Ok(ecs::Lifecycle::PendingRemoval)) {
            errors.push(EngineError::new(
                "E015",
                format!("entidade {e} presa em remoção pendente"),
                "rode a barreira do tick",
            ));
        }
    }
    errors
}
