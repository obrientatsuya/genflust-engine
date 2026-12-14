//! Fase 4: `engine why` com evidência de domínio e causas ranqueadas.

mod common;

use common::{run_engine, scratch, write};

fn base(dir: &std::path::Path, scene: &str, main_extra: &str) {
    write(
        dir,
        "engine.toml",
        "name = \"why\"\nscene = \"scenes/main.toml\"\n",
    );
    write(dir, "scenes/main.toml", scene);
    write(
        dir,
        "main.luau",
        &format!(
            "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n{main_extra}\nend\n"
        ),
    );
}

#[test]
fn why_invisible_ranks_offscreen_missing_asset_and_draw() {
    let dir = scratch("why-invisible");
    base(
        &dir,
        r#"schema = 1
[[entities]]
key = "ghost"
tags = ["ghost"]
[entities.components.transform]
x = 500
y = 500
[entities.components.sprite]
asset = "missing_asset"
"#,
        "",
    );
    let out = run_engine(&dir, &["why", "invisible", "ghost", "--frames", "1"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fora da tela"), "{text}");
    assert!(text.contains("missing_asset"), "{text}");
    assert!(text.contains("nenhum comando de desenho"), "{text}");
    assert!(text.contains("fix"), "{text}");

    // Did you mean para entidade inexistente.
    let typo = run_engine(&dir, &["why", "invisible", "ghot"]);
    assert_eq!(typo.status.code(), Some(0));
    let text = String::from_utf8_lossy(&typo.stdout);
    assert!(text.contains("entidade não encontrada"), "{text}");
    assert!(text.contains("ghost"), "sugestão: {text}");

    // Entidade visível: comando cobre a posição.
    let ok_dir = scratch("why-visible");
    base(
        &ok_dir,
        r#"schema = 1
[[entities]]
key = "player"
tags = ["player"]
[entities.components.transform]
x = 20
y = 20
"#,
        "  gfx.rect(20, 20, 8, 8, 7)",
    );
    let out = run_engine(&ok_dir, &["why", "invisible", "player"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains("fora da tela"), "{text}");
    assert!(!text.contains("nenhum comando de desenho cobre"), "{text}");
    // Sugestão também no filtro do state.
    let state = run_engine(&ok_dir, &["state", "--filter", "name:playr"]);
    assert_eq!(state.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&state.stderr).contains("player"));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&ok_dir).ok();
}

#[test]
fn why_not_moving_reports_velocity_controller_and_input() {
    let dir = scratch("why-moving");
    base(
        &dir,
        r#"schema = 1
[[entities]]
key = "runner"
tags = ["runner"]
[entities.components.transform]
x = 0
y = 0
[entities.components.velocity]
vx = 0
vy = 0
[entities.components.collider]
w = 4
h = 4
[entities.controller]
module = "idle"
"#,
        "",
    );
    write(
        &dir,
        "controllers/idle.luau",
        "local M = {}\nfunction M.update(self, e, dt) end\nreturn M\n",
    );
    let out = run_engine(&dir, &["why", "not-moving", "runner", "--frames", "1"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("velocidade zerada"), "{text}");
    assert!(text.contains("não altera velocidade"), "{text}");

    // Sem Velocity.
    let dir2 = scratch("why-novel");
    base(
        &dir2,
        "schema = 1\n[[entities]]\nkey = \"statue\"\ntags = [\"statue\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
        "",
    );
    let out = run_engine(&dir2, &["why", "moving", "statue"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("sem componente Velocity"), "{text}");
    assert!(text.contains("sem controlador"), "{text}");
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&dir2).ok();
}

#[test]
fn why_communication_relation_and_audio() {
    let dir = scratch("why-comm");
    base(
        &dir,
        r#"schema = 1
[[entities]]
key = "receiver"
tags = ["receiver"]
[entities.components.transform]
x = 1
y = 1
[entities.controller]
module = "receiver"
events = ["accepted"]
[[entities]]
key = "parent"
tags = ["parent"]
sockets = { hand = [2, 0] }
[entities.components.transform]
x = 5
y = 5
[[entities]]
key = "child"
tags = ["child"]
parent = "parent"
socket = "hand"
[entities.components.transform]
x = 7
y = 5
"#,
        "",
    );
    write(
        &dir,
        "controllers/receiver.luau",
        "local M = {}\nfunction M.on_message(self, e, name, payload) end\nreturn M\n",
    );

    let msg = run_engine(&dir, &["why", "no-message", "receiver", "ping"]);
    assert_eq!(msg.status.code(), Some(0));
    let text = String::from_utf8_lossy(&msg.stdout);
    assert!(text.contains("mensagem 'ping' não é enviada"), "{text}");

    let missing = run_engine(&dir, &["why", "no-message", "ghost", "ping"]);
    let text = String::from_utf8_lossy(&missing.stdout);
    assert!(text.contains("destino removido ou inexistente"), "{text}");
    assert!(text.contains("receiver"), "sugestão de destino: {text}");

    let evt = run_engine(&dir, &["why", "no-event", "accepted"]);
    let text = String::from_utf8_lossy(&evt.stdout);
    assert!(text.contains("evento 'accepted' não é emitido"), "{text}");

    let rel = run_engine(&dir, &["why", "relation", "child"]);
    let text = String::from_utf8_lossy(&rel.stdout);
    assert!(text.contains("relação espacial presente"), "{text}");
    assert!(text.contains("parent"), "{text}");

    let detached = run_engine(&dir, &["why", "detached", "receiver"]);
    let text = String::from_utf8_lossy(&detached.stdout);
    assert!(text.contains("sem relação espacial"), "{text}");

    let audio = run_engine(&dir, &["why", "no-sound", "hit"]);
    let text = String::from_utf8_lossy(&audio.stdout);
    assert!(text.contains("capacidade audio ausente"), "{text}");
    assert!(text.contains("volume 0"), "{text}");
    std::fs::remove_dir_all(&dir).ok();
}
