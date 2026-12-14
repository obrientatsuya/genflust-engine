//! `engine live [--theme <t>] [--calm]` (ENGINE_VISION2 §7.2, MVP): assina o
//! barramento de observação e mostra o feed/feedback visual de check, teste,
//! reload e mudanças de arquivo. Headless por padrão; desligado custo ~0.

use std::path::Path;
use std::time::{Duration, Instant};

use api::{EngineError, EventSink, Formatter, Value};
use events::EventBus;
use live::LiveView;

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
) -> Result<i32, EngineError> {
    let theme = live::Theme::resolve(root, theme.unwrap_or("default"))?;
    let mut view = LiveView::new(theme, calm);
    let mut bus = EventBus::new(4096);
    let sub = bus.subscribe();

    // check + testes alimentam o feed na mesma sessão (sem subprocesso).
    let check_errors = match crate::check::collect_check(root, &mut bus, seed) {
        Ok((errors, _)) => errors,
        Err(err) => return Err(err),
    };
    drain(&mut bus, sub, &mut view);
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
    drain(&mut bus, sub, &mut view);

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
    loop {
        if watcher.changed() {
            watcher.refresh();
            bus.set_tick(project.clock.frame);
            bus.publish("file_changed", "watcher", Value::s("arquivo alterado"));
            match project.hot_reload() {
                Ok(()) => {}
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
        drain(&mut bus, sub, &mut view);
        drain_project(&mut project, project_sub, &mut view);
        let _ = &check_errors;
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
            drain(&mut bus, sub, &mut view);
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        done += 1;
        view.tick_ms(16);
        drain_project(&mut project, project_sub, &mut view);
    }
    drain(&mut bus, sub, &mut view);
    print!("{}", fmt.format("live", &view.summary_value()));
    Ok(0)
}

fn drain(bus: &mut EventBus, sub: events::SubscriptionId, view: &mut LiveView) {
    for item in bus.drain(sub) {
        view.on_event(&item);
    }
}

fn drain_project(project: &mut Project, sub: events::SubscriptionId, view: &mut LiveView) {
    for item in project.events.drain(sub) {
        if item.kind == "state_changed" {
            continue;
        }
        view.on_event(&item);
    }
}
