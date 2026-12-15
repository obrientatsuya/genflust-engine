//! Fase 5: Live View MVP (`engine live`, feed/feedback, temas, --calm) e
//! servidor MCP MVP (stdio JSON-RPC, ≤8 tools, resources/prompts, budget,
//! sessão persistente, plugin ativo, install).

mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{engine, project, run_engine, scratch, write};

fn setup_entities(dir: &std::path::Path, count: usize) {
    let mut scene = String::from("schema = 1\n");
    for i in 0..count {
        scene.push_str(&format!(
            "[[entities]]\nkey = \"e{i}\"\ntags = [\"entity\"]\n[entities.components.transform]\nx = {i}\ny = {i}\n"
        ));
    }
    write(
        dir,
        "engine.toml",
        "name = \"mcp\"\nscene = \"scenes/main.toml\"\n",
    );
    write(dir, "scenes/main.toml", &scene);
    write(
        dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    );
    write(dir, "llms.txt", "# L0 do projeto\nuse ent.each\n");
    write(dir, "AGENTS.md", "# AGENTS\nrode engine cycle\n");
    write(dir, "ART_TODO.md", "# Arte pendente\nplayer_idle\n");
}

#[test]
fn live_view_feeds_check_test_reload_and_respects_theme_and_calm() {
    let dir = scratch("live");
    project(&dir, "");
    let out = run_engine(
        &dir,
        &["live", "--frames", "1", "--calm", "--theme", "neon"],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    for needle in [
        "theme: neon",
        "calm: true",
        "check_ok",
        "test_pass",
        "feed[",
    ] {
        assert!(text.contains(needle), "faltou {needle}: {text}");
    }
    // Cores semânticas fixas: ok=11, error=8, change=10, new=12.
    assert!(text.contains(",ok,11,"), "{text}");

    // Tema customizado TOML e tema inválido/desconhecido.
    write(
        &dir,
        "theme.toml",
        "name = \"custom\"\nbg = 1\nframe = 14\nok = 11\nerror = 8\nchange = 10\nnew = 12\n",
    );
    let custom = run_engine(&dir, &["live", "--frames", "1", "--theme", "theme.toml"]);
    assert_eq!(custom.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&custom.stdout).contains("theme: custom"));
    let bad = run_engine(&dir, &["live", "--frames", "1", "--theme", "neon_bad"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("E145"));
    let misplaced = run_engine(&dir, &["check", "--calm"]);
    assert_eq!(misplaced.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&misplaced.stderr).contains("E145"));

    // Projeto quebrado vira check_fail no feed (vermelho), sem crashar.
    let broken = scratch("live-broken");
    project(&broken, "  local x = 0/0");
    let out = run_engine(&broken, &["live", "--frames", "1"]);
    assert_eq!(out.status.code(), Some(0), "live observa sem crashar");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("check_fail,error,8"), "{text}");
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&broken).ok();
}

fn run_mcp(dir: &std::path::Path, requests: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let mut child = Command::new(engine())
        .arg("mcp")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for request in requests {
            writeln!(stdin, "{request}").unwrap();
        }
        stdin.flush().unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "mcp falhou: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("resposta JSON-RPC"))
        .collect()
}

fn call(id: u64, name: &str, args: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": {"name": name, "arguments": args}
    })
}

#[test]
fn mcp_serves_workflows_resources_budget_and_persistent_session() {
    let dir = scratch("mcp-server");
    setup_entities(&dir, 20);
    write(
        &dir,
        "plugins/hello/plugin.toml",
        "schema = 1\nname = \"hello\"\nversion = \"1.0.0\"\napi = \"^0.1\"\nl0 = \"llms.txt\"\n\n[[tool]]\nname = \"hello.ping\"\ndescription = \"responde pong do plugin hello\"\ncategory = \"hello\"\nentry = \"tools/ping.luau\"\n",
    );
    write(
        &dir,
        "plugins/hello/init.luau",
        "scene.set(\"loaded\", true)\n",
    );
    write(&dir, "plugins/hello/llms.txt", "hello.ping() -> \"pong\"\n");
    write(&dir, "plugins/hello/tools/ping.luau", "return \"pong\"\n");
    let mut toml = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    toml.push_str("\n[plugins]\nenabled = [\"hello\"]\n");
    std::fs::write(dir.join("engine.toml"), toml).unwrap();

    let requests = vec![
        serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}),
        serde_json::json!({"jsonrpc":"2.0","id":3,"method":"resources/list","params":{}}),
        serde_json::json!({"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"plugin://hello/l0"}}),
        serde_json::json!({"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"engine://llms.txt"}}),
        serde_json::json!({"jsonrpc":"2.0","id":6,"method":"prompts/list","params":{}}),
        call(7, "eval", serde_json::json!({"code":"scene.set(\"x\", 5)"})),
        call(
            8,
            "eval",
            serde_json::json!({"code":"return scene.get(\"x\")"}),
        ),
        call(
            9,
            "observe",
            serde_json::json!({"view":"state","budget":50}),
        ),
        call(
            10,
            "observe",
            serde_json::json!({"view":"ascii","frames":1,"budget":500}),
        ),
        call(11, "cycle", serde_json::json!({"frames":3})),
        call(
            12,
            "docs",
            serde_json::json!({"mode":"docs","topic":"gfx.rect"}),
        ),
        call(13, "why", serde_json::json!({"question":"invisible e0"})),
        call(
            14,
            "snapshot",
            serde_json::json!({"action":"save","path":"out/mcp-snap.toml"}),
        ),
        call(
            15,
            "snapshot",
            serde_json::json!({"action":"restore","path":"out/mcp-snap.toml"}),
        ),
        call(16, "art_todo", serde_json::json!({})),
        call(17, "hello.ping", serde_json::json!({})),
        call(18, "eval", serde_json::json!({"code":"error(\"boom\")"})),
        serde_json::json!({"jsonrpc":"2.0","id":19,"method":"tools/call","params":{"name":"nope"}}),
    ];
    let responses = run_mcp(&dir, &requests);
    assert_eq!(
        responses.len(),
        requests.len() - 1,
        "notificação não responde"
    );
    let by_id = |id: u64| -> &serde_json::Value {
        responses
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("resposta {id} ausente"))
    };
    assert_eq!(by_id(1)["result"]["protocolVersion"], "2024-11-05");
    let tools = by_id(2)["result"]["tools"].as_array().unwrap();
    assert!(tools.len() <= mcp::MAX_TOOLS);
    assert_eq!(tools.len(), 8, "7 built-ins + tool do plugin ativo");
    assert!(tools.iter().any(|t| t["name"] == "hello.ping"));
    for tool in tools {
        assert!(tool["description"].as_str().unwrap().chars().count() < 100);
    }
    let observe = tools.iter().find(|t| t["name"] == "observe").unwrap();
    assert_eq!(observe["annotations"]["readOnlyHint"], true);
    let snapshot = tools.iter().find(|t| t["name"] == "snapshot").unwrap();
    assert_eq!(snapshot["annotations"]["destructiveHint"], true);

    let resources = by_id(3)["result"]["resources"].as_array().unwrap();
    let uris: Vec<&str> = resources
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    for expected in [
        "engine://llms.txt",
        "engine://AGENTS.md",
        "engine://api",
        "plugin://hello/l0",
    ] {
        assert!(
            uris.contains(&expected),
            "recurso {expected} ausente: {uris:?}"
        );
    }
    assert!(
        by_id(4)["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("pong")
    );
    assert!(
        by_id(5)["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("L0 do projeto")
    );
    let prompts = by_id(6)["result"]["prompts"].as_array().unwrap();
    assert_eq!(prompts.len(), 3);

    let text = |id: u64| -> String {
        by_id(id)["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string()
    };
    assert!(
        text(7).contains("nil") || text(7).contains("eval"),
        "{}",
        text(7)
    );
    assert!(text(8).contains("5"), "sessão persistente: {}", text(8));
    let state = text(9);
    assert!(state.contains("truncated: true"), "{state}");
    assert!(state.contains("cursor:"), "{state}");
    assert_eq!(by_id(9)["result"]["isError"], false);
    assert!(
        text(10).contains("view: ascii") || text(10).contains("ascii:"),
        "{}",
        text(10)
    );
    assert!(text(11).contains("cycle: ok"), "{}", text(11));
    assert!(text(12).contains("gfx.rect"), "{}", text(12));
    assert!(text(13).contains("cause"), "{}", text(13));
    assert!(dir.join("out/mcp-snap.toml").is_file());
    assert!(text(14).contains("save") && text(15).contains("restore"));
    assert!(
        text(16).contains("ART_TODO") || text(16).contains("player_idle"),
        "{}",
        text(16)
    );
    assert!(text(17).contains("pong"), "tool de plugin: {}", text(17));
    assert_eq!(by_id(18)["result"]["isError"], true);
    let err = by_id(18)["result"]["content"][0]["text"].as_str().unwrap();
    assert!(err.contains("E054") && err.contains("fix"), "{err}");
    assert!(by_id(19)["error"]["code"] == -32602);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn mcp_install_configures_agents_merges_and_validates() {
    let dir = scratch("mcp-install");
    project(&dir, "");
    write(
        &dir,
        ".mcp.json",
        "{\"mcpServers\":{\"other\":{\"command\":\"x\",\"args\":[]}}}",
    );
    let claude = run_engine(&dir, &["mcp", "install", "claude-code"]);
    assert_eq!(
        claude.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&claude.stderr)
    );
    let merged: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(".mcp.json")).unwrap()).unwrap();
    assert!(
        merged["mcpServers"]["other"].is_object(),
        "preserva outros servidores"
    );
    assert_eq!(merged["mcpServers"]["genflust"]["args"][0], "mcp");
    assert!(dir.join(".claude/skills/genflust/SKILL.md").is_file());
    assert!(dir.join("AGENTS.md").is_file());

    let cursor = run_engine(&dir, &["mcp", "install", "cursor"]);
    assert_eq!(cursor.status.code(), Some(0));
    assert!(dir.join(".cursor/mcp.json").is_file());
    assert!(dir.join(".cursor/rules/genflust.mdc").is_file());

    let codex = run_engine(&dir, &["mcp", "install", "codex"]);
    assert_eq!(codex.status.code(), Some(0));
    let config = std::fs::read_to_string(dir.join(".codex/config.toml")).unwrap();
    assert!(config.contains("[mcp_servers.genflust]") && config.contains("mcp"));

    let bad = run_engine(&dir, &["mcp", "install", "desconhecido"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("E144"));
    std::fs::remove_dir_all(&dir).ok();
}
