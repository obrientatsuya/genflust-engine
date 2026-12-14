//! Typecheck estático via `luau-analyze` vendorizado (#83).
//!
//! O binário oficial não é linkado no `engine`: é um sidecar de
//! desenvolvimento. A análise roda num diretório temporário com um `.luaurc`
//! que declara os globais da API (gfx/ent/rnd) como `any`; erros de tipo,
//! sintaxe e ICE viram `E052` com arquivo/linha. Lints (variável não usada
//! etc.) não falham o `check`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use api::EngineError;

const LUAURC: &str = r#"{"languageMode":"strict","globals":["gfx","ent","input","rnd"]}"#;

/// Erros de typecheck do `main.luau`; vazio quando não há script.
pub fn type_errors(root: &Path) -> Vec<EngineError> {
    if !root.join("main.luau").is_file() {
        return Vec::new();
    }
    let analyzer = match find_analyzer() {
        Ok(path) => path,
        Err(e) => return vec![e],
    };
    match run_check(root, &analyzer) {
        Ok(errors) => errors,
        Err(e) => vec![e],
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
            "ajuste LUAU_ANALYZE para o luau-analyze ou remova a variável",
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

    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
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

fn run_check(root: &Path, analyzer: &Path) -> Result<Vec<EngineError>, EngineError> {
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
        std::fs::copy(root.join("main.luau"), dir.join("main.luau")).map_err(|e| {
            EngineError::new(
                "E050",
                format!("não consegui copiar main.luau para o typecheck: {e}"),
                "verifique permissões do projeto e do diretório temporário",
            )
        })?;
        std::fs::write(dir.join(".luaurc"), LUAURC).map_err(|e| {
            EngineError::new(
                "E027",
                format!("não consegui escrever .luaurc temporário: {e}"),
                "verifique permissões do diretório temporário",
            )
        })?;

        let output = Command::new(analyzer)
            .current_dir(&dir)
            .args(["-j1", "--formatter=plain", "--mode=strict", "main.luau"])
            .output()
            .map_err(|e| {
                EngineError::new(
                    "E026",
                    format!("não consegui executar {}: {e}", analyzer.display()),
                    "verifique LUAU_ANALYZE e as permissões do binário",
                )
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let errors = parse_output(&stdout);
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

fn parse_output(text: &str) -> Vec<EngineError> {
    text.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<EngineError> {
    let marker = line.find("main.luau:")?;
    let rest = &line[marker + "main.luau:".len()..];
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
        .at("main.luau", line_no),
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
    fn parses_syntax_error() {
        let err = parse_line("./main.luau:1:1-1: (W0) SyntaxError: unexpected token")
            .expect("syntax error");
        assert_eq!(err.line, 1);
        assert!(err.msg.starts_with("SyntaxError:"));
    }
}
