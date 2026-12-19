//! Phase 5 completion: Luau LSP/types sync, reversible MCP install, Backlog/
//! kanban adapter and reproducible agent benchmark.
mod common;

use common::{project, run_engine, scratch, write};

fn output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn lsp_types_sync_detects_drift_and_projects_plugin_types() {
    let base = scratch("p5-lsp");
    let new = run_engine(&base, &["new", "demo"]);
    assert_eq!(new.status.code(), Some(0), "{}", output(&new));
    let dir = base.join("demo");
    for file in [
        ".luaurc",
        "luau-lsp.json",
        ".vscode/settings.json",
        "types/engine.d.luau",
    ] {
        assert!(dir.join(file).is_file(), "missing {file}");
    }
    let luaurc = std::fs::read_to_string(dir.join(".luaurc")).unwrap();
    assert!(luaurc.contains("\"languageMode\":\"strict\""), "{luaurc}");
    assert!(luaurc.contains("\"nav\""), "globals from schema: {luaurc}");
    let lsp = std::fs::read_to_string(dir.join("luau-lsp.json")).unwrap();
    assert!(lsp.contains("types/engine.d.luau"), "{lsp}");
    let vscode = std::fs::read_to_string(dir.join(".vscode/settings.json")).unwrap();
    assert!(
        vscode.contains("luau-lsp.types.definitionFiles"),
        "{vscode}"
    );
    assert_eq!(run_engine(&dir, &["check"]).status.code(), Some(0));

    // Drift between schema and checked-in .d.luau fails check with E053.
    let types = dir.join("types/engine.d.luau");
    let original = std::fs::read_to_string(&types).unwrap();
    std::fs::write(&types, format!("{original}-- drift\n")).unwrap();
    let drift = run_engine(&dir, &["check"]);
    assert_eq!(drift.status.code(), Some(1), "{}", output(&drift));
    let err = output(&drift);
    assert!(
        err.contains("E053") && err.contains("engine api --emit d.luau"),
        "{err}"
    );
    let regen = run_engine(
        &dir,
        &["api", "--emit", "d.luau", "--out", "types/engine.d.luau"],
    );
    assert_eq!(regen.status.code(), Some(0), "{}", output(&regen));
    assert_eq!(run_engine(&dir, &["check"]).status.code(), Some(0));

    // Plugin contracts are projected into types/plugins and the LSP config.
    write(
        &dir,
        "plugins/hello/plugin.toml",
        "schema = 1\nname = \"hello\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n",
    );
    write(
        &dir,
        "plugins/hello/init.luau",
        "scene.set(\"hello\", \"yes\")\n",
    );
    write(
        &dir,
        "plugins/hello/types.d.luau",
        "--!strict\ndeclare hello: { ping: () -> string }\n",
    );
    let add = run_engine(&dir, &["plugin", "add", "hello"]);
    assert_eq!(add.status.code(), Some(0), "{}", output(&add));
    assert!(dir.join("types/plugins/hello.d.luau").is_file());
    let lsp = std::fs::read_to_string(dir.join("luau-lsp.json")).unwrap();
    assert!(lsp.contains("types/plugins/hello.d.luau"), "{lsp}");
    let vscode = std::fs::read_to_string(dir.join(".vscode/settings.json")).unwrap();
    assert!(vscode.contains("types/plugins/hello.d.luau"), "{vscode}");
    // Plugin type change requires re-sync; check reports E053.
    write(
        &dir,
        "plugins/hello/types.d.luau",
        "--!strict\ndeclare hello: { ping: () -> string, pong: () -> string }\n",
    );
    let drift = run_engine(&dir, &["check"]);
    assert!(output(&drift).contains("E053"), "{}", output(&drift));
    assert_eq!(
        run_engine(&dir, &["plugin", "add", "hello"]).status.code(),
        Some(0)
    );
    assert_eq!(run_engine(&dir, &["check"]).status.code(), Some(0));

    // Removing the plugin drops the projection and definition entry.
    assert_eq!(
        run_engine(&dir, &["plugin", "rm", "hello"]).status.code(),
        Some(0)
    );
    assert!(!dir.join("types/plugins/hello.d.luau").exists());
    let lsp = std::fs::read_to_string(dir.join("luau-lsp.json")).unwrap();
    assert!(!lsp.contains("types/plugins/hello.d.luau"), "{lsp}");
    assert_eq!(run_engine(&dir, &["check"]).status.code(), Some(0));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn mcp_uninstall_preserves_user_servers_rules_and_modified_files() {
    let dir = scratch("p5-mcp-uninstall");
    project(&dir, "");
    write(
        &dir,
        ".mcp.json",
        "{\"mcpServers\":{\"other\":{\"command\":\"x\",\"args\":[]}}}",
    );
    write(
        &dir,
        ".codex/config.toml",
        "[mcp_servers.other]\ncommand = \"x\"\nargs = []\n",
    );
    write(
        &dir,
        "plugins/hello/plugin.toml",
        "schema = 1\nname = \"hello\"\nversion = \"1.0.0\"\napi = \"^0.1\"\n",
    );
    write(
        &dir,
        "plugins/hello/init.luau",
        "scene.set(\"hello\", \"yes\")\n",
    );
    assert_eq!(
        run_engine(&dir, &["mcp", "install", "claude-code"])
            .status
            .code(),
        Some(0)
    );
    assert_eq!(
        run_engine(&dir, &["mcp", "install", "cursor"])
            .status
            .code(),
        Some(0)
    );
    assert_eq!(
        run_engine(&dir, &["mcp", "install", "codex"]).status.code(),
        Some(0)
    );
    let codex = std::fs::read_to_string(dir.join(".codex/config.toml")).unwrap();
    assert!(
        codex.contains("[mcp_servers.other]") && codex.contains("[mcp_servers.genflust]"),
        "{codex}"
    );

    // User customization must survive uninstall untouched.
    std::fs::write(dir.join("AGENTS.md"), "# custom agents\n").unwrap();
    std::fs::write(
        dir.join(".cursor/rules/genflust.mdc"),
        "custom cursor rule\n",
    )
    .unwrap();
    for agent in ["claude-code", "cursor", "codex"] {
        let out = run_engine(&dir, &["mcp", "uninstall", agent]);
        assert_eq!(out.status.code(), Some(0), "{}", output(&out));
        assert!(
            output(&out).contains("mcp: uninstalled"),
            "{}",
            output(&out)
        );
    }
    let claude: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(".mcp.json")).unwrap()).unwrap();
    assert!(claude["mcpServers"]["other"].is_object());
    assert!(claude["mcpServers"].get("genflust").is_none());
    let cursor: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(".cursor/mcp.json")).unwrap())
            .unwrap();
    assert!(cursor["mcpServers"].get("genflust").is_none());
    let codex = std::fs::read_to_string(dir.join(".codex/config.toml")).unwrap();
    assert!(codex.contains("[mcp_servers.other]"));
    assert!(!codex.contains("[mcp_servers.genflust]"), "{codex}");
    assert!(!dir.join(".claude/skills/genflust/SKILL.md").exists());
    assert!(!dir.join(".codex/rules/genflust.md").exists());
    assert_eq!(
        std::fs::read_to_string(dir.join(".cursor/rules/genflust.mdc")).unwrap(),
        "custom cursor rule\n",
        "modified rule preserved"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("AGENTS.md")).unwrap(),
        "# custom agents\n"
    );
    // Idempotent repeat and invalid agent diagnostic.
    assert_eq!(
        run_engine(&dir, &["mcp", "uninstall", "cursor"])
            .status
            .code(),
        Some(0)
    );
    let bad = run_engine(&dir, &["mcp", "uninstall", "unknown"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(output(&bad).contains("E144"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn board_adapter_reads_backlog_tasks_and_exports_kanban() {
    let dir = scratch("p5-board");
    write(
        &dir,
        "engine.toml",
        "name = \"board\"\ntask = \"Primeira tarefa\"\n",
    );
    write(
        &dir,
        "main.luau",
        "function load() end\nfunction update(dt) end\nfunction draw() end\n",
    );
    write(
        &dir,
        "backlog/tasks/task-1 - Primeira tarefa.md",
        "---\nid: task-1\ntitle: Primeira tarefa\nstatus: In Progress\n---\n\nCorpo.\n",
    );
    write(
        &dir,
        "backlog/tasks/task-2 - Segunda.md",
        "---\nid: task-2\ntitle: Segunda\nstatus: Done\n---\n",
    );
    assert_eq!(run_engine(&dir, &["check"]).status.code(), Some(0));
    let board = run_engine(&dir, &["board"]);
    assert_eq!(board.status.code(), Some(0), "{}", output(&board));
    let text = String::from_utf8_lossy(&board.stdout);
    assert!(text.contains("totals["), "{text}");
    assert!(text.contains("task-1") && text.contains("task-2"), "{text}");
    assert!(text.contains("doing") && text.contains("done"), "{text}");
    let json = run_engine(&dir, &["board", "--format", "json"]);
    assert_eq!(json.status.code(), Some(0));
    let value: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&json.stdout)).unwrap();
    assert_eq!(value["board"]["totals"].as_array().unwrap().len(), 3);
    let out = run_engine(&dir, &["board", "--out", "out/kanban.md"]);
    assert_eq!(out.status.code(), Some(0), "{}", output(&out));
    let md = std::fs::read_to_string(dir.join("out/kanban.md")).unwrap();
    assert!(
        md.contains("## doing (1)") && md.contains("## done (1)"),
        "{md}"
    );
    assert!(md.contains("**task-1** Primeira tarefa"), "{md}");

    // Fallback checklist format (BACKLOG.md) with section headings.
    let alt = scratch("p5-board-checklist");
    write(&alt, "engine.toml", "name = \"board2\"\n");
    write(
        &alt,
        "BACKLOG.md",
        "# Backlog\n## Todo\n- [ ] Fazer algo\n## Done\n- [x] Pronto\n",
    );
    let board = run_engine(&alt, &["board"]);
    assert_eq!(board.status.code(), Some(0), "{}", output(&board));
    let text = String::from_utf8_lossy(&board.stdout);
    assert!(
        text.contains("Fazer algo") && text.contains("Pronto"),
        "{text}"
    );
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&alt).ok();
}

#[test]
fn published_agent_bench_contract_is_documented_and_complete() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/agent-bench.md");
    let text = std::fs::read_to_string(&path).expect("docs/agent-bench.md published");
    for needle in [
        "diagnose-missing-art",
        "fix-failing-test",
        "inspect-state",
        "TOON",
        "JSON",
        "Attempts",
        "Calls",
        "Tokens",
    ] {
        assert!(text.contains(needle), "missing {needle} in agent-bench.md");
    }
    assert!(text.contains("attempt-1") && text.contains("attempt-2"));
    assert!(text.contains("TOON/JSON"));
}
