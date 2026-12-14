//! #8/#83: erro de script carrega `file` e `line` reais, não `line = 0`.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use assets::Registry;
use core::{GameBus, Rng};
use ecs::World;
use input::InputState;
use script::ScriptHost;

fn host_with(source: &str, tag: &str) -> Result<ScriptHost, api::EngineError> {
    let dir = std::env::temp_dir().join(format!("genflust-script-{}-{tag}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("main.luau");
    std::fs::write(&path, source).expect("main.luau");

    let result = ScriptHost::new(
        &path,
        Arc::new(Mutex::new(World::new())),
        Arc::new(Mutex::new(Rng::new(42))),
        Arc::new(Mutex::new(Vec::new())),
        Arc::new(Mutex::new(Registry::new())),
        Arc::new(Mutex::new(InputState::new())),
        Arc::new(AtomicBool::new(false)),
        Arc::new(Mutex::new(GameBus::default())),
        None,
        None,
    );
    std::fs::remove_dir_all(&dir).ok();
    result
}

#[test]
fn syntax_error_reports_source_line() {
    let err = match host_with("function update(dt) end end\n", "syntax-line") {
        Ok(_) => panic!("sintaxe inválida deveria falhar"),
        Err(e) => e,
    };

    assert_eq!(err.code, "E050");
    assert_eq!(err.file, "main.luau");
    assert_eq!(err.line, 1, "linha do erro no fonte, não a do prefixo");
}

#[test]
fn runtime_error_reports_source_line() {
    let host = host_with(
        "function update(dt)\n  funcao_inexistente()\nend\n",
        "runtime-line",
    )
    .expect("script carrega");

    let err = host.call_update().expect_err("runtime falha");
    assert_eq!(err.code, "E050");
    assert_eq!(err.file, "main.luau");
    assert_eq!(err.line, 2, "linha do erro no fonte, não a do prefixo");
}

#[test]
fn binding_type_error_reports_source_line() {
    let host = host_with(
        "function update(dt)\n  gfx.rect('x', 0, 0, 1, 1, 1)\nend\n",
        "type-line",
    )
    .expect("script carrega");

    let err = host.call_update().expect_err("tipo inválido falha");
    assert!(
        err.msg.contains("bad argument"),
        "erro de conversão do binding: {err}"
    );
    assert_eq!(err.file, "main.luau");
    assert_eq!(err.line, 2);
}
