//! `engine eval` controlado (§4.4): VM sandbox separada com o mesmo estado
//! compartilhado, orçamento de instruções e conversão determinística de valor.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use api::{EngineError, Value as ApiValue};
use mlua::{Lua, Value as LuaValue, VmState};

use crate::ScriptHost;
use crate::bindings;

impl ScriptHost {
    /// Fonte do `main.luau` atual (usada por hot reload e identidade).
    pub fn main_path(&self) -> std::path::PathBuf {
        self.root.join("main.luau")
    }

    /// Recarrega `main.luau` em VM nova preservando mundo, RNG, props e
    /// controladores da mesma cena (hot reload seguro, §4.4).
    pub fn reload(&self) -> Result<ScriptHost, EngineError> {
        ScriptHost::new_with_source_limit(
            self.source.clone(),
            self.root.clone(),
            self.world.clone(),
            self.rng.clone(),
            self.commands.clone(),
            self.registry.clone(),
            self.input.clone(),
            self.in_draw.clone(),
            self.bus.clone(),
            self.juice.clone(),
            self.audio.clone(),
            self.memory_limit,
        )
    }

    /// Executa código Luau no sandbox no estado atual (chamado entre ticks).
    /// Erros são contidos na VM de eval; o chamador decide restaurar snapshot.
    pub fn eval(&self, code: &str) -> Result<ApiValue, EngineError> {
        let lua = Lua::new();
        lua.sandbox(true).map_err(|e| {
            EngineError::new(
                "E054",
                format!("sandbox de eval: {e}"),
                "erro interno da VM",
            )
        })?;
        lua.set_memory_limit(self.memory_limit).map_err(|e| {
            EngineError::new(
                "E054",
                format!("limite de memória do eval falhou: {e}"),
                "reduza [script] memory_limit_kib",
            )
        })?;
        let last_error = Arc::new(Mutex::new(None));
        let pending_scene = self.pending_scene.clone();
        let current: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
        let in_draw = Arc::new(AtomicBool::new(false));
        bindings::install(
            &lua,
            bindings::Shared {
                world: self.world.clone(),
                rng: self.rng.clone(),
                commands: self.commands.clone(),
                registry: self.registry.clone(),
                input: self.input.clone(),
                last_error: last_error.clone(),
                in_draw,
                bus: self.bus.clone(),
                pending_scene,
                current,
                juice: self.juice.clone(),
                audio: self.audio.clone(),
            },
        )
        .map_err(|e| {
            EngineError::new(
                "E054",
                format!("bindings de eval: {e}"),
                "erro interno da VM de eval",
            )
        })?;
        let budget = Arc::new(AtomicU64::new(0));
        {
            let budget = budget.clone();
            lua.set_interrupt(move |_| {
                if budget.fetch_add(1, Ordering::Relaxed) > crate::INTERRUPT_BUDGET {
                    return Err(mlua::Error::external(
                        "eval excedeu o orçamento de instruções",
                    ));
                }
                Ok(VmState::Continue)
            });
        }
        let source = eval_source(code);
        let result = lua
            .load(&source)
            .set_name("eval.luau")
            .eval::<LuaValue>()
            .map_err(|e| lua_host_eval_error(last_error, e));
        result.and_then(|value| lua_to_api(&value, 0))
    }

    /// Passo incremental de GC no fim do frame (orçamento fixo baixo).
    pub fn gc_step(&self) -> Result<(), EngineError> {
        self.lua.gc_step_kbytes(4).map(|_| ()).map_err(|e| {
            EngineError::new(
                "E050",
                format!("GC do Luau falhou: {e}"),
                "reduza alocações por frame no script",
            )
        })
    }

    /// Executa um plugin em VM sandbox com `project.read` mediado por
    /// permissão (fs = none|project). O plugin não recebe io/os/rede.
    pub fn run_plugin(
        &self,
        entry: &std::path::Path,
        plugin_name: &str,
        allow_project_fs: bool,
    ) -> Result<(), EngineError> {
        crate::plugins::run(self, entry, plugin_name, allow_project_fs)
    }
}

/// Expressão simples vira `return (...)`; statements rodam como estão.
fn eval_source(code: &str) -> String {
    let trimmed = code.trim();
    if trimmed.starts_with("return")
        || trimmed.starts_with("local")
        || trimmed.contains('\n')
        || trimmed.contains(';')
    {
        return format!("--!strict\n{trimmed}");
    }
    // Atribuição (`x = 1`, `a.b = 2`) não pode ser embrulhada em return.
    if looks_like_assignment(trimmed) {
        return format!("--!strict\n{trimmed}");
    }
    format!("--!strict\nreturn ({trimmed})")
}

fn looks_like_assignment(code: &str) -> bool {
    let mut chars = code.chars().peekable();
    let mut saw_ident = false;
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric()
            || c == '_'
            || c == '.'
            || c == '['
            || c == ']'
            || c == '"'
            || c == '\''
        {
            saw_ident = true;
            continue;
        }
        if c == '=' {
            return saw_ident && !matches!(chars.peek(), Some('='));
        }
        if c == ' ' || c == '\t' {
            continue;
        }
        return false;
    }
    false
}

fn lua_host_eval_error(last_error: Arc<Mutex<Option<EngineError>>>, e: mlua::Error) -> EngineError {
    if matches!(e, mlua::Error::MemoryError(_)) {
        return crate::errors::memory_error(
            "eval.luau",
            crate::errors::source_line(&format!("{e}")),
        );
    }
    if let Some(err) = last_error.lock().expect("poisoned").take() {
        return err;
    }
    let msg = format!("{e}");
    let first = msg.lines().next().unwrap_or(&msg);
    EngineError::new(
        "E054",
        format!("erro de eval: {first}"),
        "corrija o código do eval; o estado anterior foi preservado",
    )
    .at("eval.luau", 0)
}

fn lua_to_api(value: &LuaValue, depth: usize) -> Result<ApiValue, EngineError> {
    if depth > 8 {
        return Err(EngineError::new(
            "E054",
            "resultado do eval é profundo demais",
            "retorne um escalar ou tabela rasa",
        ));
    }
    Ok(match value {
        LuaValue::Nil => ApiValue::s("nil"),
        LuaValue::Boolean(v) => ApiValue::Bool(*v),
        LuaValue::Integer(v) => ApiValue::Int(*v),
        LuaValue::Number(v) => ApiValue::s(format_number(*v)),
        LuaValue::String(s) => ApiValue::s(s.to_str().map(|v| v.to_string()).unwrap_or_default()),
        LuaValue::Table(table) => {
            let mut entries: Vec<(String, ApiValue)> = Vec::new();
            for pair in table.pairs::<LuaValue, LuaValue>() {
                let (k, v) = pair.map_err(|e| {
                    EngineError::new(
                        "E054",
                        format!("tabela do eval: {e}"),
                        "retorne dados simples",
                    )
                })?;
                let key = match &k {
                    LuaValue::String(s) => s.to_str().map(|v| v.to_string()).unwrap_or_default(),
                    LuaValue::Integer(i) => i.to_string(),
                    LuaValue::Number(n) => format_number(*n),
                    _ => continue,
                };
                entries.push((key, lua_to_api(&v, depth + 1)?));
            }
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            ApiValue::map(entries)
        }
        LuaValue::Function(_)
        | LuaValue::Thread(_)
        | LuaValue::UserData(_)
        | LuaValue::LightUserData(_) => {
            return Err(EngineError::new(
                "E054",
                "eval retornou valor não serializável",
                "retorne boolean, número, texto, nil ou tabela simples",
            ));
        }
        // Variantes futuras do mlua: string de forma estável.
        other => ApiValue::s(format!("{other:?}")),
    })
}

fn format_number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}
