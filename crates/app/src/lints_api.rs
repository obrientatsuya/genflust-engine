//! Lint E066: função desconhecida em módulos da API (fonte: schema).

use api::EngineError;

/// E066: chamada `modulo.funcao(...)` fora do schema público, com sugestão.
pub(crate) fn check_unknown_api_call(
    file: &str,
    line_no: usize,
    tokens: &[String],
    errors: &mut Vec<EngineError>,
) {
    let registry = schema::SchemaRegistry::builtin();
    for window in tokens.windows(4) {
        if window[1] != "." || window[3] != "(" {
            continue;
        }
        let (module, name) = (window[0].as_str(), window[2].as_str());
        if !matches!(
            module,
            "gfx" | "ent" | "msg" | "evt" | "scene" | "phys" | "input"
        ) {
            continue;
        }
        if registry.function(module, name).is_some() {
            continue;
        }
        let known: Vec<&str> = registry
            .functions
            .iter()
            .filter(|f| f.module == module)
            .map(|f| f.name)
            .collect();
        let hint = crate::suggest::closest(name, &known);
        let fix = match hint {
            Some(good) => format!("você quis dizer {module}.{good}? (engine api lista o schema)"),
            None => format!(
                "use uma função de {module}: {} (engine api)",
                known.join(", ")
            ),
        };
        errors.push(
            EngineError::new("E066", format!("função desconhecida: {module}.{name}"), fix)
                .at(file, line_no),
        );
    }
}
