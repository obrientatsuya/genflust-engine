//! `arch-check` (ENG-04-13): R1 (≤300 linhas, alvo 200), R2 (trait ≤5
//! métodos), R4 (direção de dependência + ciclos) e orçamento da API pública
//! (R16). Arquivos gerados (`// @generated`) são contados mas excluídos dos
//! limites; exceções documentadas em docs/fase4.md.
use std::path::Path;
use std::process::ExitCode;

use schema::{MAX_PUBLIC_FUNCTIONS, SchemaRegistry};

#[path = "arch_deps.rs"]
mod deps;

use deps::{dependency_cycles, dependency_violations, walk_crates, workspace_member_violations};

pub const MAX_LINES: usize = 300;
pub const TARGET_LINES: usize = 200;
pub(crate) const SKIP_DIRS: &[&str] = &[
    ".git",
    ".agents",
    ".github",
    "target",
    "node_modules",
    ".gitnexus",
];
pub(crate) const MAX_TRAIT_METHODS: usize = 5;

/// Direção permitida (R4): crates do workspace e suas dependências de runtime.
/// Dev-dependencies podem formar ciclo de teste.
pub const ALLOWED_DEPS: &[(&str, &[&str])] = &[
    ("api", &[]),
    ("schema", &["api"]),
    ("registry", &["api", "schema"]),
    ("math", &[]),
    ("ecs", &["api", "math"]),
    ("core", &["api", "ecs", "math"]),
    ("gfx", &["api"]),
    ("pak", &["api"]),
    ("assets", &["api", "gfx", "pak"]),
    ("input", &["api"]),
    ("net", &["api"]),
    ("window", &["api", "gfx", "input"]),
    ("events", &["api"]),
    ("physics", &["api", "ecs", "math", "core"]),
    (
        "script",
        &[
            "api", "ecs", "core", "gfx", "assets", "pak", "input", "physics", "juice", "audio",
        ],
    ),
    ("fmt-toon", &["api"]),
    ("fmt-json", &["api"]),
    ("fmt-text", &["api"]),
    ("live", &["api", "events", "gfx"]),
    ("juice", &["api", "ecs"]),
    ("audio", &["api"]),
    // Scene editing validates with the same core loader; Live View presents
    // the read-only live model/trace types.
    (
        "editor-core",
        &["api", "assets", "cli", "core", "gfx", "juice", "schema"],
    ),
    ("editor-gpui", &["api", "editor-core", "juice", "live"]),
    ("mcp", &["api", "fmt-toon"]),
    ("contract-suite", &["api"]),
    ("cli", &["api", "fmt-toon", "fmt-json", "fmt-text"]),
    (
        "app",
        &[
            "api",
            "schema",
            "registry",
            "cli",
            "core",
            "ecs",
            "gfx",
            "assets",
            "pak",
            "input",
            "net",
            "window",
            "events",
            "physics",
            "fmt-json",
            "fmt-toon",
            "script",
            "live",
            "mcp",
            "juice",
            "audio",
            "editor-gpui",
        ],
    ),
];

pub(crate) struct Stats {
    pub(crate) checked: usize,
    pub(crate) excluded: usize,
    pub(crate) traits: usize,
    pub(crate) api_functions: usize,
}

pub fn run(root: &Path) -> ExitCode {
    let mut violations = Vec::new();
    let mut warnings = Vec::new();
    let mut stats = Stats {
        checked: 0,
        excluded: 0,
        traits: 0,
        api_functions: SchemaRegistry::builtin().function_count(),
    };
    walk_crates(root, root, &mut stats, &mut violations, &mut warnings);
    let dep_violations = dependency_violations(root);
    let cycles = dependency_cycles(root);
    let member_violations = workspace_member_violations(root);
    let api_violation = if stats.api_functions > MAX_PUBLIC_FUNCTIONS {
        vec![format!(
            "R16 violada: API pública tem {} funções (máx {MAX_PUBLIC_FUNCTIONS}); remova ou justifique",
            stats.api_functions
        )]
    } else {
        Vec::new()
    };
    for (file, lines) in &warnings {
        println!("aviso: {file}: {lines} linhas (alvo {TARGET_LINES})");
    }
    let failed = !violations.is_empty()
        || !dep_violations.is_empty()
        || !cycles.is_empty()
        || !member_violations.is_empty()
        || !api_violation.is_empty();
    if !failed {
        println!(
            "arch-check: ok ({} arquivos Rust, {} traits, {} funções API, {} gerados excluídos)",
            stats.checked, stats.traits, stats.api_functions, stats.excluded
        );
        return ExitCode::SUCCESS;
    }
    for (file, lines) in &violations {
        eprintln!("{file}: {lines}");
    }
    for line in dep_violations
        .iter()
        .chain(cycles.iter())
        .chain(member_violations.iter())
        .chain(api_violation.iter())
    {
        eprintln!("{line}");
    }
    eprintln!(
        "arch-check: falhou ({} arquivos verificados)",
        stats.checked
    );
    ExitCode::from(1)
}
