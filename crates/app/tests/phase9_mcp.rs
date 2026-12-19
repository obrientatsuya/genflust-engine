//! Phase 9 MCP completion (09-05): versioned resources, verifiable prompts,
//! plugin discovery/removal, complete annotations and schema-backed recipes.
mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{engine, scratch, write};
use serde_json::{Value, json};

fn setup_project(dir: &std::path::Path) {
    write(
        dir,
        "engine.toml",
        "name = \"p9mcp\"\nscene = \"scenes/main.toml\"\nfeatures = [\"live\"]\n\n[plugins]\nenabled = [\"hello\"]\n",
    );
    write(
        dir,
        "scenes/main.toml",
        "schema = 1\n[[entities]]\nkey = \"hero\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 1\ny = 2\n",
    );
    write(
        dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    );
    write(dir, "llms.txt", "# L0 do projeto\nuse ent.each\n");
    write(dir, "AGENTS.md", "# AGENTS\nrode engine cycle\n");
    write(
        dir,
        "plugins/hello/plugin.toml",
        "schema = 1\nname = \"hello\"\nversion = \"1.0.0\"\napi = \"^0.1\"\nl0 = \"llms.txt\"\n\n[[tool]]\nname = \"hello.ping\"\ndescription = \"responde pong do plugin hello\"\ncategory = \"hello\"\nentry = \"tools/ping.luau\"\n",
    );
    write(
        dir,
        "plugins/hello/init.luau",
        "scene.set(\"loaded\", true)\n",
    );
    write(dir, "plugins/hello/llms.txt", "hello.ping() -> \"pong\"\n");
    write(dir, "plugins/hello/tools/ping.luau", "return \"pong\"\n");
}

fn run_mcp(dir: &std::path::Path, requests: &[Value]) -> Vec<Value> {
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

fn call(id: u64, name: &str, args: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}})
}

fn text(response: &Value) -> String {
    response["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

#[test]
fn versioned_resources_prompts_annotations_and_plugin_discovery() {
    let dir = scratch("p9-mcp-resources");
    setup_project(&dir);
    let requests = vec![
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"agent_a"}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"resources/list","params":{}}),
        json!({"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"engine://api?version=0.1.0&caps=live,mcp"}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/list","params":{}}),
        json!({"jsonrpc":"2.0","id":5,"method":"prompts/list","params":{}}),
        json!({"jsonrpc":"2.0","id":6,"method":"prompts/get","params":{"name":"add-juice","arguments":{"effect":"hit flash"}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"prompts/get","params":{"name":"new-game","arguments":{"name":"demo","idea":"topdown"}}}),
        call(8, "hello.ping", json!({})),
    ];
    let responses = run_mcp(&dir, &requests);
    let by_id = |id: u64| responses.iter().find(|r| r["id"] == id).unwrap();
    let resources = by_id(2)["result"]["resources"].as_array().unwrap();
    let uris: Vec<&str> = resources.iter().filter_map(|r| r["uri"].as_str()).collect();
    assert!(
        uris.iter()
            .any(|u| u.starts_with("engine://llms.txt?version=0.1.0&caps="))
    );
    assert!(uris.iter().any(|u| u.starts_with("engine://api?version=")));
    assert!(
        uris.contains(&"plugin://hello/l0"),
        "legacy alias kept: {uris:?}"
    );
    assert!(
        uris.iter()
            .any(|u| u.starts_with("plugin://hello/l0?version=1.0.0&engine=")),
        "versioned plugin resource: {uris:?}"
    );
    let api = &by_id(3)["result"]["contents"][0]["text"];
    let api = api.as_str().unwrap();
    assert!(
        api.contains("version=0.1.0") && api.contains("caps="),
        "{api}"
    );
    assert!(api.contains("live") && api.contains("mcp"), "{api}");

    let tools = by_id(4)["result"]["tools"].as_array().unwrap();
    assert!(tools.len() <= mcp::MAX_TOOLS);
    for tool in tools {
        let ann = tool["annotations"].as_object().unwrap();
        for key in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(ann.get(key).is_some_and(Value::is_boolean), "{tool}");
        }
    }
    let eval = tools.iter().find(|t| t["name"] == "eval").unwrap();
    assert_eq!(eval["annotations"]["readOnlyHint"], false);
    assert_eq!(eval["annotations"]["destructiveHint"], true);
    let snapshot = tools.iter().find(|t| t["name"] == "snapshot").unwrap();
    assert_eq!(snapshot["annotations"]["readOnlyHint"], false);
    assert_eq!(snapshot["annotations"]["destructiveHint"], true);
    let plugin = tools.iter().find(|t| t["name"] == "hello.ping").unwrap();
    assert_eq!(plugin["annotations"]["category"], "hello");
    assert_eq!(plugin["annotations"]["readOnlyHint"], false);
    assert_eq!(plugin["annotations"]["destructiveHint"], true);
    assert!(text(by_id(8)).contains("pong"));

    assert_eq!(by_id(5)["result"]["prompts"].as_array().unwrap().len(), 3);
    let prompt_text = |id: u64| -> String {
        by_id(id)["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap_or("")
            .to_string()
    };
    let juice = prompt_text(6);
    assert!(
        juice.contains("features = [\"juice\"]") && juice.contains("engine cycle"),
        "{juice}"
    );
    assert!(juice.contains("vfx/<nome>.toml"));
    let new_game = prompt_text(7);
    assert!(new_game.contains("engine new demo") && new_game.contains("engine cycle"));
    let registry = schema::SchemaRegistry::builtin();
    let functions: Vec<String> = registry.functions.iter().map(|f| f.qualified()).collect();
    mcp::validate_prompt_contract(&functions).expect("recipes only reference schema functions");

    // Removing the plugin (or disabling it) drops tool/resource discovery and
    // execution on the next server session without leaving an orphan tool.
    let toml = std::fs::read_to_string(dir.join("engine.toml")).unwrap();
    std::fs::write(
        dir.join("engine.toml"),
        toml.replace("enabled = [\"hello\"]", "enabled = []"),
    )
    .unwrap();
    let after = run_mcp(
        &dir,
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}),
            json!({"jsonrpc":"2.0","id":2,"method":"resources/read","params":{"uri":"plugin://hello/l0"}}),
            call(3, "hello.ping", json!({})),
        ],
    );
    let list = after[0]["result"]["tools"].as_array().unwrap();
    assert!(!list.iter().any(|t| t["name"] == "hello.ping"));
    assert!(
        after[1].get("error").is_some(),
        "plugin resource gone: {:?}",
        after[1]
    );
    assert_eq!(
        after[2]["error"]["code"], -32602,
        "plugin tool no longer known"
    );
    std::fs::remove_dir_all(&dir).ok();
}
