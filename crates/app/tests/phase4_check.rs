//! Fase 4: check completo + lints + schema/contratos + sugestões.

mod common;

use common::{project, run_engine, scratch, write};

#[test]
fn check_catches_agent_lints_with_fix() {
    let dir = scratch("lints");
    write(&dir, "engine.toml", "name = \"lints\"\n");
    write(
        &dir,
        "main.luau",
        r#"--!strict
score = 1
function update()
  local t = { 1 }
  local x = 0/0
end
function draw()
  local u = { 2 }
end
"#,
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    for code in ["E060", "E061", "E062", "E063", "E064"] {
        assert!(err.contains(code), "faltou {code}: {err}");
    }
    assert!(err.contains("fix"), "tabela de erros inclui fix: {err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_validates_data_graph_and_suggests_names() {
    let dir = scratch("graph");
    write(&dir, "engine.toml", "name = \"graph\"\n");
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    );
    write(&dir, "controllers/player.luau", "local M = {}\nreturn M\n");
    write(
        &dir,
        "scenes/good.toml",
        "schema = 1\n[[entities]]\nkey = \"p\"\npreset = \"player\"\n",
    );
    write(
        &dir,
        "scenes/bad_preset.toml",
        "schema = 1\n[[entities]]\nkey = \"p\"\npreset = \"playr\"\n",
    );
    write(
        &dir,
        "scenes/bad_controller.toml",
        "schema = 1\n[[entities]]\nkey = \"p\"\npreset = \"empty\"\n[entities.controller]\nmodule = \"plyer\"\n",
    );
    write(
        &dir,
        "scenes/bad_component.toml",
        "schema = 1\n[[entities]]\nkey = \"p\"\n[entities.components.transform]\nx = 1\ny = 1\n[entities.components.spritee]\nasset = \"x\"\n",
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E033"), "preset desconhecido: {err}");
    assert!(err.contains("player"), "did you mean player: {err}");
    assert!(err.contains("E035"), "controller ausente: {err}");
    assert!(!err.contains("banana"));
    assert!(err.contains("plyer"), "nome do controller: {err}");
    assert!(err.contains("E031"), "componente desconhecido: {err}");
    assert!(err.contains("sprite"), "sugestão de componente: {err}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_validates_invariants_and_plugins() {
    let dir = scratch("graph2");
    project(&dir, "");
    write(
        &dir,
        "invariants.toml",
        "[[invariant]]\nexpr = \"os.execute('x')\"\n",
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E124"));
    write(
        &dir,
        "invariants.toml",
        "[[invariant]]\nexpr = \"count.player == 1\"\n",
    );
    write(
        &dir,
        "plugins/bad/plugin.toml",
        "schema = 1\nname = \"bad\"\nversion = \"1.0.0\"\n",
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("E090") || err.contains("E091"),
        "plugin inválido: {err}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn api_emits_deterministic_contracts_from_single_schema() {
    let dir = scratch("api");
    let d1 = dir.join("a.d.luau");
    let d2 = dir.join("b.d.luau");
    for target in [&d1, &d2] {
        let out = run_engine(
            &dir,
            &["api", "--emit", "d.luau", "--out", target.to_str().unwrap()],
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let a = std::fs::read_to_string(&d1).unwrap();
    let b = std::fs::read_to_string(&d2).unwrap();
    assert_eq!(a, b, "geração determinística");
    assert!(a.contains("declare gfx: {"));
    assert!(a.contains(
        "spr: (name: string, x: number, y: number, flipx: boolean?, flipy: boolean?) -> ()"
    ));
    assert!(a.contains("declare function rnd(n: number): number"));

    let editor = run_engine(&dir, &["api", "--emit", "editor"]);
    assert_eq!(editor.status.code(), Some(0));
    let editor = String::from_utf8_lossy(&editor.stdout);
    assert!(editor.contains("requires = [\"transform\"]"));
    assert!(editor.contains("velocity"));
    let docs = run_engine(&dir, &["api", "--emit", "docs"]);
    assert!(String::from_utf8_lossy(&docs.stdout).contains("gfx.spr"));

    let api = run_engine(&dir, &["api"]);
    assert_eq!(api.status.code(), Some(0));
    let text = String::from_utf8_lossy(&api.stdout);
    assert!(text.contains("functions["));
    assert!(text.contains("components["));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn new_generates_types_and_clean_project_cycles() {
    let dir = scratch("new");
    let out = run_engine(&dir, &["new", "demo"]);
    assert_eq!(out.status.code(), Some(0));
    let d = std::fs::read_to_string(dir.join("demo/types/engine.d.luau")).unwrap();
    assert!(d.contains("declare ent: {"));
    let check = run_engine(&dir.join("demo"), &["check"]);
    assert_eq!(
        check.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let cycle = run_engine(&dir.join("demo"), &["cycle"]);
    assert_eq!(
        cycle.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&cycle.stderr)
    );
    assert!(String::from_utf8_lossy(&cycle.stdout).contains("cycle: ok"));
    std::fs::remove_dir_all(&dir).ok();
}
