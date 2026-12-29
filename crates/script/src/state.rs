//! Estado serializável de controladores Luau (ENG-12-03): apenas dados
//! (nil/bool/int/float/string/tabelas com chaves string/int), ordenação
//! canônica por chave. Função/userdata/thread/ciclo/profundidade excessiva são
//! rejeitados com diagnóstico — nunca há perda silenciosa no rollback.

use api::EngineError;
use mlua::Table;

/// Valor de estado de um controlador. `Table` guarda entradas ordenadas por
/// chave (string antes de int, ordem lexicográfica/numérica).
#[derive(Debug, Clone, PartialEq)]
pub enum StateValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Table(Vec<(StateKey, StateValue)>),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum StateKey {
    Str(String),
    Int(i64),
}

pub(crate) const MAX_DEPTH: usize = 32;

pub(crate) fn bad(msg: impl Into<String>, fix: impl Into<String>) -> EngineError {
    EngineError::new("E180", msg, fix)
}

/// Converte a tabela de estado (`self`) do Luau em `StateValue`.
pub fn from_table(table: &Table) -> Result<StateValue, EngineError> {
    table_to_value(table, 0)
}

fn table_to_value(table: &Table, depth: usize) -> Result<StateValue, EngineError> {
    if depth > MAX_DEPTH {
        return Err(bad(
            "tabela de estado profunda/cíclica",
            "use tabelas finitas (máximo 32 níveis) no estado do controlador",
        ));
    }
    let mut entries: Vec<(StateKey, StateValue)> = Vec::new();
    for pair in table.pairs::<mlua::Value, mlua::Value>() {
        let (key, value) =
            pair.map_err(|e| bad(format!("estado do controlador: {e}"), "use somente dados"))?;
        let key = match key {
            mlua::Value::String(s) => StateKey::Str(
                s.to_str()
                    .map_err(|_| bad("chave de estado inválida", "use chaves string/uint"))?
                    .to_string(),
            ),
            mlua::Value::Integer(i) => StateKey::Int(i),
            _ => {
                return Err(bad(
                    "chave de estado não suportada (use string ou inteiro)",
                    "mantenha apenas dados serializáveis em self",
                ));
            }
        };
        let value = value_to_state(value, depth + 1)?;
        entries.push((key, value));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(StateValue::Table(entries))
}

fn value_to_state(value: mlua::Value, depth: usize) -> Result<StateValue, EngineError> {
    match value {
        mlua::Value::Boolean(v) => Ok(StateValue::Bool(v)),
        mlua::Value::Integer(v) => Ok(StateValue::Int(v)),
        mlua::Value::Number(v) => {
            if v.is_finite() {
                Ok(StateValue::Float(v))
            } else {
                Err(bad(
                    "float não finito no estado do controlador",
                    "use valores finitos",
                ))
            }
        }
        mlua::Value::String(s) => Ok(StateValue::Str(
            s.to_str()
                .map_err(|_| bad("string inválida no estado do controlador", "use UTF-8"))?
                .to_string(),
        )),
        mlua::Value::Table(t) => table_to_value(&t, depth),
        mlua::Value::Nil => Err(bad(
            "nil em estado de controlador não é serializável",
            "remova a chave",
        )),
        other => Err(bad(
            format!(
                "estado do controlador contém {} não serializável",
                other.type_name()
            ),
            "mantenha em self apenas bool/int/float/string/tabelas de dados",
        )),
    }
}

/// Reconstrói uma tabela Luau a partir de `StateValue`.
pub fn to_table(lua: &mlua::Lua, value: &StateValue) -> Result<Table, EngineError> {
    let table = lua.create_table().map_err(|e| {
        bad(
            format!("tabela de estado: {e}"),
            "verifique memória do script",
        )
    })?;
    if let StateValue::Table(entries) = value {
        for (key, entry) in entries {
            let lua_key = match key {
                StateKey::Str(s) => mlua::Value::String(
                    lua.create_string(s)
                        .map_err(|e| bad(format!("chave de estado: {e}"), "verifique a memória"))?,
                ),
                StateKey::Int(i) => mlua::Value::Integer(*i),
            };
            let lua_value = match entry {
                StateValue::Bool(v) => mlua::Value::Boolean(*v),
                StateValue::Int(v) => mlua::Value::Integer(*v),
                StateValue::Float(v) => mlua::Value::Number(*v),
                StateValue::Str(s) => {
                    mlua::Value::String(lua.create_string(s).map_err(|e| {
                        bad(format!("string de estado: {e}"), "verifique a memória")
                    })?)
                }
                StateValue::Table(_) => mlua::Value::Table(to_table(lua, entry)?),
            };
            table
                .set(lua_key, lua_value)
                .map_err(|e| bad(format!("aplicar estado: {e}"), "regenere o snapshot"))?;
        }
    }
    Ok(table)
}
