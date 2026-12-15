//! `engine live [--theme <t>] [--calm] [--sound]` (ENGINE_VISION2 §7.2 /
//! ENG-08): assina o barramento de observação, alimenta painéis/efeitos/
//! timeline/métricas/som opcionais, grava pacote de sessão (`out/live-session.json`),
//! trace do bot do playtest e, com `--out`, o preview PNG do dashboard.
use std::path::Path;
use std::time::{Duration, Instant};

use api::{EngineError, EventSink, Formatter, ObservationEvent, Value};
use events::{Event, EventBus};
use live::timelapse::{Revision, SessionPackage};
use live::{LiveRegistry, LiveView, Theme};

use crate::Project;
use crate::devcmd::Watcher;

#[allow(clippy::too_many_arguments)]
pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    seed: u64,
    frames: Option<u64>,
    timeout_ms: Option<u64>,
    overlay: bool,
    select: Option<u64>,
    theme: Option<&str>,
    calm: bool,
    sound: bool,
    out: Option<&Path>,
) -> Result<i32, EngineError> {
    let (theme, warnings) = Theme::load_report(root, theme.unwrap_or("default"))?;
    let mut registry = LiveRegistry::builtin();
    registry.load_project_plugins(root)?;
    let mut view = LiveView::with_registry(theme, calm, registry, warnings).with_sound(sound);
    let (code_hash, assets_hash) = crate::fingerprint::project_hashes(root);
    let revision = Revision::new(code_hash, assets_hash);
    let mut package = SessionPackage::new("live", seed, revision.clone());
    let mut bus = EventBus::new(4096);
    let sub = bus.subscribe();

    let check_errors = crate::check::collect_check(root, &mut bus, seed)?;
    drain(&mut bus, sub, &mut view, &mut package);
    let test_frames = frames.unwrap_or(30).max(1);
    match crate::testcmd::collect(root, &[], test_frames, None) {
        Ok(failures) if failures.is_empty() => {
            bus.emit(
                "test_pass",
                Value::map(vec![("passed".into(), Value::i(1))]),
            )?;
        }
        Ok(failures) => {
            bus.emit(
                "test_fail",
                Value::map(vec![
                    ("failed".into(), Value::i(failures.len() as i64)),
                    (
                        "msg".into(),
                        Value::s(
                            failures
                                .first()
                                .map(|f| {
                                    format!(
                                        "{} expected {} actual {}",
                                        f.test, f.expected, f.actual
                                    )
                                })
                                .unwrap_or_default(),
                        ),
                    ),
                ]),
            )?;
        }
        Err(_) => {
            bus.emit("test_fail", Value::s("falha ao rodar testes"))?;
        }
    }
    drain(&mut bus, sub, &mut view, &mut package);
    let _ = check_errors;

    let mut project = Project::build(root, seed)?;
    if overlay {
        project.set_overlay(select);
    }
    project.run_frames(0)?;
    let project_sub = project.events.subscribe();
    let mut watcher = Watcher::new(root)?;
    let started = Instant::now();
    let deadline = timeout_ms.unwrap_or(5_000);
    let mut done = 0u64;
    let mut captured = 0usize;
    loop {
        if watcher.changed() {
            watcher.refresh();
            bus.set_tick(project.clock.frame);
            bus.publish("file_changed", "watcher", Value::s("arquivo alterado"));
            match project.hot_reload() {
                Ok(()) => {
                    bus.emit("reload", Value::s("hot reload ok"))?;
                }
                Err(err) => {
                    bus.emit(
                        "error",
                        Value::map(vec![
                            ("msg".into(), Value::s(&err.msg)),
                            ("code".into(), Value::s(err.code)),
                        ]),
                    )?;
                }
            }
        }
        drain(&mut bus, sub, &mut view, &mut package);
        drain_project(&mut project, project_sub, &mut view, &mut package);
        if let Some(max) = frames
            && done >= max
        {
            break;
        }
        if started.elapsed().as_millis() as u64 >= deadline {
            break;
        }
        let backup = project.snapshot()?;
        if let Err(err) = project.run_frames(1) {
            let _ = project.restore(&backup);
            bus.set_tick(project.clock.frame);
            bus.emit(
                "error",
                Value::map(vec![
                    ("msg".into(), Value::s(&err.msg)),
                    ("code".into(), Value::s(err.code)),
                ]),
            )?;
            drain(&mut bus, sub, &mut view, &mut package);
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        done += 1;
        let tick = project.clock.frame;
        if captured < 8 {
            let (ch, ah) = crate::fingerprint::project_hashes(root);
            let rev = Revision::new(ch, ah);
            let fb = project.framebuffer();
            package.add_capture(
                tick,
                &format!("frame {tick}"),
                project.frame_hash,
                fb.width as u32,
                fb.height as u32,
                fb.pixels().to_vec(),
                &rev,
            );
            captured += 1;
        }
        view.tick_ms(16);
        drain_project(&mut project, project_sub, &mut view, &mut package);
    }
    drain(&mut bus, sub, &mut view, &mut package);
    drain_project(&mut project, project_sub, &mut view, &mut package);

    let out_dir = root.join("out");
    let _ = std::fs::create_dir_all(&out_dir);
    let snapshot_path = out_dir.join("live-snapshot.toml");
    if project.save_snapshot(&snapshot_path).is_ok() {
        package.add_snapshot(
            project.clock.frame,
            "out/live-snapshot.toml",
            &format!("{:016x}", project.frame_hash),
        );
    }
    let package_path = out_dir.join("live-session.json");
    package.write(&package_path)?;
    let (ch, ah) = crate::fingerprint::project_hashes(root);
    let task = crate::journal::current_task(root);
    view.set_context(&task, &format!("{ch}/{ah}"), project.clock.frame);
    let bot = crate::playtest::execute(root, seed, frames.unwrap_or(30).clamp(1, 120), Some(1500))
        .ok()
        .map(|r| r.trace);
    if let Some(path) = out {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        live::render::save_dashboard(&view, 640, 360, path)?;
    }
    let mut extra = vec![
        ("package".into(), Value::s("out/live-session.json")),
        (
            "bot".into(),
            bot.map(|t| t.value())
                .unwrap_or_else(|| Value::map(Vec::new())),
        ),
    ];
    if let Some(path) = out {
        extra.push((
            "dashboard".into(),
            Value::s(path.to_string_lossy().to_string()),
        ));
    }
    let summary = view.summary_value_extra(extra);
    print!("{}", fmt.format("live", &summary));
    Ok(0)
}

fn drain(
    bus: &mut EventBus,
    sub: events::SubscriptionId,
    view: &mut LiveView,
    package: &mut SessionPackage,
) {
    for item in bus.drain(sub) {
        feed(view, package, &item);
    }
}

fn drain_project(
    project: &mut Project,
    sub: events::SubscriptionId,
    view: &mut LiveView,
    package: &mut SessionPackage,
) {
    for item in project.events.drain(sub) {
        if item.kind == "state_changed" {
            continue;
        }
        feed(view, package, &item);
    }
}

fn feed(view: &mut LiveView, package: &mut SessionPackage, event: &Event) {
    let observed = ObservationEvent {
        kind: event.kind.clone(),
        tick: event.tick,
        origin: event.origin.clone(),
        sequence: event.sequence,
        payload: event.payload.clone(),
    };
    package.add_event(&observed);
    view.on_observation(&observed);
}
