//! Conversão de erros da VM Luau para `EngineError` com `code`/`file`/`line`
//! (R13) e linha real a partir da mensagem do mlua.

use api::EngineError;

use crate::ScriptHost;

impl ScriptHost {
    /// Converte erro de VM em EngineError; erro de binding mantém o código.
    pub(crate) fn take_error(&self, file: &str, e: mlua::Error) -> EngineError {
        if matches!(e, mlua::Error::MemoryError(_)) {
            return memory_error(file, source_line(&format!("{e}")));
        }
        if let Some(mut err) = self.last_error.lock().expect("poisoned").take() {
            if err.line == 0 {
                err.line = source_line(&format!("{e}"));
            }
            let line = err.line;
            return err.at(file, line);
        }
        let msg = format!("{e}");
        let first = msg.lines().next().unwrap_or(&msg);
        EngineError::new(
            "E050",
            format!("erro de script: {first}"),
            "corrija o erro apontado no main.luau e rode engine run de novo",
        )
        .at(file, source_line(&msg))
    }
}

pub(crate) fn script_error(code: &'static str, file: &str, e: &mlua::Error) -> EngineError {
    if matches!(e, mlua::Error::MemoryError(_)) {
        return memory_error(file, source_line(&format!("{e}")));
    }
    EngineError::new(
        code,
        format!("{e}"),
        "corrija o erro apontado e rode engine check",
    )
    .at(file, source_line(&format!("{e}")))
}

/// Stable diagnostic for Luau heap limit exhaustion (ENG-06-02-S04).
pub(crate) fn memory_error(file: &str, line: usize) -> EngineError {
    EngineError::new(
        "E171",
        "script exceeded the Luau memory limit",
        "reduce allocations per frame or raise [script] memory_limit_kib in engine.toml",
    )
    .at(file, line)
}

/// Linha do código-fonte a partir da mensagem do mlua (`...main.luau:3: ...`).
pub(crate) fn source_line(msg: &str) -> usize {
    let bytes = msg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b':' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end > start
                && bytes.get(end) == Some(&b':')
                && let Ok(line) = msg[start..end].parse::<usize>()
            {
                // Uma linha é descontada pelo `--!strict` injetado.
                return line.saturating_sub(1);
            }
        }
        i += 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::source_line;

    #[test]
    fn source_line_skips_injected_strict_prefix() {
        assert_eq!(source_line("[string \"main.luau\"]:3: boom"), 2);
        assert_eq!(source_line("main.luau:2: boom"), 1);
    }

    #[test]
    fn source_line_without_position_is_zero() {
        assert_eq!(source_line("erro sem linha"), 0);
        assert_eq!(source_line("main.luau:1: --!strict"), 0);
    }
}
