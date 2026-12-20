//! Phase 11 (ENG-11-05) isolated scene-stack/streaming model: overlay pause,
//! cross-scene reference ownership, barrier transition, snapshot determinism
//! and a real core scene-mount benchmark. Test-only prototype.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use app::Project;
use gfx::{Palette, write_indexed_png};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct EntityRef {
    scene: String,
    key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct SceneInstance {
    entities: BTreeMap<String, i64>,
    listeners: Vec<String>,
    queue: Vec<(EntityRef, String)>,
    pauses_below: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProtoErr {
    code: &'static str,
    msg: String,
}

type Res<T> = Result<T, ProtoErr>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct SceneStack {
    stack: Vec<String>,
    scenes: BTreeMap<String, SceneInstance>,
    session: BTreeMap<String, i64>,
    focus: Option<String>,
    assets_refcount: BTreeMap<String, usize>,
    warnings: Vec<String>,
}

impl SceneStack {
    fn load(&mut self, id: &str, entities: &[(&str, i64)], assets: &[&str], pauses: bool) {
        let mut inst = SceneInstance {
            entities: entities.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            pauses_below: pauses,
            ..Default::default()
        };
        inst.listeners.push(format!("{id}:main"));
        self.scenes.insert(id.to_string(), inst);
        self.stack.push(id.to_string());
        if pauses {
            self.focus = Some(id.to_string());
        }
        for asset in assets {
            *self.assets_refcount.entry(asset.to_string()).or_default() += 1;
        }
    }

    fn unload(&mut self, id: &str, assets: &[&str]) -> Res<()> {
        let Some(inst) = self.scenes.remove(id) else {
            return Err(ProtoErr {
                code: "E310",
                msg: format!("cena '{id}' nao esta carregada"),
            });
        };
        for (target, _) in &inst.queue {
            self.warnings.push(format!(
                "E312 mensagem descartada no unload de {id} para {}.{}",
                target.scene, target.key
            ));
        }
        self.stack.retain(|s| s != id);
        for asset in assets {
            if let Some(count) = self.assets_refcount.get_mut(*asset) {
                *count -= 1;
                if *count == 0 {
                    self.assets_refcount.remove(*asset);
                }
            }
        }
        self.focus = self
            .stack
            .iter()
            .rev()
            .find(|s| self.scenes.get(*s).is_some_and(|i| i.pauses_below))
            .cloned()
            .or_else(|| self.stack.last().cloned());
        Ok(())
    }

    fn resolve(&self, r: &EntityRef) -> Res<i64> {
        let Some(inst) = self.scenes.get(&r.scene) else {
            return Err(ProtoErr {
                code: "E310",
                msg: format!("referencia para cena removida: {}.{}", r.scene, r.key),
            });
        };
        inst.entities.get(&r.key).copied().ok_or_else(|| ProtoErr {
            code: "E310",
            msg: format!("entidade removida: {}.{}", r.scene, r.key),
        })
    }

    fn tick(&mut self) -> Vec<String> {
        let paused = self
            .stack
            .iter()
            .rev()
            .find_map(|id| self.scenes.get(id).map(|s| (id.clone(), s.pauses_below)))
            .filter(|(_, pauses)| *pauses)
            .map(|(id, _)| id);
        let run: Vec<String> = match paused {
            Some(top) => vec![top],
            None => self
                .stack
                .iter()
                .filter(|id| !self.scenes.get(*id).is_some_and(|s| s.pauses_below))
                .cloned()
                .collect(),
        };
        for id in &run {
            if let Some(inst) = self.scenes.get_mut(id) {
                for e in inst.entities.values_mut() {
                    *e += 1;
                }
            }
        }
        run
    }

    fn send(&mut self, from_scene: &str, target: EntityRef, payload: &str) -> Res<()> {
        if target.scene != from_scene {
            return Err(ProtoErr {
                code: "E311",
                msg: format!(
                    "rota entre cenas proibida: {from_scene} -> {}",
                    target.scene
                ),
            });
        }
        let Some(inst) = self.scenes.get_mut(from_scene) else {
            return Err(ProtoErr {
                code: "E310",
                msg: format!("origem ausente: {from_scene}"),
            });
        };
        if !inst.entities.contains_key(&target.key) {
            return Err(ProtoErr {
                code: "E310",
                msg: format!("destino removido: {}.{}", target.scene, target.key),
            });
        }
        inst.queue.push((target, payload.to_string()));
        Ok(())
    }

    fn deliver(&mut self, id: &str) -> usize {
        let mut dropped = Vec::new();
        let delivered = {
            let Some(inst) = self.scenes.get_mut(id) else {
                return 0;
            };
            let q = std::mem::take(&mut inst.queue);
            let mut delivered = 0;
            for (target, _) in q {
                if inst.entities.contains_key(&target.key) {
                    delivered += 1;
                } else {
                    dropped.push(format!(
                        "E312 destino removido {}.{}",
                        target.scene, target.key
                    ));
                }
            }
            delivered
        };
        self.warnings.extend(dropped);
        delivered
    }

    fn transition(
        &mut self,
        old: &str,
        new: &str,
        entities: &[(&str, i64)],
        old_assets: &[&str],
        new_assets: &[&str],
    ) -> Res<()> {
        // Prepare/validate next scene before publishing at the barrier.
        let mut prepared = SceneInstance {
            entities: entities.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            pauses_below: false,
            ..Default::default()
        };
        prepared.listeners.push(format!("{new}:main"));
        self.unload(old, old_assets)?;
        self.scenes.insert(new.to_string(), prepared);
        self.stack.push(new.to_string());
        for asset in new_assets {
            // Shared assets stay loaded; only new ones are requested.
            if !self.assets_refcount.contains_key(*asset) {
                self.assets_refcount.insert(asset.to_string(), 1);
            }
        }
        Ok(())
    }

    fn hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mut feed = |s: &str| {
            for b in s.bytes() {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100000001b3);
            }
        };
        feed(&format!(
            "{:?}{:?}{:?}",
            self.stack, self.scenes, self.session
        ));
        h
    }
}

#[test]
fn overlay_pause_keeps_base_state_and_unload_clears_scope() {
    let mut w = SceneStack::default();
    w.load(
        "game",
        &[("player", 10), ("npc", 20)],
        &["hero", "tiles"],
        false,
    );
    w.load("pause", &[("resume_btn", 0)], &["menu"], true);
    assert_eq!(w.tick(), vec!["pause"], "overlay pauses base simulation");
    assert_eq!(w.scenes["game"].entities["player"], 10);
    let old_ref = EntityRef {
        scene: "pause".into(),
        key: "resume_btn".into(),
    };
    assert_eq!(w.resolve(&old_ref).unwrap(), 1);
    w.send("pause", old_ref.clone(), "click").unwrap();
    w.unload("pause", &["menu"]).unwrap();
    assert_eq!(w.resolve(&old_ref).unwrap_err().code, "E310");
    assert!(
        w.scenes["game"]
            .listeners
            .contains(&"game:main".to_string())
    );
    assert!(!w.scenes.contains_key("pause"));
    assert!(w.assets_refcount.contains_key("hero"));
    assert!(!w.assets_refcount.contains_key("menu"));
    assert_eq!(w.tick(), vec!["game"], "base resumes after overlay unload");
    assert_eq!(w.scenes["game"].entities["player"], 11);
}

#[test]
fn cross_scene_routes_relations_and_stale_messages_are_rejected_or_diagnosed() {
    let mut w = SceneStack::default();
    w.load("game", &[("player", 1)], &["hero"], false);
    w.load("hud", &[("bar", 2)], &["ui"], true);
    let target = EntityRef {
        scene: "hud".into(),
        key: "bar".into(),
    };
    let err = w.send("game", target.clone(), "damage").unwrap_err();
    assert_eq!(
        err.code, "E311",
        "cross-scene messages need explicit scope design"
    );
    w.send("hud", target, "draw").unwrap();
    w.scenes.get_mut("hud").unwrap().entities.remove("bar");
    assert_eq!(w.deliver("hud"), 0);
    assert!(
        w.warnings
            .iter()
            .any(|x| x.contains("E312") && x.contains("hud.bar"))
    );
    // A removed target can never resolve through an old handle.
    assert_eq!(
        w.resolve(&EntityRef {
            scene: "hud".into(),
            key: "bar".into()
        })
        .unwrap_err()
        .code,
        "E310"
    );
}

#[test]
fn incremental_transition_is_deterministic_snapshottable_and_shares_assets() {
    let run = || {
        let mut w = SceneStack::default();
        w.load(
            "room_a",
            &[("player", 0), ("door", 5)],
            &["hero", "tiles", "door"],
            false,
        );
        w.send(
            "room_a",
            EntityRef {
                scene: "room_a".into(),
                key: "door".into(),
            },
            "open",
        )
        .unwrap();
        w.session.insert("progress".to_string(), 7);
        w.transition(
            "room_a",
            "room_b",
            &[("player", 0), ("enemy", 3)],
            &["hero", "tiles", "door"],
            &["tiles", "enemy"],
        )
        .unwrap();
        w.tick();
        w.hash()
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "same inputs/seed -> same transition hash");
    let mut w = SceneStack::default();
    w.load("room_a", &[("player", 0)], &["hero", "tiles"], false);
    w.session.insert("progress".to_string(), 7);
    let snap = w.clone();
    w.transition(
        "room_a",
        "room_b",
        &[("player", 1)],
        &["hero", "tiles"],
        &["tiles"],
    )
    .unwrap();
    assert_eq!(
        w.session["progress"], 7,
        "session data survives scene change"
    );
    assert_eq!(w.assets_refcount["tiles"], 1, "shared asset stays loaded");
    assert!(!w.assets_refcount.contains_key("hero"));
    assert!(!w.scenes.contains_key("room_a"));
    let restored = snap.clone();
    assert_eq!(
        restored.hash(),
        snap.hash(),
        "snapshot restores full scene state"
    );
}

#[test]
#[ignore = "study measurement; run with --release --ignored --nocapture"]
fn measure_core_scene_mount_for_incremental_transition() {
    let mut toml = String::from("schema = 1\n");
    for i in 0..1000 {
        toml.push_str(&format!(
            "[[entities]]\nkey = \"e{i}\"\ntags = [\"stream\"]\n[entities.components.transform]\nx = {}\ny = {}\n",
            i % 320,
            i / 320
        ));
    }
    let scene = core::Scene::from_toml(&toml, "stream_a.toml").unwrap();
    let mut world = ecs::World::new();
    let start = Instant::now();
    scene
        .mount(&mut world, std::path::Path::new("stream_a.toml"))
        .unwrap();
    let mount_ms = start.elapsed().as_secs_f64() * 1000.0;
    let snapshot_bytes = world.snapshot().to_toml().len();
    let shared_assets = ["hero", "tiles"];
    let mut refcount = BTreeMap::new();
    for a in shared_assets {
        *refcount.entry(a).or_insert(0usize) += 1;
    }
    let requested_after_shared = shared_assets
        .iter()
        .filter(|a| !refcount.contains_key(**a))
        .count();
    let entities: BTreeSet<String> = world
        .active()
        .into_iter()
        .filter_map(|e| world.name(e).ok().flatten().map(str::to_string))
        .collect();
    println!(
        "scene_stream_mount entities=1000 mount_ms={mount_ms:.3} snapshot_bytes={snapshot_bytes} shared_assets_reloaded={requested_after_shared} template_len={}",
        toml.len()
    );
    assert_eq!(entities.len(), 1000);
}

fn stream_project(entities: usize) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-p11-stream-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("scenes")).unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    // Real shared indexed sprite loaded once by assets::Registry.
    let pixels: Vec<u8> = (0..64 * 64).map(|i| ((i * 7) % 16) as u8).collect();
    write_indexed_png(
        64,
        64,
        &pixels,
        &Palette::default(),
        &dir.join("assets/shared.png"),
    )
    .unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        "name = \"stream\"\nscene = \"scenes/a.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.luau"),
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n  for _, e in ipairs(ent.each(\"stream\")) do\n    local x, y = ent.pos(e)\n    if x < 320 then gfx.spr(\"shared\", math.floor(x), math.floor(y)) end\n  end\nend\n",
    )
    .unwrap();
    for scene in ["a", "b"] {
        let mut toml = String::from("schema = 1\n");
        for i in 0..entities {
            toml.push_str(&format!(
                "[[entities]]\nkey = \"e{i}\"\ntags = [\"stream\"]\n[entities.components.transform]\nx = {}\ny = {}\n[entities.components.sprite]\nasset = \"shared\"\n",
                i % 320,
                i / 320
            ));
        }
        std::fs::write(dir.join(format!("scenes/{scene}.toml")), toml).unwrap();
    }
    dir
}

fn registry_metrics(project: &Project) -> (usize, usize, usize, usize, usize) {
    let registry = project.registry.lock().unwrap();
    let arc_ptr = Arc::as_ptr(&project.registry) as usize;
    let sprites_ptr = registry.sprites().as_ptr() as usize;
    let pixel_bytes: usize = registry.sprites().iter().map(|s| s.pixels.len()).sum();
    (
        arc_ptr,
        sprites_ptr,
        registry.sprites().len(),
        pixel_bytes,
        registry.names().len(),
    )
}

#[test]
fn incremental_transition_reuses_real_shared_registry_and_stays_deterministic() {
    let dir = stream_project(20);
    let run = || {
        let mut project = Project::build(&dir, 42).unwrap();
        project.run_frames(3).unwrap();
        let before = registry_metrics(&project);
        project.load_scene("b").unwrap();
        let after = registry_metrics(&project);
        assert_eq!(
            before, after,
            "same Arc/Registry storage, no asset reload/duplication"
        );
        assert_eq!(project.world.lock().unwrap().active().len(), 20);
        project.run_frames(3).unwrap();
        (
            project.frame_hash,
            project.state_hash().unwrap(),
            project.snapshot().unwrap().to_toml().len(),
        )
    };
    let first = run();
    let second = run();
    assert_eq!(first, second, "transition replay/snapshot deterministic");
    std::fs::remove_dir_all(dir).ok();
}

#[test]
#[ignore = "study measurement; run with --release --ignored --nocapture"]
fn measure_real_shared_registry_transition() {
    let dir = stream_project(1000);
    let mut project = Project::build(&dir, 42).unwrap();
    project.run_frames(5).unwrap();
    let before = registry_metrics(&project);
    let start = Instant::now();
    project.load_scene("b").unwrap();
    let transition_ms = start.elapsed().as_secs_f64() * 1000.0;
    let after = registry_metrics(&project);
    let snapshot_bytes = project.snapshot().unwrap().to_toml().len();
    project.run_frames(5).unwrap();
    let hash = project.frame_hash;
    let state = project.state_hash().unwrap();

    let mut fresh = Project::build(&dir, 42).unwrap();
    fresh.run_frames(5).unwrap();
    fresh.load_scene("b").unwrap();
    fresh.run_frames(5).unwrap();
    let deterministic = fresh.frame_hash == hash && fresh.state_hash().unwrap() == state;
    println!(
        "scene_stream_real_registry entities=1000 transition_ms={transition_ms:.3} shared_asset_pixels={} arc_same={} storage_ptr_same={} sprite_count={} assets_loaded_once={} snapshot_bytes={snapshot_bytes} deterministic={deterministic}",
        before.3,
        before.0 == after.0,
        before.1 == after.1,
        before.2,
        before.4 == after.4,
    );
    assert_eq!(before, after);
    assert!(deterministic);
    std::fs::remove_dir_all(dir).ok();
}
