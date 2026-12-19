//! `engine api [--emit api|d.luau|editor|docs] [--out arquivo]` (§4.6/R14):
//! expõe o registro único de schema; gera `.d.luau`, metadados de editor e
//! docs determinísticos a partir da mesma definição Rust.

use std::path::Path;

use api::{EngineError, Formatter};
use schema::SchemaRegistry;

pub fn run(
    root: &Path,
    fmt: &dyn Formatter,
    emit: Option<&str>,
    out: Option<&Path>,
) -> Result<i32, EngineError> {
    let registry = SchemaRegistry::builtin();
    let mode = emit.unwrap_or("api");
    if mode == "api" {
        let value = schema::emit::api_value(&registry);
        if let Some(path) = out {
            write_out(path, &fmt.format("api", &value))?;
            return Ok(0);
        }
        print!("{}", fmt.format("api", &value));
        return Ok(0);
    }
    let text = match mode {
        "d.luau" => schema::emit::d_luau(&registry),
        "editor" => schema::emit::editor_toml(&registry),
        "docs" => schema::emit::docs_markdown(&registry),
        "luaurc" => crate::lsp::luaurc(&registry),
        "lsp" => {
            let config = cli::EngineConfig::load(root).unwrap_or_default();
            crate::lsp::lsp_config(root, &config, &registry)
        }
        other => {
            return Err(EngineError::new(
                "E134",
                format!("--emit inválido: {other}"),
                "use --emit api|d.luau|editor|docs|luaurc|lsp",
            )
            .at("cli", 0));
        }
    };
    if let Some(path) = out {
        write_out(path, &text)?;
        return Ok(0);
    }
    // `--out` default é out/screenshot.png; só grava quando o usuário pediu.
    let _ = root;
    print!("{text}");
    Ok(0)
}

fn write_out(path: &Path, text: &str) -> Result<(), EngineError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineError::new(
                "E134",
                format!("não consegui criar {}: {e}", parent.display()),
                "verifique permissões de out/",
            )
        })?;
    }
    std::fs::write(path, text).map_err(|e| {
        EngineError::new(
            "E134",
            format!("não consegui gravar {}: {e}", path.display()),
            "verifique o caminho de saída",
        )
    })
}
