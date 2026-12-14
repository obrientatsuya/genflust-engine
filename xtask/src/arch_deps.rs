//! Regras de dependência do arch-check: R4 (direção), ciclos, membros do
//! workspace e orçamento da API pública (R16).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::{ALLOWED_DEPS, MAX_LINES, MAX_TRAIT_METHODS, SKIP_DIRS, Stats, TARGET_LINES};

pub(crate) fn walk_crates(
    dir: &Path,
    root: &Path,
    stats: &mut Stats,
    violations: &mut Vec<(String, String)>,
    warnings: &mut Vec<(String, usize)>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if SKIP_DIRS.contains(&name) {
            continue;
        }
        if path.join("Cargo.toml").is_file() && path.join("src").is_dir() {
            walk_rs(&path.join("src"), root, stats, violations, warnings);
        }
        walk_crates(&path, root, stats, violations, warnings);
    }
}

fn walk_rs(
    dir: &Path,
    root: &Path,
    stats: &mut Stats,
    violations: &mut Vec<(String, String)>,
    warnings: &mut Vec<(String, usize)>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            walk_rs(&path, root, stats, violations, warnings);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let display = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string()
            .replace('\\', "/");
        let generated = content
            .lines()
            .next()
            .is_some_and(|line| line.contains("@generated"));
        if generated {
            stats.excluded += 1;
        } else {
            stats.checked += 1;
            let lines = content.lines().count();
            if lines > MAX_LINES {
                violations.push((
                    "R1 violada".into(),
                    format!("{display}: {lines} linhas (máx {MAX_LINES})"),
                ));
            } else if lines > TARGET_LINES {
                warnings.push((display.clone(), lines));
            }
        }
        violations.extend(trait_violations(&content, &display, stats));
    }
}

/// R2: traits com mais de 5 métodos (conta `fn` dentro do bloco `trait`).
fn trait_violations(content: &str, display: &str, stats: &mut Stats) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_trait = false;
    let mut trait_name = String::new();
    let mut methods = 0usize;
    for line in content.lines() {
        let trimmed = line.trim();
        if !in_trait {
            if let Some(pos) = trimmed.find("trait ") {
                let before = &trimmed[..pos];
                if before.trim().is_empty() || before.trim() == "pub" {
                    let rest = &trimmed[pos + "trait ".len()..];
                    trait_name = rest
                        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if trait_name.is_empty() {
                        continue;
                    }
                    in_trait = true;
                    methods = 0;
                    stats.traits += 1;
                }
            }
            continue;
        }
        if line.starts_with('}') {
            if methods > MAX_TRAIT_METHODS {
                out.push((
                    "R2 violada".into(),
                    format!(
                        "{display}: trait {trait_name} tem {methods} métodos (máx {MAX_TRAIT_METHODS})"
                    ),
                ));
            }
            in_trait = false;
            continue;
        }
        if trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ") {
            methods += 1;
        }
    }
    out
}

fn declared_deps(text: &str, workspace_names: &[&str]) -> Vec<String> {
    let mut in_deps = false;
    let mut deps = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_deps = line == "[dependencies]";
            continue;
        }
        if !in_deps || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, _)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if workspace_names.contains(&key) {
            deps.push(key.to_string());
        }
    }
    deps
}

pub(crate) fn dependency_violations(root: &Path) -> Vec<String> {
    let names: Vec<&str> = ALLOWED_DEPS.iter().map(|(name, _)| *name).collect();
    let mut violations = Vec::new();
    for (name, allowed) in ALLOWED_DEPS {
        let path = root.join("crates").join(name).join("Cargo.toml");
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for dep in declared_deps(&text, &names) {
            if dep != *name && !allowed.contains(&dep.as_str()) {
                violations.push(format!(
                    "R4 violada: {name} importa {dep} (permitido: {})",
                    if allowed.is_empty() {
                        "nada".to_string()
                    } else {
                        allowed.join(", ")
                    }
                ));
            }
        }
    }
    violations
}

pub(crate) fn dependency_cycles(root: &Path) -> Vec<String> {
    let names: Vec<&str> = ALLOWED_DEPS.iter().map(|(name, _)| *name).collect();
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, _) in ALLOWED_DEPS {
        let text = fs::read_to_string(root.join("crates").join(name).join("Cargo.toml"))
            .unwrap_or_default();
        graph.insert(name.to_string(), declared_deps(&text, &names));
    }
    let mut violations = Vec::new();
    let mut state: BTreeMap<String, u8> = BTreeMap::new();
    for name in graph.keys() {
        let mut stack = Vec::new();
        detect_cycle(name, &graph, &mut state, &mut stack, &mut violations);
    }
    violations.sort();
    violations.dedup();
    violations
}

fn detect_cycle(
    node: &str,
    graph: &BTreeMap<String, Vec<String>>,
    state: &mut BTreeMap<String, u8>,
    stack: &mut Vec<String>,
    out: &mut Vec<String>,
) {
    match state.get(node).copied() {
        Some(2) => return,
        Some(1) => {
            out.push(format!(
                "R4 violada: ciclo de dependências: {} -> {node}",
                stack.join(" -> ")
            ));
            return;
        }
        _ => {}
    }
    state.insert(node.to_string(), 1);
    stack.push(node.to_string());
    if let Some(deps) = graph.get(node) {
        for dep in deps {
            detect_cycle(dep, graph, state, stack, out);
        }
    }
    stack.pop();
    state.insert(node.to_string(), 2);
}

pub(crate) fn workspace_member_violations(root: &Path) -> Vec<String> {
    let text = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_end_matches(',');
        let Some(inner) = line.strip_prefix('"').and_then(|l| l.strip_suffix('"')) else {
            continue;
        };
        let Some(crate_name) = inner.strip_prefix("crates/") else {
            continue;
        };
        if !ALLOWED_DEPS.iter().any(|(name, _)| *name == crate_name) {
            out.push(format!(
                "R4 violada: workspace member {crate_name} ausente no ALLOWED_DEPS do arch-check"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{declared_deps, trait_violations};

    #[test]
    fn declared_deps_ignores_dev_and_external() {
        let text = "[package]\nname = \"x\"\n\n[dependencies]\napi = { workspace = true }\nserde = \"1\"\n\n[dev-dependencies]\ngfx = { workspace = true }\n";
        assert_eq!(declared_deps(text, &["api", "gfx"]), vec!["api"]);
    }

    #[test]
    fn trait_limit_is_enforced() {
        let source = "pub trait TooBig {\n    fn a(&self);\n    fn b(&self);\n    fn c(&self);\n    fn d(&self);\n    fn e(&self);\n    fn f(&self);\n}\n";
        let mut stats = super::Stats {
            checked: 0,
            excluded: 0,
            traits: 0,
            api_functions: 0,
        };
        let violations = trait_violations(source, "x.rs", &mut stats);
        assert_eq!(violations.len(), 1);
        assert_eq!(stats.traits, 1);
    }
}
