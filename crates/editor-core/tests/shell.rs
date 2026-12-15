//! ENG-07-01: workspace, documento PNG+TOML, shell/painéis e diagnóstico de
//! referência inválida sem abrir UI.

use std::path::{Path, PathBuf};

use editor_core::{
    Panel, ShellAction, ShellState, Workspace, diagnose_references, open_sprite,
    validate_sprite_name,
};
use gfx::Palette;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "genflust-editor-{}-{name}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, rel: &str, body: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

fn project(name: &str) -> PathBuf {
    let dir = scratch(name);
    write(
        &dir,
        "engine.toml",
        "name = \"ed\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.spr(\"hero\", 0, 0) end\n",
    );
    write(
        &dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"e\"\ntags = [\"e\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.sprite]\nasset = \"hero\"\n",
    );
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    gfx::write_indexed_png(
        2,
        2,
        &[1, 2, 7, 8],
        &Palette::default(),
        &dir.join("assets/hero.png"),
    )
    .unwrap();
    write(
        &dir,
        "assets/hero.toml",
        "frames = 4\nfps = 8\npivot = [8, 8]\nhitbox = [1, 2, 3, 4]\ntags = [\"hero\"]\n\n[[animation]]\nname = \"idle\"\nfrom = 0\nto = 3\nfps = 8\n",
    );
    write(&dir, "controllers/hero.luau", "local M = {}\nreturn M\n");
    write(&dir, "systems/combat.luau", "local M = {}\nreturn M\n");
    dir
}

#[test]
fn workspace_and_sprite_document_use_shared_png_toml_contract() {
    let root = project("open");
    let workspace = Workspace::scan(&root).unwrap();
    assert!(workspace.has_file("main.luau"));
    assert!(workspace.has_file("engine.toml"));
    assert!(workspace.has_file("assets/hero.png"));
    assert_eq!(workspace.sprites, vec!["hero"]);
    assert_eq!(workspace.scenes, vec!["main"]);
    assert_eq!(workspace.controllers, vec!["hero"]);
    assert_eq!(workspace.systems, vec!["combat"]);

    let doc = open_sprite(&root, "hero").unwrap();
    assert_eq!((doc.width, doc.height), (2, 2));
    assert_eq!(doc.pixels, vec![1, 2, 7, 8]);
    assert_eq!(doc.meta.frames, 4);
    assert_eq!(doc.meta.pivot, Some([8.0, 8.0]));
    assert_eq!(doc.meta.hitbox, Some([1.0, 2.0, 3.0, 4.0]));
    assert_eq!(doc.meta.animations[0].name, "idle");
    assert!(doc.has_sidecar());
    assert_eq!(doc.revision.len(), 16);
    let again = open_sprite(&root, "hero").unwrap();
    assert_eq!(doc.revision, again.revision);

    // Nome inválido e sidecar inválido são diagnósticos estruturados.
    assert_eq!(validate_sprite_name("Hero!").unwrap_err().code, "E151");
    write(
        &root,
        "assets/hero.toml",
        "frames = 4\n[[animation]]\nname = \"\"\n",
    );
    let err = open_sprite(&root, "hero").unwrap_err();
    assert_eq!(err.code, "E148");
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn missing_project_or_sprite_reference_is_diagnosed() {
    let root = project("missing");
    // `ghost` é citado no main.luau sem PNG: referência inválida/ausente.
    write(
        &root,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.spr(\"ghost\", 0, 0) end\n",
    );
    let err = open_sprite(&root, "ghost").unwrap_err();
    assert_eq!(err.code, "E151");
    assert!(err.msg.contains("referência inválida"), "{}", err.msg);
    assert!(err.msg.contains("main.luau"), "{}", err.msg);
    assert!(err.file.ends_with("assets/ghost.png"), "{}", err.file);

    let unreferenced = open_sprite(&root, "nobody").unwrap_err();
    assert_eq!(unreferenced.code, "E151");
    assert!(
        unreferenced.msg.contains("não encontrado"),
        "{}",
        unreferenced.msg
    );

    let bad_name = open_sprite(&root, "Bad Name").unwrap_err();
    assert_eq!(bad_name.code, "E151");
    assert!(bad_name.msg.contains("inválido"), "{}", bad_name.msg);

    let diags = diagnose_references(&root).unwrap();
    assert!(
        diags
            .iter()
            .any(|d| d.contains("placeholder sem arte: ghost"))
    );
    assert!(diags.iter().all(|d| !d.contains("hero")));

    let empty = scratch("empty");
    let err = open_sprite(&empty, "hero").unwrap_err();
    assert_eq!(err.code, "E151");
    assert!(err.msg.contains("engine.toml"));
    std::fs::remove_dir_all(&root).ok();
    std::fs::remove_dir_all(&empty).ok();
}

#[test]
fn shell_panels_and_command_actions_are_deterministic() {
    let root = project("shell");
    let mut shell = ShellState::open(&root, "hero").unwrap();
    assert_eq!(shell.panel, Panel::Asset);
    assert!(shell.title().contains("hero") && shell.title().contains("2x2"));
    assert!(shell.status.contains("asset aberto"));

    // Adiciona um segundo sprite e atualiza o painel workspace.
    gfx::write_indexed_png(
        1,
        1,
        &[7],
        &Palette::default(),
        &root.join("assets/coin.png"),
    )
    .unwrap();
    shell.apply(ShellAction::Refresh).unwrap();
    assert_eq!(shell.workspace.sprites, vec!["coin", "hero"]);
    assert!(shell.status.contains("atualizado"));

    shell.apply(ShellAction::ReloadAsset).unwrap();
    assert_eq!(shell.document.name, "hero");
    shell.apply(ShellAction::Check).unwrap();
    assert_eq!(shell.status, "check: ok");

    let err = shell.open_asset("missing_one").unwrap_err();
    assert_eq!(err.code, "E151");
    assert_eq!(
        shell.document.name, "hero",
        "erro não corrompe o documento atual"
    );
    assert_eq!(ShellAction::all().len(), 3);
    assert_eq!(ShellAction::Refresh.label(), "Atualizar workspace");
    std::fs::remove_dir_all(&root).ok();
}
