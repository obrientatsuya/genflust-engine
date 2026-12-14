//! Typecheck estático via `luau-analyze` vendorizado (#83/ENG-04-02): o
//! binário é sidecar de desenvolvimento; análise roda num diretório
//! temporário com `.luaurc` strict e globais da API. Erros de tipo, sintaxe
//! e ICE viram `E052` com arquivo/linha (main.luau + controllers/*.luau).
//! Lints estáticos de erros comuns ficam em `lints.rs` (fonte Luau).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use api::EngineError;

const LUAURC: &str = r#"{"languageMode":"strict","globals":["gfx","ent","input","rnd","msg","evt","scene","phys","juice","snd"]}"#;

/// Erros de typecheck do `main.luau` e controllers; vazio sem script.
pub fn type_errors(root: &Path) -> Vec<EngineError> {
    if !root.join("main.luau").is_file() {
        return Vec::new();
    }
    let analyzer = match find_analyzer() {
        Ok(path) => path,
        Err(e) => return vec![e],
    };
    let files = source_files(root);
    match run_check(root, &analyzer, &files) {
        Ok(errors) => errors,
        Err(e) => vec![e],
    }
}

fn source_files(root: &Path) -> Vec<String> {
    let mut files = vec!["main.luau".to_string()];
    collect_rel(root, &root.join("controllers"), "controllers", &mut files);
    files
}

fn collect_rel(root: &Path, dir: &Path, prefix: &str, out: &mut Vec<String>) {
    let mut entries: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(read) => read.flatten().map(|e| e.path()).collect(),
        Err(_) => return,
    };
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            let name = entry
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            collect_rel(root, &entry, &format!("{prefix}/{name}"), out);
        } else if entry.extension().and_then(|e| e.to_str()) == Some("luau")
            && let Ok(rel) = entry.strip_prefix(root)
        {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn find_analyzer() -> Result<PathBuf, EngineError> {
    if let Some(path) = std::env::var_os("LUAU_ANALYZE") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
        return Err(EngineError::new(
            "E026",
            format!(
                "LUAU_ANALYZE aponta para arquivo inexistente: {}",
                path.display()
            ),
            "ajuste LUAU_ANALYZE para o luau-analyze ou remova variável",
        ));
    }
    let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x64/luau-analyze.exe",
        ("linux", "x86_64") => "linux-x64/luau-analyze",
        (os, arch) => {
            return Err(EngineError::new(
                "E026",
                format!("sem luau-analyze vendorizado para {os}/{arch}"),
                "defina LUAU_ANALYZE com um binário oficial do Luau 0.750",
            ));
        }
    };
    let relative = Path::new("tools").join("luau-analyze").join(platform);
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(&relative));
            candidates.push(dir.join(binary_name()));
        }
        for ancestor in exe.ancestors() {
            candidates.push(ancestor.join(&relative));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            candidates.push(ancestor.join(&relative));
        }
    }
    candidates.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        EngineError::new(
            "E026",
            "luau-analyze 0.750 não encontrado",
            "defina LUAU_ANALYZE ou rode a partir do repositório com tools/luau-analyze/<plataforma>/",
        )
    })
}

fn binary_name() -> &'static str {
    if cfg!(windows) {
        "luau-analyze.exe"
    } else {
        "luau-analyze"
    }
}

fn run_check(
    root: &Path,
    analyzer: &Path,
    files: &[String],
) -> Result<Vec<EngineError>, EngineError> {
    let dir = temp_dir();
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).map_err(|e| {
        EngineError::new(
            "E027",
            format!("não consegui criar {}: {e}", dir.display()),
            "verifique o diretório temporário do sistema",
        )
    })?;
    let result = (|| {
        for rel in files {
            let dst = dir.join(rel);
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    EngineError::new(
                        "E050",
                        format!("não consegui preparar {}: {e}", dst.display()),
                        "verifique permissões do projeto e do diretório temporário",
                    )
                })?;
            }
            std::fs::copy(root.join(rel), &dst).map_err(|e| {
                EngineError::new(
                    "E050",
                    format!("não consegui copiar {rel} para o typecheck: {e}"),
                    "verifique permissões do projeto e do diretório temporário",
                )
            })?;
        }
        std::fs::write(dir.join(".luaurc"), LUAURC).map_err(|e| {
            EngineError::new(
                "E027",
                format!("não consegui escrever .luaurc temporário: {e}"),
                "verifique permissões do diretório temporário",
            )
        })?;
        let output = Command::new(analyzer)
            .current_dir(&dir)
            .args(["-j1", "--formatter=plain", "--mode=strict"])
            .args(files)
            .output()
            .map_err(|e| {
                EngineError::new(
                    "E026",
                    format!("não consegui executar {}: {e}", analyzer.display()),
                    "verifique LUAU_ANALYZE e permissões do binário",
                )
            })?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let errors: Vec<EngineError> = stdout.lines().filter_map(parse_line).collect();
        if errors.is_empty() && !output.status.success() {
            return Err(EngineError::new(
                "E027",
                format!(
                    "luau-analyze falhou ({}): {}",
                    output.status,
                    first_line(&stderr)
                ),
                "verifique o binário vendorizado e rode engine check de novo",
            ));
        }
        Ok(errors)
    })();
    std::fs::remove_dir_all(&dir).ok();
    result
}

fn parse_line(line: &str) -> Option<EngineError> {
    let marker = line.find(".luau:")?;
    let file = line[..marker + ".luau".len()].trim_start_matches("./");
    let rest = &line[marker + ".luau:".len()..];
    let (line_no, rest) = rest.split_once(':')?;
    let line_no: usize = line_no.parse().ok()?;
    let (_, rest) = rest.split_once(": (W0) ")?;
    let (kind, message) = rest.split_once(": ")?;
    if !matches!(kind, "TypeError" | "SyntaxError" | "InternalCompilerError") {
        return None;
    }
    Some(
        EngineError::new(
            "E052",
            format!("{kind}: {message}"),
            "corrija o tipo/expressão apontada e rode engine check",
        )
        .at(file, line_no),
    )
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("").trim()
}

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("genflust-analyze-{}-{n}", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::parse_line;

    #[test]
    fn parses_type_error_and_ignores_lints() {
        let err =
            parse_line("./main.luau:2:19-19: (W0) TypeError: expected string").expect("type error");
        assert_eq!(err.code, "E052");
        assert_eq!(err.file, "main.luau");
        assert_eq!(err.line, 2);
        assert!(err.msg.contains("TypeError"));
        assert!(
            parse_line("./main.luau:7:10-13: (W0) LocalUnused: variable 'x'").is_none(),
            "lint não é erro de typecheck"
        );
        assert!(parse_line("Failed to find result").is_none());
    }

    #[test]
    fn parses_syntax_error_and_controller_file() {
        let err = parse_line("./main.luau:1:1-1: (W0) SyntaxError: unexpected token")
            .expect("syntax error");
        assert_eq!(err.line, 1);
        assert!(err.msg.starts_with("SyntaxError:"));
        let controller =
            parse_line("./controllers/foo.luau:4:2-2: (W0) TypeError: expected number")
                .expect("erro em controller");
        assert_eq!(controller.file, "controllers/foo.luau");
        assert_eq!(controller.line, 4);
    }
}
