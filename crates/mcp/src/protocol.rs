//! Protocolo JSON-RPC 2.0 do MCP (stdio): initialize, ping, tools/*,
//! resources/*, prompts/*. Respostas únicas em JSON, logs só em stderr.

use std::io::{BufRead, Write};

use api::{EngineError, Formatter, Value};
use fmt_toon::Toon;
use serde_json::{Value as Json, json};

use crate::McpBackend;
use crate::tools::{
    PROTOCOL_VERSION, PluginTool, prompt_text, prompts_json, resources_json, tools_json,
};

pub fn serve(
    backend: &mut dyn McpBackend,
    mut input: impl BufRead,
    mut output: impl Write,
) -> Result<(), EngineError> {
    let mut line = String::new();
    loop {
        line.clear();
        let read = input.read_line(&mut line).map_err(io_err)?;
        if read == 0 {
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_message(line.trim_end(), backend) {
            output
                .write_all(response.as_bytes())
                .and_then(|_| output.write_all(b"\n"))
                .and_then(|_| output.flush())
                .map_err(io_err)?;
        }
    }
}

fn io_err(e: std::io::Error) -> EngineError {
    EngineError::new(
        "E144",
        format!("erro de transporte MCP: {e}"),
        "verifique stdin/stdout do servidor MCP",
    )
}

pub(crate) fn handle_message(raw: &str, backend: &mut dyn McpBackend) -> Option<String> {
    let request: Json = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            return Some(error_response(
                Json::Null,
                -32700,
                &format!("JSON inválido: {e}"),
            ));
        }
    };
    // Notificação (initialized, cancelled, ...): nunca responde.
    let id = request.get("id").cloned()?;
    let method = request.get("method").and_then(Json::as_str).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {
                "tools": {"listChanged": false},
                "resources": {"subscribe": false, "listChanged": false},
                "prompts": {"listChanged": false}
            },
            "serverInfo": {"name": "genflust-engine", "version": env!("CARGO_PKG_VERSION")}
        })),
        "ping" => Ok(json!({})),
        "shutdown" => Ok(Json::Null),
        "tools/list" => Ok(json!({"tools": tools_json(&backend.plugin_tools())})),
        "tools/call" => call_tool(&params, backend),
        "resources/list" => Ok(json!({"resources": resources_json(&backend.plugin_resources())})),
        "resources/read" => read_resource(&params, backend),
        "prompts/list" => Ok(json!({"prompts": prompts_json()})),
        "prompts/get" => prompt_get(&params),
        other => {
            return Some(error_response(
                id,
                -32601,
                &format!("método não encontrado: {other}"),
            ));
        }
    };
    match result {
        Ok(value) => Some(json!({"jsonrpc": "2.0", "id": id, "result": value}).to_string()),
        Err((code, msg)) => Some(error_response(id, code, &msg)),
    }
}

fn call_tool(params: &Json, backend: &mut dyn McpBackend) -> Result<Json, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Json::as_str)
        .ok_or((-32602, "tools/call exige params.name".to_string()))?;
    if !known_tool(name, backend) {
        return Err((-32602, format!("tool desconhecida: {name}")));
    }
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    match backend.call_tool(name, &args) {
        Ok(text) => Ok(json!({
            "content": [{"type": "text", "text": text}],
            "isError": false
        })),
        Err(err) => {
            let map = Value::map(vec![
                ("code".into(), Value::s(err.code)),
                ("file".into(), Value::s(&err.file)),
                ("line".into(), Value::i(err.line as i64)),
                ("msg".into(), Value::s(&err.msg)),
                ("fix".into(), Value::s(&err.fix)),
            ]);
            let text = Toon.format("error", &map);
            Ok(json!({
                "content": [{"type": "text", "text": text}],
                "isError": true
            }))
        }
    }
}

fn known_tool(name: &str, backend: &dyn McpBackend) -> bool {
    crate::BUILTIN_TOOLS.contains(&name)
        || backend
            .plugin_tools()
            .iter()
            .any(|t: &PluginTool| t.name == name)
}

fn read_resource(params: &Json, backend: &mut dyn McpBackend) -> Result<Json, (i64, String)> {
    let uri = params
        .get("uri")
        .and_then(Json::as_str)
        .ok_or((-32602, "resources/read exige params.uri".to_string()))?;
    match backend.read_resource(uri) {
        Ok(text) => Ok(json!({
            "contents": [{"uri": uri, "mimeType": "text/plain", "text": text}]
        })),
        Err(err) => Err((-32602, format!("{}: {}", err.code, err.msg))),
    }
}

fn prompt_get(params: &Json) -> Result<Json, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Json::as_str)
        .ok_or((-32602, "prompts/get exige params.name".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let Some(text) = prompt_text(name, &args) else {
        return Err((-32602, format!("prompt desconhecido: {name}")));
    };
    Ok(json!({
        "description": format!("receita {name}"),
        "messages": [{"role": "user", "content": {"type": "text", "text": text}}]
    }))
}

fn error_response(id: Json, code: i64, msg: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code, "message": msg}
    })
    .to_string()
}
