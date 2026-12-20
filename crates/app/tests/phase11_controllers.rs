//! Phase 11 (ENG-11-04) isolated model of multiple independent controllers:
//! explicit phase/priority order, shared-property ownership conflicts,
//! deterministic lifecycle/snapshot/reload diagnostics. Test-only prototype.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    Input,
    Update,
    Late,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Spec {
    name: String,
    phase: Phase,
    priority: i32,
    writes: Vec<String>,
}

impl Spec {
    fn new(name: &str, phase: Phase, priority: i32, writes: &[&str]) -> Self {
        Self {
            name: name.into(),
            phase,
            priority,
            writes: writes.iter().map(|s| s.to_string()).collect(),
        }
    }
    fn order_key(&self) -> (Phase, i32, &str) {
        (self.phase, self.priority, self.name.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProtoError {
    code: &'static str,
    controller: String,
    msg: String,
}

type Result<T> = std::result::Result<T, ProtoError>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct MultiWorld {
    specs: BTreeMap<String, Spec>,
    states: BTreeMap<String, BTreeMap<String, i64>>,
    shared: BTreeMap<String, i64>,
    log: Vec<String>,
}

impl MultiWorld {
    fn register(&mut self, specs: Vec<Spec>) -> Result<()> {
        let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
        for spec in &specs {
            for key in &spec.writes {
                if let Some(prev) = owners.insert(key, &spec.name) {
                    return Err(ProtoError {
                        code: "E300",
                        controller: spec.name.clone(),
                        msg: format!(
                            "conflito de escrita em '{key}' entre '{prev}' e '{}'",
                            spec.name
                        ),
                    });
                }
            }
        }
        for spec in specs {
            self.states.entry(spec.name.clone()).or_default();
            self.specs.insert(spec.name.clone(), spec);
        }
        Ok(())
    }

    fn ordered(&self) -> Vec<&Spec> {
        let mut v: Vec<&Spec> = self.specs.values().collect();
        v.sort_by_key(|s| s.order_key());
        v
    }

    fn load_all(&mut self) -> Vec<String> {
        let ordered: Vec<String> = self.ordered().iter().map(|s| s.name.clone()).collect();
        for name in &ordered {
            self.log.push(format!("load:{name}"));
        }
        ordered
    }

    fn tick(&mut self) -> Vec<String> {
        let order: Vec<(String, Vec<String>)> = self
            .ordered()
            .into_iter()
            .map(|spec| (spec.name.clone(), spec.writes.clone()))
            .collect();
        let mut ran = Vec::new();
        for (name, writes) in order {
            ran.push(name.clone());
            self.log.push(format!("update:{name}"));
            for key in writes {
                *self.shared.entry(key).or_default() += 1;
            }
            let state = self.states.get_mut(&name).expect("registered");
            *state.entry("ticks".into()).or_default() += 1;
        }
        ran
    }

    fn write_shared(&mut self, controller: &str, key: &str, value: i64) -> Result<()> {
        let owns = self
            .specs
            .get(controller)
            .is_some_and(|s| s.writes.iter().any(|k| k == key));
        if !owns {
            return Err(ProtoError {
                code: "E301",
                controller: controller.to_string(),
                msg: format!("'{controller}' nao declarou ownership de '{key}'"),
            });
        }
        self.shared.insert(key.to_string(), value);
        Ok(())
    }

    fn unload_all(&mut self, fail: Option<&str>) -> (Vec<String>, Vec<ProtoError>) {
        let mut order: Vec<String> = self.ordered().iter().map(|s| s.name.clone()).collect();
        order.reverse();
        let mut unloaded = Vec::new();
        let mut errors = Vec::new();
        for name in order {
            self.states.remove(&name);
            self.specs.remove(&name);
            self.log.push(format!("unload:{name}"));
            if fail == Some(name.as_str()) {
                errors.push(ProtoError {
                    code: "E302",
                    controller: name.clone(),
                    msg: format!("unload de '{name}' falhou; limpeza continuou"),
                });
            }
            unloaded.push(name);
        }
        (unloaded, errors)
    }

    fn reload(&mut self, new_specs: Vec<Spec>) -> Result<()> {
        for spec in &new_specs {
            if let Some(old) = self.specs.get(&spec.name)
                && (old.phase != spec.phase
                    || old.priority != spec.priority
                    || old.writes != spec.writes)
            {
                return Err(ProtoError {
                    code: "E303",
                    controller: spec.name.clone(),
                    msg: format!(
                        "schema do controlador '{}' mudou; reinicie a cena",
                        spec.name
                    ),
                });
            }
        }
        let new_names: BTreeSet<String> = new_specs.iter().map(|s| s.name.clone()).collect();
        let old_names: Vec<String> = self.specs.keys().cloned().collect();
        for old in old_names {
            if !new_names.contains(&old) {
                self.specs.remove(&old);
                self.states.remove(&old);
            }
        }
        for spec in new_specs {
            self.specs.insert(spec.name.clone(), spec);
        }
        Ok(())
    }
}

#[test]
fn conflict_is_explicit_and_order_is_phase_priority_name() {
    let mut world = MultiWorld::default();
    let conflict = world.register(vec![
        Spec::new("equip", Phase::Update, 10, &["bonus"]),
        Spec::new("dialog", Phase::Late, 0, &["bonus"]),
    ]);
    let err = conflict.unwrap_err();
    assert_eq!(err.code, "E300");
    assert!(err.msg.contains("equip") && err.msg.contains("dialog"));
    assert!(world.specs.is_empty(), "conflict rejects before load");

    let mut world = MultiWorld::default();
    world
        .register(vec![
            Spec::new("camera", Phase::Late, 0, &[]),
            Spec::new("dialog", Phase::Late, 0, &["dialog_open"]),
            Spec::new("equip", Phase::Update, 10, &["bonus"]),
            Spec::new("inventory", Phase::Input, 0, &[]),
        ])
        .unwrap();
    assert_eq!(
        world.tick(),
        vec!["inventory", "equip", "camera", "dialog"],
        "same phase breaks ties by name; no implicit last-writer wins"
    );
    assert_eq!(world.tick(), vec!["inventory", "equip", "camera", "dialog"]);
    let err = world.write_shared("camera", "bonus", 9).unwrap_err();
    assert_eq!(err.code, "E301");
    assert!(err.controller == "camera");
    assert!(err.msg.contains("bonus"));
    world.write_shared("equip", "bonus", 3).unwrap();
    assert_eq!(world.shared["bonus"], 3);
}

#[test]
fn lifecycle_snapshot_and_reload_preserve_state_or_fail_diagnosed() {
    let specs = || {
        vec![
            Spec::new("equip", Phase::Update, 10, &["bonus"]),
            Spec::new("dialog", Phase::Late, 0, &["dialog_open"]),
        ]
    };
    let mut world = MultiWorld::default();
    world.register(specs()).unwrap();
    assert_eq!(world.load_all(), vec!["equip", "dialog"]);
    world.tick();
    world.tick();
    let snapshot = world.clone();
    assert_eq!(world.states["equip"]["ticks"], 2);

    // Reload with compatible schemas keeps per-controller state.
    world.reload(specs()).unwrap();
    assert_eq!(world.states["equip"]["ticks"], 2);
    assert_eq!(world.states["dialog"]["ticks"], 2);

    // Incompatible lifecycle/schema change requires explicit scene restart.
    let mut changed = specs();
    changed[0].priority = 99;
    let err = world.reload(changed).unwrap_err();
    assert_eq!(err.code, "E303");

    // Unload is reverse order, continues after a failing unload, and a fresh
    // world restored from snapshot continues deterministically.
    let (unloaded, errors) = world.unload_all(Some("dialog"));
    assert_eq!(unloaded, vec!["dialog", "equip"]);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "E302");
    assert!(world.specs.is_empty());
    world.register(specs()).unwrap();
    assert!(
        world.states["equip"].is_empty(),
        "fresh load must not keep old controller state"
    );
    world.states = snapshot.states.clone();
    world.specs = snapshot.specs.clone();
    world.shared = snapshot.shared.clone();
    world.log = snapshot.log.clone();
    assert_eq!(world, snapshot);
    world.tick();
    assert_eq!(world.states["equip"]["ticks"], 3);
}

#[test]
fn composed_single_controller_handles_same_two_behavior_case() {
    // Baseline for S01 cost comparison: one controller module can dispatch two
    // internal functions in explicit order without core changes.
    let mut props = BTreeMap::new();
    let mut log = Vec::new();
    let tick = |props: &mut BTreeMap<String, i64>, log: &mut Vec<String>| {
        // inventory behavior
        *props.entry("items".into()).or_default() += 1;
        log.push("inventory".into());
        // equipment behavior (single controller calls helper after inventory)
        if props.get("items").copied().unwrap_or(0) > 0 {
            props.insert("bonus".into(), 2);
        }
        log.push("equip".into());
    };
    tick(&mut props, &mut log);
    tick(&mut props, &mut log);
    assert_eq!(props["items"], 2);
    assert_eq!(props["bonus"], 2);
    assert_eq!(log, vec!["inventory", "equip", "inventory", "equip"]);
}
