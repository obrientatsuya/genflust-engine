//! CLI (ENGINE_VISION2 §2.4/§4.5): modelo do comando, formatação de saída e
//! erros estruturados. A execução fica no `app` (composition root).

mod command;
mod config;
mod config_misc;
pub mod tables;

pub use command::{Cli, Command};
pub use config::{EngineConfig, validate_resolution};

use api::{EngineError, Formatter, Value};

/// Monta o Formatter pedido por `--format` (padrão `toon`).
pub fn formatter(format: &str) -> Box<dyn Formatter> {
    match format {
        "json" => Box::new(fmt_json::Json),
        "text" => Box::new(fmt_text::Text),
        _ => Box::new(fmt_toon::Toon),
    }
}

/// Tabela `errors[N]{code,file,line,msg,fix}` — formato único de erro (R12/R13).
pub fn errors_value(rows: Vec<Vec<Value>>) -> Value {
    tables::errors(rows)
}

/// Erro → saída TOON/JSON/text e exit code (1 = erro, 0 = ok, 2 = uso).
pub fn report_error(err: &EngineError, fmt: &dyn Formatter) -> i32 {
    let row = vec![
        Value::s(err.code),
        Value::s(&err.file),
        Value::i(err.line as i64),
        Value::s(&err.msg),
        Value::s(&err.fix),
    ];
    eprint!("{}", fmt.format("errors", &errors_value(vec![row])));
    1
}
