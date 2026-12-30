//! Fase 4: host de plugins Luau — manifest, dependências versionadas,
//! permissão fs, falha opcional/obrigatória e CLI add/rm/list/info.

mod common;

use app::Project;
use common::{project, run_engine, scratch, write};

fn manifest(name: &str, extra: &str) -> String {
    format!("schema = 1\nname = \"{name}\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n{extra}")
}

#[test]
fn plugin_loads_in_sandbox_and_mediates_fs_permission() {
    let dir = scratch("plugin-load");
    write(
        &dir,
        "engine.toml",
        "name = \"p\"\n[plugins]\nenabled = [\"hello\"]\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    write(&dir, "plugins/hello/plugin.toml", &manifest("hello", ""));
    write(
        &dir,
        "plugins/hello/init.luau",
        "scene.set(\"plugin_loaded\", \"yes\")\n",
    );
    let p = Project::build(&dir, 42).unwrap();
    assert_eq!(p.loaded_plugins(), ["hello"]);
    let world = p.world.lock().unwrap();
    assert_eq!(
        world.session_get("plugin_loaded").and_then(|v| v.as_str()),
        Some("yes")
    );
    drop(world);

    // fs = none nega project.read; fs = project permite dentro da raiz.
    write(
        &dir,
        "engine.toml",
        "name = \"p\"\n[plugins]\nenabled = [\"hello\", \"reader\"]\n",
    );
    write(
        &dir,
        "plugins/hello/init.luau",
        "local t = project.read(\"engine.toml\")\nscene.set(\"leaked\", #t)\n",
    );
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(err.code, "E092");
    assert!(
        err.msg.contains("fs = none") || err.msg.contains("permissão"),
        "{}",
        err.msg
    );

    write(
        &dir,
        "plugins/reader/plugin.toml",
        &manifest("reader", "[permissions]\nfs = \"project\"\n"),
    );
    write(
        &dir,
        "plugins/reader/init.luau",
        "local t = project.read(\"engine.toml\")\nscene.set(\"read_ok\", #t > 0)\n",
    );
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(err.code, "E092"); // hello ainda falha (fs none)
    write(
        &dir,
        "engine.toml",
        "name = \"p\"\n[plugins]\nenabled = [\"reader\"]\n",
    );
    let p = Project::build(&dir, 42).unwrap();
    assert_eq!(p.loaded_plugins(), ["reader"]);
    assert_eq!(
        p.world
            .lock()
            .unwrap()
            .session_get("read_ok")
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    // Path escape é rejeitado mesmo com fs = project.
    write(
        &dir,
        "plugins/reader/init.luau",
        "local t = project.read(\"../outside.txt\")\n",
    );
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(err.code, "E092");
    assert!(
        err.msg.contains("E023") || err.msg.contains("fora do projeto"),
        "{}",
        err.msg
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn plugin_optional_failure_disables_but_mandatory_pauses() {
    let dir = scratch("plugin-opt");
    project(&dir, "");
    write(
        &dir,
        "plugins/opt/plugin.toml",
        &manifest("opt", "optional = true\n"),
    );
    write(&dir, "plugins/opt/init.luau", "error('falha opcional')\n");
    write(
        &dir,
        "engine.toml",
        "name = \"p4\"\n[plugins]\nenabled = [\"opt\"]\n",
    );
    let p = Project::build(&dir, 42).unwrap();
    assert!(p.loaded_plugins().is_empty());
    assert_eq!(p.disabled_plugins().len(), 1);
    assert!(p.disabled_plugins()[0].1.contains("falha opcional"));

    write(
        &dir,
        "plugins/opt/plugin.toml",
        &manifest("opt", "optional = false\n"),
    );
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(err.code, "E092");
    assert!(err.msg.contains("opt"));
    // Manifest inválido opcional em check ainda é diagnosticado.
    write(
        &dir,
        "plugins/opt/plugin.toml",
        "schema = 1\nname = \"opt\"\nversion = \"bad\"\napi = \"^0.1\"\n",
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E091"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn plugin_dependencies_resolve_versions_and_diagnose_cycles() {
    let dir = scratch("plugin-deps");
    write(
        &dir,
        "engine.toml",
        "name = \"p\"\n[plugins]\nenabled = [\"a\"]\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    write(
        &dir,
        "plugins/a/plugin.toml",
        &manifest("a", "requires = [\"b\"]\n"),
    );
    write(
        &dir,
        "plugins/a/init.luau",
        "scene.set(\"order\", (scene.get(\"order\") or \"\") .. \"a\")\n",
    );
    // Dependência ausente.
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E094"));
    write(&dir, "plugins/b/plugin.toml", &manifest("b", ""));
    write(
        &dir,
        "plugins/b/init.luau",
        "scene.set(\"order\", (scene.get(\"order\") or \"\") .. \"b\")\n",
    );
    let p = Project::build(&dir, 42).unwrap();
    assert_eq!(p.loaded_plugins(), ["b", "a"], "ordem topológica estável");
    assert_eq!(
        p.world
            .lock()
            .unwrap()
            .session_get("order")
            .and_then(|v| v.as_str()),
        Some("ba")
    );
    // Ciclo.
    write(
        &dir,
        "plugins/b/plugin.toml",
        &manifest("b", "requires = [\"a\"]\n"),
    );
    let out = run_engine(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("E095"));
    // Versão de API incompatível.
    write(
        &dir,
        "plugins/b/plugin.toml",
        &manifest("b", "requires = [\"a\"]\nrequires = []\n"),
    );
    write(
        &dir,
        "plugins/b/plugin.toml",
        "schema = 1\nname = \"b\"\nversion = \"1.0.0\"\napi = \"^9.0\"\n",
    );
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(err.code, "E096");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn plugin_cli_add_rm_list_info() {
    let dir = scratch("plugin-cli");
    project(&dir, "");
    write(
        &dir,
        "plugins/hello/plugin.toml",
        &manifest("hello", "l0 = \"llms.txt\"\n"),
    );
    write(&dir, "plugins/hello/init.luau", "scene.set(\"ok\", true)\n");
    write(&dir, "plugins/hello/llms.txt", "hello plugin\n");
    let list = run_engine(&dir, &["plugin", "list"]);
    assert_eq!(list.status.code(), Some(0));
    let text = String::from_utf8_lossy(&list.stdout);
    assert!(text.contains("hello"), "{text}");
    assert!(text.contains("false"), "{text}");
    let info = run_engine(&dir, &["plugin", "info", "hello"]);
    assert_eq!(info.status.code(), Some(0));
    let text = String::from_utf8_lossy(&info.stdout);
    assert!(text.contains("hello") && text.contains("1.0.0") && text.contains("^0.1"));
    let add = run_engine(&dir, &["plugin", "add", "hello"]);
    assert_eq!(
        add.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );
    let toml = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    assert!(toml.contains("hello"));
    assert!(String::from_utf8_lossy(&run_engine(&dir, &["check"]).stdout).contains("check: ok"));
    let rm = run_engine(&dir, &["plugin", "rm", "hello"]);
    assert_eq!(rm.status.code(), Some(0));
    let rm_again = run_engine(&dir, &["plugin", "rm", "hello"]);
    assert_eq!(rm_again.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&rm_again.stderr).contains("E097"));
    let missing = run_engine(&dir, &["plugin", "add", "nope"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("E094"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn plugin_binding_error_keeps_structured_code() {
    let dir = scratch("plugin-bind-code");
    write(
        &dir,
        "engine.toml",
        "name = \"pc\"\n[plugins]\nenabled = [\"bad\"]\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    write(&dir, "plugins/bad/plugin.toml", &manifest("bad", ""));
    // 0/0 vira NaN e `ent.new` rejeita na borda com E020 (Shared::fail).
    write(&dir, "plugins/bad/init.luau", "ent.new(\"a\", 0/0)\n");
    let err = Project::build(&dir, 42).err().unwrap();
    assert_eq!(
        err.code, "E020",
        "plugin deve preservar o code do binding: {}",
        err.msg
    );
    std::fs::remove_dir_all(&dir).ok();
}
