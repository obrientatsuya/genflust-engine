//! Lints estáticos de erros comuns de agente (§4.13/ENG-04-02): alocação em
//! `update`, tabela/closure por frame em `draw`, `update` sem `dt`, NaN
//! literal e global acidental. Cada lint tem `file`, `line`, `code` e `fix`.
//! Detecção de NaN/leak/timeout em runtime fica para `playtest`/invariantes.

use std::path::{Path, PathBuf};

use api::EngineError;

use crate::lints_tokens::{strip_line, tokenize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FnKind {
    Update,
    Draw,
    Other,
}

#[derive(Debug, Clone)]
struct Block {
    function: Option<FnKind>,
}

/// Lints de `main.luau` + `controllers/**/*.luau` (ordem determinística).
pub fn lint_errors(root: &Path) -> Vec<EngineError> {
    let mut files = Vec::new();
    let main = root.join("main.luau");
    if main.is_file() {
        files.push(main);
    }
    collect_luau(&root.join("controllers"), &mut files);
    files.sort();
    let mut errors = Vec::new();
    for file in files {
        let Ok(source) = std::fs::read_to_string(&file) else {
            continue;
        };
        let rel = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        lint_source(&rel, &source, &mut errors);
    }
    errors
}

fn collect_luau(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(read) => read.flatten().map(|e| e.path()).collect(),
        Err(_) => return,
    };
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            collect_luau(&entry, out);
        } else if entry.extension().and_then(|e| e.to_str()) == Some("luau") {
            out.push(entry);
        }
    }
}

fn lint_source(file: &str, source: &str, errors: &mut Vec<EngineError>) {
    let mut blocks: Vec<Block> = Vec::new();
    for (index, raw) in source.lines().enumerate() {
        let line_no = index + 1;
        let clean = strip_line(raw);
        let tokens = tokenize(&clean);
        if tokens.is_empty() {
            continue;
        }
        let nearest_kind = blocks
            .iter()
            .rev()
            .find_map(|b| b.function)
            .unwrap_or(FnKind::Other);
        let has_function = tokens.iter().any(|t| t == "function");
        let starts_decl = tokens.first().is_some_and(|t| t == "function")
            || (tokens.first().is_some_and(|t| t == "local")
                && tokens.get(1).is_some_and(|t| t == "function"));
        let header = function_header(&tokens);
        let is_named_decl = starts_decl && header.is_some();
        if !is_named_decl {
            if nearest_kind == FnKind::Update
                && tokens.iter().any(|t| t == "{")
                && !payload_call(&tokens)
            {
                errors.push(lint(
                    "E060",
                    file,
                    line_no,
                    "alocação (tabela) dentro de update()",
                    "mova a tabela para fora do update/reutilize uma tabela persistente",
                ));
            } else if nearest_kind == FnKind::Draw && tokens.iter().any(|t| t == "{") {
                errors.push(lint(
                    "E061",
                    file,
                    line_no,
                    "tabela criada por frame dentro de draw()",
                    "pré-aloque fora do draw; draw() só emite comandos gfx",
                ));
            }
            if has_function && matches!(nearest_kind, FnKind::Update | FnKind::Draw) {
                let code = if nearest_kind == FnKind::Update {
                    "E060"
                } else {
                    "E061"
                };
                let what = if nearest_kind == FnKind::Update {
                    "update()"
                } else {
                    "draw()"
                };
                errors.push(lint(
                    code,
                    file,
                    line_no,
                    format!("closure criada por frame dentro de {what}"),
                    "defina a função fora do callback",
                ));
            }
        }
        if let Some((name, params)) = header {
            let kind = match name.as_str() {
                "update" => FnKind::Update,
                "draw" => FnKind::Draw,
                _ => FnKind::Other,
            };
            if name == "update" && !params.iter().any(|p| p == "dt") {
                errors.push(lint(
                    "E062",
                    file,
                    line_no,
                    "update() declarado sem parâmetro dt",
                    "declare function update(dt: number) e escale movimento por dt",
                ));
            }
            if is_named_decl {
                blocks.push(Block {
                    function: Some(kind),
                });
            }
        }
        // Controle de blocos: `if/for/while/repeat/function` abrem, `end/until` fecham.
        let mut skip_first_function = is_named_decl;
        for token in &tokens {
            match token.as_str() {
                "function" => {
                    if skip_first_function {
                        skip_first_function = false;
                    } else {
                        blocks.push(Block { function: None });
                    }
                }
                "if" | "for" | "while" | "repeat" => blocks.push(Block { function: None }),
                "end" | "until" => {
                    blocks.pop();
                }
                _ => {}
            }
        }
        check_global_and_nan(file, line_no, raw, &clean, &tokens, errors);
        crate::lints_api::check_unknown_api_call(file, line_no, &tokens, errors);
    }
}

fn payload_call(tokens: &[String]) -> bool {
    tokens.windows(3).any(|w| {
        (w[0] == "msg" && w[1] == "." && w[2] == "send")
            || (w[0] == "evt" && w[1] == "." && w[2] == "emit")
    })
}

fn function_header(tokens: &[String]) -> Option<(String, Vec<String>)> {
    let pos = tokens.iter().position(|t| t == "function")?;
    let mut name = String::from("anon");
    let mut i = pos + 1;
    while i < tokens.len() && tokens[i] != "(" {
        if tokens[i]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && tokens[i] != "local"
        {
            name = tokens[i].clone();
        }
        i += 1;
    }
    let mut params = Vec::new();
    if i < tokens.len() && tokens[i] == "(" {
        i += 1;
        while i < tokens.len() && tokens[i] != ")" {
            if tokens[i]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            {
                params.push(tokens[i].clone());
            }
            i += 1;
        }
    }
    Some((name, params))
}

fn check_global_and_nan(
    file: &str,
    line_no: usize,
    raw: &str,
    clean: &str,
    tokens: &[String],
    errors: &mut Vec<EngineError>,
) {
    // NaN literal: 0/0 ou 0.0/0.0 (literais).
    for i in 0..tokens.len().saturating_sub(2) {
        if (tokens[i] == "0" || tokens[i] == "0.0")
            && tokens[i + 1] == "/"
            && (tokens[i + 2] == "0" || tokens[i + 2] == "0.0")
        {
            errors.push(lint(
                "E063",
                file,
                line_no,
                "NaN literal (0/0) no script",
                "use um valor finito; NaN é detectado em runtime no playtest",
            ));
            break;
        }
    }
    // Global acidental: atribuição no nível 0 sem `local`.
    if raw.starts_with(char::is_whitespace) {
        return;
    }
    let trimmed = clean.trim();
    let Some(eq) = trimmed.find('=') else {
        return;
    };
    let before = trimmed[..eq].trim();
    let rest = &trimmed[eq + 1..];
    if before.contains(['.', ':', '[', ']', ' ']) || rest.starts_with('=') {
        return;
    }
    if before.is_empty()
        || matches!(
            before,
            "local" | "return" | "if" | "while" | "for" | "function" | "end"
        )
        || !before
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        || before.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return;
    }
    errors.push(lint(
        "E064",
        file,
        line_no,
        format!("global acidental: '{before}' atribuído sem local"),
        format!("declare 'local {before} = ...' para manter o estado no script"),
    ));
}

fn lint(
    code: &'static str,
    file: &str,
    line: usize,
    msg: impl Into<String>,
    fix: impl Into<String>,
) -> EngineError {
    EngineError::new(code, msg, fix).at(file, line)
}

#[cfg(test)]
#[path = "lints_tests.rs"]
mod tests;
