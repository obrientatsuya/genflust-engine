use std::path::Path;
use std::time::Instant;

use api::{EngineError, TICK_DT};
use core::Scene;
use ecs::World;

use crate::Project;
use crate::project::project_path;
use crate::project::prop_value;

fn invariance_due(set: &crate::invariants::InvariantSet) -> bool {
    !set.is_empty()
}

impl Project {
    pub(crate) fn run_inner(&mut self, frames: u64) -> Result<(), EngineError> {
        if !self.loaded {
            self.host.call_load()?;
            // `load()` conclui a montagem inicial antes do primeiro tick (§3.2).
            self.world.lock().expect("poisoned").barrier();
            self.sync_controllers()?;
            self.loaded = true;
            self.rewind_on_loaded()?;
            crate::observe::run_started(&mut self.events, self.clock.frame, self.seed, frames);
        }
        let profiling = self.profile.is_some();
        for _ in 0..frames {
            if let Some(name) = self.host.take_pending_scene() {
                self.apply_scene(&name)?;
                self.sync_controllers()?;
            }
            let t0 = profiling.then(Instant::now);
            self.trace.clear();
            self.trace.push("barrier");
            self.world.lock().expect("poisoned").barrier();
            self.sync_controllers()?;
            if self.events.has_subscribers() {
                let world = self.world.lock().expect("poisoned");
                crate::observe::entities(
                    &mut self.events,
                    &world,
                    &mut self.last_entities,
                    self.clock.frame,
                )?;
            }
            let t1 = profiling.then(Instant::now);
            if let Some(juice) = self.juice.clone() {
                let mut state = juice.lock().expect("poisoned");
                let mut world = self.world.lock().expect("poisoned");
                let step = state.step_mode(TICK_DT as f32, &mut world);
                drop(world);
                drop(state);
                if step.hitstop {
                    self.trace.push("hitstop");
                    self.clock.advance();
                    continue;
                }
                if step.slowmo_skip {
                    self.trace.push("slowmo");
                    self.clock.advance();
                    continue;
                }
            }
            self.tick.frame(&mut self.trace)?;
            self.sync_controllers()?;
            self.publish_observed();
            let t2 = profiling.then(Instant::now);
            if let Some(overlay) = self.overlay {
                let world = self.world.lock().expect("poisoned");
                let mut commands = self.commands.lock().expect("poisoned");
                crate::overlay::append(
                    &mut commands,
                    &world,
                    self.clock.frame,
                    self.framebuffer.width as i32,
                    self.framebuffer.height as i32,
                    overlay,
                );
            }
            if let Some(juice) = self.juice.as_ref() {
                let mut commands = self.commands.lock().expect("poisoned");
                juice
                    .lock()
                    .expect("poisoned")
                    .decorate(&mut commands, self.clock.frame);
            }
            self.trace.push("raster");
            {
                let commands = self.commands.lock().expect("poisoned");
                let registry = self.registry.lock().expect("poisoned");
                self.raster
                    .exec(&commands, registry.sprites(), &mut self.framebuffer);
            }
            let t3 = profiling.then(Instant::now);
            self.trace.push("hash");
            self.frame_hash = gfx::frame_hash(&self.framebuffer);
            crate::observe::state_changed(&mut self.events, self.clock.frame, self.frame_hash)?;
            let t4 = profiling.then(Instant::now);
            if let Some(profile) = self.profile.as_mut() {
                profile.add(
                    crate::profile::since(t0, t1),
                    crate::profile::since(t1, t2),
                    crate::profile::since(t2, t3),
                    crate::profile::since(t3, t4),
                );
            }
            if invariance_due(&self.invariants) {
                let world = self.world.lock().expect("poisoned");
                let tick = self.clock.frame + 1;
                self.invariants.check(&world, tick)?;
            }
            if let Some(capture) = self.capture.as_mut() {
                capture.flush()?;
            }
            self.host.gc_step()?;
            self.clock.advance();
            self.rewind_after_tick()?;
        }
        crate::observe::run_finished(&mut self.events, self.clock.frame, frames, self.frame_hash);
        Ok(())
    }

    /// Executa um cenário Luau isolado: `load` do projeto, arquivo de teste,
    /// N frames com `test_update(frame)` e `test()` final. Falha interrompe.
    pub fn run_scenario(&mut self, path: &Path, frames: u64) -> Result<(), EngineError> {
        if !self.loaded {
            self.run_frames(0)?;
        }
        self.host.exec_file(path)?;
        for frame in 0..frames {
            self.host.call_test_update(frame)?;
            self.run_frames(1)?;
        }
        self.host.call_test_finish()
    }

    /// Scenario by logical name (tests/<file>.luau) from dir or pak.
    pub fn run_scenario_name(&mut self, rel: &str, frames: u64) -> Result<(), EngineError> {
        if !self.loaded {
            self.run_frames(0)?;
        }
        self.host.exec_named(rel)?;
        for frame in 0..frames {
            self.host.call_test_update(frame)?;
            self.run_frames(1)?;
        }
        self.host.call_test_finish()
    }

    /// Sincroniza controladores com as entidades ativas (cria/troca/encerra).
    pub(crate) fn sync_controllers(&self) -> Result<(), EngineError> {
        let configs = self.world.lock().expect("poisoned").controllers();
        self.host.sync_controllers(&configs)
    }

    /// Troca de cena: prepara e valida em um mundo separado; só publica se
    /// tudo passou (§3.7). Handles antigos deixam de valer.
    pub(crate) fn apply_scene(&mut self, name: &str) -> Result<(), EngineError> {
        let (scene, label) = if let Some(pak) = &self.pak {
            let key = if name.ends_with(".toml") {
                name.to_string()
            } else {
                format!("scenes/{name}.toml")
            };
            let bytes = pak.entry(&key)?;
            let text = String::from_utf8(bytes.to_vec()).map_err(|_| {
                EngineError::new(
                    "E174",
                    format!("cena {key} n?o ? UTF-8 no pak"),
                    "reconstrua o pak com engine build",
                )
            })?;
            (Scene::from_toml(&text, &key)?, key)
        } else {
            let path = if name.ends_with(".toml") {
                project_path(&self.root, name)?
            } else {
                project_path(&self.root, &format!("scenes/{name}.toml"))?
            };
            let label = path.display().to_string();
            (Scene::load(&path)?, label)
        };
        let mut probe = World::new();
        scene.mount(&mut probe, Path::new(&label))?;
        // `unload` roda com os handles ainda válidos, antes de limpar o mundo.
        self.host.sync_controllers(&[])?;
        // Só depois do probe válido o mundo em execução é limpo. Reutiliza o
        // mesmo `World` para incrementar gerações e invalidar handles antigos.
        let mut world = self.world.lock().expect("poisoned");
        world.clear();
        scene.mount(&mut world, Path::new(&label))?;
        drop(world);
        self.bus.lock().expect("poisoned").clear();
        self.host.clear_controllers();
        self.last_entities.clear();
        self.scene = name.to_string();
        self.events.publish(
            "scene_changed",
            "engine",
            api::Value::map(vec![
                ("name".into(), api::Value::s(name)),
                ("tick".into(), api::Value::i(self.clock.frame as i64)),
            ]),
        );
        Ok(())
    }

    /// Troca de cena pública (CLI/testes); falha mantém a cena atual.
    pub fn load_scene(&mut self, name: &str) -> Result<(), EngineError> {
        self.apply_scene(name)
    }

    pub(crate) fn publish_observed(&mut self) {
        let observed = self.host.take_observed();
        for item in observed {
            let mut fields: Vec<(String, api::Value)> = item
                .payload
                .iter()
                .map(|(key, value)| (key.clone(), prop_value(value)))
                .collect();
            fields.push(("name".into(), api::Value::s(&item.name)));
            let payload = api::Value::map(fields);
            let origin = item
                .origin
                .map(|e| format!("{}", e.raw()))
                .unwrap_or_else(|| "game".to_string());
            self.events.publish(&item.kind, &origin, payload);
        }
    }

    /// Propriedades persistentes de uma entidade (observação read-only).
    pub fn props(&self, entity: ecs::EntityId) -> Option<Vec<(String, ecs::PropValue)>> {
        self.host.props(entity)
    }
}
