//! Fase 5: contexto (docs/exemplos/search), orçamento/paginação/delta e
//! map/status/resume/telemetria — sempre medindo tokens reais do CLI.

mod common;

use app::context_data::EXAMPLES;
use common::{project, run_engine, scratch, write};

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn output_text(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn docs_examples_search_are_derived_and_examples_are_executable() {
    let dir = scratch("docs");
    project(&dir, "");
    let docs = run_engine(&dir, &["docs"]);
    assert_eq!(docs.status.code(), Some(0));
    let text = String::from_utf8_lossy(&docs.stdout);
    assert!(text.contains("modules[") && text.contains("gfx"), "{text}");

    let detail = run_engine(&dir, &["docs", "gfx.spr"]);
    assert_eq!(detail.status.code(), Some(0));
    let text = String::from_utf8_lossy(&detail.stdout);
    assert!(text.contains("gfx.spr") && text.contains("signature"));
    assert!(tokens(&text) <= 200, "docs L1 cabe em ~300 tokens");

    let missing = run_engine(&dir, &["docs", "gfx.sprr"]);
    assert_eq!(missing.status.code(), Some(1));
    let err = String::from_utf8_lossy(&missing.stderr);
    assert!(err.contains("E141") && err.contains("gfx.spr"), "{err}");

    let list = run_engine(&dir, &["examples"]);
    assert_eq!(list.status.code(), Some(0));
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("movement"), "{list}");
    let example = run_engine(&dir, &["examples", "movement"]);
    let text = String::from_utf8_lossy(&example.stdout);
    assert!(text.contains("main.luau") && text.contains("expect"));
    assert_eq!(
        run_engine(&dir, &["examples", "nao_existe"]).status.code(),
        Some(1)
    );

    let intent = run_engine(&dir, &["search", "movement"]);
    assert_eq!(intent.status.code(), Some(0));
    let text = String::from_utf8_lossy(&intent.stdout);
    assert!(
        text.contains("results[") && text.contains("movement"),
        "{text}"
    );
    let shake = run_engine(&dir, &["search", "screen shake"]);
    assert!(String::from_utf8_lossy(&shake.stdout).contains("gfx.cam"));

    // Todo exemplo do catálogo roda com `engine test --expect` (CI).
    for ex in EXAMPLES {
        let example_dir = scratch(&format!("ex-{}", ex.topic));
        for (path, body) in ex.files {
            write(&example_dir, path, body);
        }
        let out = run_engine(&example_dir, &["test", "--expect", ex.expect]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "exemplo {} ({}) falhou: {}",
            ex.topic,
            ex.expect,
            output_text(&out)
        );
        std::fs::remove_dir_all(&example_dir).ok();
    }
    std::fs::remove_dir_all(&dir).ok();
}

fn many_entities(dir: &std::path::Path, count: usize) {
    let mut scene = String::from("schema = 1\n");
    for i in 0..count {
        scene.push_str(&format!(
            "[[entities]]\nkey = \"e{i}\"\ntags = [\"entity\"]\n[entities.components.transform]\nx = {i}\ny = {i}\n"
        ));
    }
    write(
        dir,
        "engine.toml",
        "name = \"budget\"\nscene = \"scenes/main.toml\"\n",
    );
    write(dir, "scenes/main.toml", &scene);
    write(
        dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    );
}

#[test]
fn budget_truncates_paginates_and_since_returns_only_deltas() {
    let dir = scratch("budget");
    many_entities(&dir, 25);
    let out = run_engine(&dir, &["state", "--budget", "80"]);
    assert_eq!(out.status.code(), Some(0));
    let text = output_text(&out);
    assert!(tokens(&text) <= 80, "orçamento respeitado: {text}");
    assert!(text.contains("truncated: true"), "{text}");
    assert!(text.contains("itens (--full ou --page 2)"), "{text}");

    let page2 = run_engine(&dir, &["state", "--budget", "80", "--page", "2"]);
    let text2 = output_text(&page2);
    assert!(tokens(&text2) <= 80);
    assert_ne!(text, text2, "página 2 avança o cursor");
    let full = run_engine(&dir, &["state", "--full"]);
    let full_text = output_text(&full);
    assert!(!full_text.contains("truncated: true"));
    assert!(tokens(&full_text) > 80);
    assert_eq!(
        run_engine(&dir, &["state", "--budget", "0"]).status.code(),
        Some(2)
    );

    // Delta state: baseline salva no estado normal; mudança vira `new`.
    let state_dir = scratch("delta-state");
    write(
        &state_dir,
        "engine.toml",
        "name = \"delta\"\nscene = \"scenes/main.toml\"\n",
    );
    write(
        &state_dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
    );
    write(
        &state_dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    assert_eq!(run_engine(&state_dir, &["state"]).status.code(), Some(0));
    let same = run_engine(&state_dir, &["state", "--since", "last"]);
    let same = String::from_utf8_lossy(&same.stdout);
    assert!(same.contains("changes[0]"), "sem mudanças: {same}");
    let scene_path = state_dir.join("scenes/main.toml");
    let mut scene = std::fs::read_to_string(&scene_path).unwrap();
    scene.push_str(
        "[[entities]]\nkey = \"extra\"\ntags = [\"extra\"]\n[entities.components.transform]\nx = 3\ny = 4\n",
    );
    std::fs::write(&scene_path, scene).unwrap();
    let changed = run_engine(&state_dir, &["state", "--since", "last"]);
    assert_eq!(changed.status.code(), Some(0));
    let text = String::from_utf8_lossy(&changed.stdout);
    assert!(text.contains("new") && text.contains("extra"), "{text}");
    assert!(!text.contains("player"), "inalterado fica fora: {text}");
    assert_eq!(
        run_engine(&state_dir, &["check", "--since", "last"])
            .status
            .code(),
        Some(1)
    );
    std::fs::remove_dir_all(&state_dir).ok();

    // Delta log: primeira chamada grava cursor; depois só eventos novos.
    let log_dir = scratch("delta-log");
    project(&log_dir, "");
    assert_eq!(
        run_engine(&log_dir, &["run", "--frames", "1", "--log"])
            .status
            .code(),
        Some(0)
    );
    let first = run_engine(&log_dir, &["log", "--since", "last"]);
    assert_eq!(first.status.code(), Some(0));
    let first_text = String::from_utf8_lossy(&first.stdout);
    assert!(first_text.contains("events[") && first_text.contains("run_started"));
    assert_eq!(
        run_engine(&log_dir, &["run", "--frames", "3", "--log"])
            .status
            .code(),
        Some(0)
    );
    let second = run_engine(&log_dir, &["log", "--since", "last"]);
    let second_text = String::from_utf8_lossy(&second.stdout);
    assert!(second_text.contains("run_started"), "{second_text}");
    assert!(
        second_text.lines().count() < first_text.lines().count() + 10,
        "delta não devolve a trilha antiga inteira"
    );
    assert!(second_text.contains("state_changed"));
    assert!(
        !second_text.contains("frames\\\":1"),
        "eventos antigos ficaram para trás"
    );
    std::fs::remove_dir_all(&log_dir).ok();
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn map_status_resume_and_optional_telemetry_track_the_session() {
    let dir = scratch("session-tools");
    write(
        &dir,
        "engine.toml",
        "name = \"sess\"\ntask = \"inimigos atiram\"\n",
    );
    write(
        &dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    );
    let map = run_engine(&dir, &["map"]);
    assert_eq!(map.status.code(), Some(0));
    let map_text = String::from_utf8_lossy(&map.stdout);
    assert!(map_text.contains("files[") && map_text.contains("main.luau"));
    assert!(map_text.contains("load update draw"), "{map_text}");
    assert!(
        tokens(&map_text) <= 300,
        "map ≤300 tokens: {}",
        tokens(&map_text)
    );

    let status0 = run_engine(&dir, &["status"]);
    let text0 = String::from_utf8_lossy(&status0.stdout);
    assert!(text0.starts_with("ciclo 0 |"), "{text0}");
    assert!(text0.contains("tarefa: inimigos atiram"), "{text0}");

    let check = run_engine(&dir, &["check"]);
    assert_eq!(check.status.code(), Some(0));
    let cycle = run_engine(&dir, &["cycle"]);
    assert_eq!(cycle.status.code(), Some(0));
    let status = run_engine(&dir, &["status"]);
    let text = String::from_utf8_lossy(&status.stdout);
    assert!(text.contains("ciclo 1 | check ok | 1/1 testes"), "{text}");
    assert_eq!(text.lines().count(), 1, "status é 1 linha: {text}");

    // Falha de teste: resume mostra falha aberta e arquivo alterado.
    write(&dir, "main.luau", "function update(dt) end\n");
    let failed = run_engine(&dir, &["cycle", "--expect", "tick==999 @frame 1"]);
    assert_eq!(failed.status.code(), Some(1));
    let status = run_engine(&dir, &["status"]);
    assert!(String::from_utf8_lossy(&status.stdout).contains("check fail"));
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() gfx.clear(0) end\n",
    );
    let resume = run_engine(&dir, &["resume"]);
    assert_eq!(resume.status.code(), Some(0));
    let text = String::from_utf8_lossy(&resume.stdout);
    assert!(text.contains("inimigos atiram"), "{text}");
    assert!(text.contains("cycles["), "{text}");
    assert!(text.contains("TEST") || text.contains("expected"), "{text}");
    assert!(text.contains("main.luau"), "{text}");
    assert!(
        tokens(&text) <= 400,
        "resume ≤400 tokens: {}",
        tokens(&text)
    );

    // Telemetria: desligada por padrão, on grava, export é determinístico.
    assert!(!dir.join("out/telemetry.jsonl").exists());
    let on = run_engine(&dir, &["telemetry", "on"]);
    assert_eq!(on.status.code(), Some(0));
    assert!(
        std::fs::read_to_string(dir.join("engine.toml"))
            .unwrap()
            .contains("enabled = true")
    );
    assert_eq!(run_engine(&dir, &["cycle"]).status.code(), Some(0));
    let export = run_engine(&dir, &["telemetry", "export"]);
    assert_eq!(export.status.code(), Some(0));
    let text = String::from_utf8_lossy(&export.stdout);
    assert!(text.contains("cycles[1]{task,cycles,ok,fail}"), "{text}");
    assert!(text.contains("\"inimigos atiram\",1,1,0"), "{text}");
    let export2 = run_engine(&dir, &["telemetry", "export"]);
    assert_eq!(export.stdout, export2.stdout, "export determinístico");
    assert_eq!(
        run_engine(&dir, &["telemetry", "off"]).status.code(),
        Some(0)
    );
    let before = std::fs::read_to_string(dir.join("out/telemetry.jsonl")).unwrap();
    assert_eq!(run_engine(&dir, &["cycle"]).status.code(), Some(0));
    let after = std::fs::read_to_string(dir.join("out/telemetry.jsonl")).unwrap();
    assert_eq!(before, after, "off não grava mais nada");
    assert_eq!(
        run_engine(&dir, &["telemetry", "bogus"]).status.code(),
        Some(1)
    );
    std::fs::remove_dir_all(&dir).ok();
}
