//! Phase 9 MCP server filters, sandbox containment, pagination/artifacts,
//! typed workflows and per-consumer budgets/delta baselines/identities.
mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{engine, scratch, write};
use serde_json::{Value, json};

fn setup_project(dir: &std::path::Path) {
    let mut scene = String::from("schema = 1\n");
    for i in 0..10 {
        scene.push_str(&format!(
            "[[entities]]\nkey = \"e{i}\"\ntags = [\"unit\"]\n[entities.components.transform]\nx = {i}\ny = {i}\n"
        ));
    }
    write(
        dir,
        "engine.toml",
        "name = \"p9mcp\"\nscene = \"scenes/main.toml\"\nfeatures = [\"live\"]\n",
    );
    write(dir, "scenes/main.toml", &scene);
    write(
        dir,
        "main.luau",
        "--!strict\nfunction load() end\nfunction update(dt: number) end\nfunction draw() gfx.clear(0) end\n",
    );
    write(dir, "llms.txt", "# L0 do projeto\nuse ent.each\n");
    write(dir, "AGENTS.md", "# AGENTS\nrode engine cycle\n");
    write(dir, "TASK.md", "# Phase 9 MCP task\n");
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
fn filters_sandbox_pagination_artifacts_and_workflows() {
    let dir = scratch("p9-mcp-server");
    setup_project(&dir);
    let requests = vec![
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"agent_a"}}}),
        call(2, "eval", json!({"code":"scene.set(\"probe\", 7)"})),
        call(
            3,
            "observe",
            json!({"view":"state","filter":"name:../secret"}),
        ),
        call(4, "eval", json!({"code":"return scene.get(\"probe\")"})),
        call(5, "eval", json!({"code":"io.open(\"/etc/passwd\")"})),
        call(6, "eval", json!({"code":"return 1+1"})),
        call(
            7,
            "observe",
            json!({"view":"state","filter":"tag:unit","budget":30}),
        ),
        call(
            8,
            "observe",
            json!({"view":"state","filter":"tag:unit","budget":30,"cursor":2}),
        ),
        call(
            9,
            "observe",
            json!({"view":"screenshot","frames":1,"budget":500}),
        ),
        call(
            10,
            "observe",
            json!({"view":"filmstrip","frames":"0,1","budget":500}),
        ),
        call(
            11,
            "cycle",
            json!({"budget":800,"steps":[
                {"op":"observe","view":"state","filter":"tag:unit"},
                {"op":"eval","code":"return 42"},
                {"op":"test","frames":1}
            ]}),
        ),
        call(
            12,
            "cycle",
            json!({"budget":800,"steps":[
                {"op":"eval","code":"error(\"boom\")"},
                {"op":"observe","view":"state","filter":"tag:unit"}
            ]}),
        ),
        call(
            13,
            "cycle",
            json!({"budget":800,"cancel":true,"steps":[{"op":"observe"}]}),
        ),
        call(14, "cycle", json!({"budget":800,"steps":[{"op":"nope"}]})),
    ];
    let responses = run_mcp(&dir, &requests);
    let by_id = |id: u64| responses.iter().find(|r| r["id"] == id).unwrap();
    assert_eq!(by_id(2)["result"]["isError"], false, "{}", text(by_id(2)));
    let hostile = by_id(3);
    assert_eq!(hostile["result"]["isError"], true, "{}", text(hostile));
    assert!(text(hostile).contains("E106"), "{}", text(hostile));
    let probe = text(by_id(4));
    assert_eq!(by_id(4)["result"]["isError"], false, "{probe}");
    assert!(
        probe.contains('7'),
        "read filter must not touch state: {probe}"
    );
    let sandbox = by_id(5);
    assert_eq!(sandbox["result"]["isError"], true, "{}", text(sandbox));
    assert!(!text(sandbox).contains("root:"));
    assert!(text(by_id(6)).contains('2'), "{}", text(by_id(6)));

    let page1 = text(by_id(7));
    assert!(
        page1.contains("truncated: true") && page1.contains("cursor:"),
        "{page1}"
    );
    let page2 = text(by_id(8));
    assert_eq!(by_id(8)["result"]["isError"], false, "{page2}");
    assert_ne!(page1, page2, "cursor changes page");
    let shot = text(by_id(9));
    for needle in ["artifact: out/mcp-shot.png", "mime: image/png", "cursor:"] {
        assert!(
            shot.contains(needle),
            "screenshot metadata ausente {needle}: {shot}"
        );
    }
    let film = text(by_id(10));
    for needle in [
        "artifact: out/mcp-filmstrip.png",
        "mosaic: true",
        "records: 2",
        "cursor:",
    ] {
        assert!(
            film.contains(needle),
            "filmstrip metadata ausente {needle}: {film}"
        );
    }

    let workflow = text(by_id(11));
    assert_eq!(by_id(11)["result"]["isError"], false, "{workflow}");
    assert!(
        workflow.contains("cancelled: false") || workflow.contains("cancelled:false"),
        "{workflow}"
    );
    assert!(workflow.contains("steps[3]"), "{workflow}");
    assert!(workflow.contains("42"), "{workflow}");
    let failed = text(by_id(12));
    assert!(failed.contains("steps[1]"), "{failed}");
    assert!(failed.contains("E054"), "{failed}");
    let cancelled = text(by_id(13));
    assert!(
        cancelled.contains("cancelled: true") || cancelled.contains("cancelled:true"),
        "{cancelled}"
    );
    assert!(cancelled.contains("E164"), "{cancelled}");
    assert_eq!(by_id(14)["result"]["isError"], true);
    assert!(text(by_id(14)).contains("E144"), "{}", text(by_id(14)));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn per_client_budget_delta_baseline_and_session_identity_are_isolated() {
    let dir = scratch("p9-mcp-clients");
    setup_project(&dir);
    let a = run_mcp(
        &dir,
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"agent_a"}}}),
            call(2, "observe", json!({"view":"state","since":"last"})),
            call(3, "observe", json!({"view":"state","since":"last"})),
            call(4, "observe", json!({"view":"state","budget":25})),
            call(5, "observe", json!({"view":"state"})),
        ],
    );
    let first = text(&a[1]);
    let second = text(&a[2]);
    assert!(first.contains("new"), "{first}");
    assert_ne!(first, second, "second delta has no changes");
    assert!(second.contains("state[0]"), "empty delta table: {second}");
    assert!(text(&a[3]).contains("truncated: true"), "{}", text(&a[3]));
    assert!(
        text(&a[4]).contains("truncated: true"),
        "client budget baseline persists across calls: {}",
        text(&a[4])
    );
    let a_session = std::fs::read_to_string(dir.join("out/mcp/agent_a/session.json")).unwrap();
    assert!(a_session.contains("agent_a") && a_session.contains("Phase 9 MCP task"));

    let b = run_mcp(
        &dir,
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"agent_b"}}}),
            call(2, "observe", json!({"view":"state","since":"last"})),
            call(3, "observe", json!({"view":"state","since":"last"})),
            call(4, "observe", json!({"view":"state","budget":500})),
        ],
    );
    let b_first = text(&b[1]);
    let b_second = text(&b[2]);
    assert!(
        b_first.contains("new"),
        "fresh baseline for agent_b: {b_first}"
    );
    assert!(
        b_first.contains("e0") || b_first.contains("e9"),
        "{b_first}"
    );
    assert_ne!(b_first, b_second);
    assert!(
        !text(&b[3]).contains("truncated: true"),
        "agent_b keeps its own budget"
    );
    let b_session = std::fs::read_to_string(dir.join("out/mcp/agent_b/session.json")).unwrap();
    assert!(b_session.contains("agent_b"));
    assert!(dir.join("out/mcp/agent_a/state_").exists() || dir.join("out/mcp/agent_a").is_dir());
    assert!(dir.join("out/mcp/agent_b").is_dir());
    let a_after = std::fs::read_to_string(dir.join("out/mcp/agent_a/session.json")).unwrap();
    assert!(
        a_after.contains("agent_a"),
        "agent_b never overwrites agent_a identity"
    );
    std::fs::remove_dir_all(&dir).ok();
}
