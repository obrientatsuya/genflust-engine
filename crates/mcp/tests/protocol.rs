//! Contrato do MCP MVP: ≤8 tools com descrição curta, initialize, workflow
//! tools/call, resources (inclui plugin ativo), prompts, budget/truncated e
//! install determinístico para os agentes suportados.

use std::io::Cursor;

use api::EngineError;
use mcp::{
    McpBackend, PluginTool, SUPPORTED_AGENTS, handle_message, install_files, serve,
    validate_tool_descriptions,
};
use serde_json::{Value, json};

struct Fake {
    truncated: bool,
}

impl McpBackend for Fake {
    fn call_tool(&mut self, name: &str, args: &Value) -> Result<String, EngineError> {
        match name {
            "cycle" => Ok(if self.truncated {
                "cycle: ok\ntruncated: true\ncursor: 2\n".into()
            } else {
                "cycle: ok\n".into()
            }),
            "eval" => Ok(format!(
                "value: {}\n",
                args.get("code").unwrap_or(&json!(""))
            )),
            other => Err(EngineError::new(
                "E144",
                format!("tool {other}"),
                "use docs",
            )),
        }
    }

    fn read_resource(&mut self, uri: &str) -> Result<String, EngineError> {
        if uri == "plugin://hello/l0" {
            return Ok("hello.move(e) anda\n".into());
        }
        Ok(format!("# {uri}\n"))
    }

    fn plugin_tools(&self) -> Vec<PluginTool> {
        vec![PluginTool {
            name: "hello.move".into(),
            description: "move com o plugin hello".into(),
            category: "hello".into(),
        }]
    }

    fn plugin_resources(&self) -> Vec<(String, String, String)> {
        vec![(
            "plugin://hello/l0".into(),
            "hello".into(),
            "text/plain".into(),
        )]
    }
}

fn rpc(method: &str, params: Value) -> String {
    json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}).to_string()
}

#[test]
fn protocol_lists_bounded_tools_resources_prompts_and_calls_workflows() {
    let mut backend = Fake { truncated: false };
    assert!(validate_tool_descriptions(&backend.plugin_tools()));
    let init = handle_message(
        &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}).to_string(),
        &mut backend,
    )
    .unwrap();
    let init: Value = serde_json::from_str(&init).unwrap();
    assert_eq!(init["result"]["protocoVersion"], Value::Null); // sanity: campo abaixo
    assert_eq!(init["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(init["result"]["serverInfo"]["name"], "genflust-engine");

    let tools = handle_message(&rpc("tools/list", json!({})), &mut backend).unwrap();
    let tools: Value = serde_json::from_str(&tools).unwrap();
    let list = tools["result"]["tools"].as_array().unwrap();
    assert!(list.len() <= mcp::MAX_TOOLS);
    assert_eq!(list.len(), 8, "7 built-in + 1 plugin ativo");
    assert!(list.iter().any(|t| t["name"] == "cycle"));
    assert!(list.iter().any(|t| t["name"] == "hello.move"));
    for tool in list {
        assert!(tool["description"].as_str().unwrap().chars().count() < 100);
    }
    let call = handle_message(
        &rpc(
            "tools/call",
            json!({"name":"cycle","arguments":{"budget":500}}),
        ),
        &mut backend,
    )
    .unwrap();
    let call: Value = serde_json::from_str(&call).unwrap();
    assert_eq!(call["result"]["isError"], false);
    assert!(
        call["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("cycle: ok")
    );

    let resources = handle_message(&rpc("resources/list", json!({})), &mut backend).unwrap();
    let resources: Value = serde_json::from_str(&resources).unwrap();
    let uris: Vec<&str> = resources["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    assert!(uris.contains(&"engine://llms.txt"));
    assert!(uris.contains(&"engine://AGENTS.md"));
    assert!(uris.contains(&"engine://api"));
    assert!(uris.contains(&"plugin://hello/l0"));
    let read = handle_message(
        &rpc("resources/read", json!({"uri":"plugin://hello/l0"})),
        &mut backend,
    )
    .unwrap();
    assert!(read.contains("hello.move"));

    let prompts = handle_message(&rpc("prompts/list", json!({})), &mut backend).unwrap();
    let prompts: Value = serde_json::from_str(&prompts).unwrap();
    let names: Vec<&str> = prompts["result"]["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["new-game", "fix-failing-test", "add-juice"]);
    let get = handle_message(
        &rpc(
            "prompts/get",
            json!({"name":"fix-failing-test","arguments":{"test":"bomb"}}),
        ),
        &mut backend,
    )
    .unwrap();
    assert!(get.contains("bomb"));

    // Notificação não responde; método desconhecido devolve erro JSON-RPC.
    let notify = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    assert!(handle_message(&notify.to_string(), &mut backend).is_none());
    let unknown = handle_message(&rpc("nope/method", json!({})), &mut backend).unwrap();
    assert!(unknown.contains("-32601"));
    // Tool desconhecida e erro de tool.
    let bad = handle_message(
        &rpc("tools/call", json!({"name":"nope","arguments":{}})),
        &mut backend,
    )
    .unwrap();
    assert!(bad.contains("-32602"));
}

#[test]
fn stdio_serve_is_line_json_and_install_is_deterministic() {
    let mut backend = Fake { truncated: true };
    let input = format!(
        "{}\n{}\n",
        rpc("initialize", json!({})),
        rpc(
            "tools/call",
            json!({"name":"cycle","arguments":{"budget":10}})
        )
    );
    let mut out = Vec::new();
    serve(&mut backend, Cursor::new(input), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[1].contains("truncated: true"));
    assert!(lines[1].contains("cursor: 2"));

    for agent in SUPPORTED_AGENTS {
        let a = install_files(agent).unwrap();
        let b = install_files(agent).unwrap();
        assert_eq!(a, b);
        assert!(
            a.iter()
                .any(|(path, _)| path.contains("mcp") || path.contains("config"))
        );
        assert!(a.iter().any(|(_, body)| body.contains("engine")));
    }
    assert_eq!(install_files("desconhecido").unwrap_err().code, "E144");
}

#[test]
fn stdio_serve_rejects_overlong_line_and_keeps_serving() {
    let mut backend = Fake { truncated: false };
    let mut input = vec![b'x'; mcp::MAX_LINE_BYTES + 8];
    input.push(b'\n');
    input.extend_from_slice(rpc("ping", json!({})).as_bytes());
    input.push(b'\n');
    let mut out = Vec::new();
    serve(&mut backend, Cursor::new(input), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(
        lines[0].contains("limite"),
        "linha gigante deve virar erro de limite, veio: {}",
        lines[0]
    );
    assert!(lines[1].contains("\"result\""), "{}", lines[1]);
}
