//! MCP JSON-RPC 2.0 protocol over stdio: initialize, ping, tools/*,
//! resources/*, prompts/*. Single JSON responses per line; logs only stderr.
use std::io::{BufRead, Read, Write};

/// Teto de uma linha JSON-RPC: acima disso a linha e drenada e o servidor
/// responde erro estruturado, sem alocar memoria sem limite.
pub const MAX_LINE_BYTES: usize = 4 * 1024 * 1024;

use api::{EngineError, Formatter, Value};
use fmt_toon::Toon;
use serde_json::{Value as Json, json};

use crate::McpBackend;
use crate::prompts::{prompt_text, prompts_json};
use crate::resources::resources_json_for;
use crate::tools::{BUILTIN_TOOLS, PROTOCOL_VERSION, PluginTool, tools_json};

pub fn serve(
    backend: &mut dyn McpBackend,
    mut input: impl BufRead,
    mut output: impl Write,
) -> Result<(), EngineError> {
    let mut client_id = String::new();
    loop {
        let mut raw_bytes: Vec<u8> = Vec::new();
        let read = {
            let mut limited = (&mut input).take(MAX_LINE_BYTES as u64 + 1);
            limited.read_until(b'\n', &mut raw_bytes).map_err(io_err)?
        };
        if read == 0 {
            return Ok(());
        }
        if raw_bytes.len() > MAX_LINE_BYTES {
            drain_line(&mut input)?;
            let response = error_response(
                Json::Null,
                -32600,
                &format!("linha JSON-RPC excede o limite de {MAX_LINE_BYTES} bytes"),
            );
            write_line(&mut output, &response)?;
            continue;
        }
        let Ok(line) = std::str::from_utf8(&raw_bytes) else {
            let response = error_response(Json::Null, -32700, "JSON inválido: UTF-8 inválido");
            write_line(&mut output, &response)?;
            continue;
        };
        if line.trim().is_empty() {
            continue;
        }
        let raw = prepare_line(line.trim_end(), &mut client_id);
        if let Some(response) = handle_message(&raw, backend) {
            write_line(&mut output, &response)?;
        }
    }
}

fn write_line(output: &mut impl Write, response: &str) -> Result<(), EngineError> {
    output
        .write_all(response.as_bytes())
        .and_then(|_| output.write_all(b"\n"))
        .and_then(|_| output.flush())
        .map_err(io_err)
}

/// Descarta o resto de uma linha grande demais sem guardar em memória.
fn drain_line(input: &mut impl BufRead) -> Result<(), EngineError> {
    loop {
        let buf = input.fill_buf().map_err(io_err)?;
        if buf.is_empty() {
            return Ok(());
        }
        if let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            input.consume(pos + 1);
            return Ok(());
        }
        let len = buf.len();
        input.consume(len);
    }
}

/// Track client identity from initialize and inject it into tool arguments so
/// two MCP consumers keep independent cursors/baselines/tasks on the server.
fn prepare_line(raw: &str, client_id: &mut String) -> String {
    let Ok(mut request) = serde_json::from_str::<Json>(raw) else {
        return raw.to_string();
    };
    let method = request
        .get("method")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_string();
    if method == "initialize" {
        if let Some(name) = request
            .pointer("/params/clientInfo/name")
            .and_then(Json::as_str)
            .or_else(|| {
                request
                    .pointer("/params/client/name")
                    .and_then(Json::as_str)
            })
        {
            *client_id = name.chars().take(48).collect();
        }
    } else if method == "tools/call" {
        let client = if client_id.is_empty() {
            "default".to_string()
        } else {
            client_id.clone()
        };
        if let Some(params) = request.get_mut("params").and_then(Json::as_object_mut) {
            let args = params
                .entry("arguments".to_string())
                .or_insert_with(|| json!({}));
            if let Some(obj) = args.as_object_mut() {
                obj.entry("client".to_string()).or_insert(json!(client));
            } else {
                *args = json!({"client": client, "value": args.clone()});
            }
        }
    }
    request.to_string()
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
    // Notifications (initialized, cancelled, ...): never respond.
    let id = request.get("id").cloned()?;
    let method = request.get("method").and_then(Json::as_str).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
    let result = match method {
        "initialize" => {
            let info = backend.session_info();
            Ok(json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {
                    "tools": {"listChanged": false},
                    "resources": {"subscribe": false, "listChanged": false},
                    "prompts": {"listChanged": false}
                },
                "serverInfo": {"name": "genflust-engine", "version": info.version},
                "session": {
                    "apiVersion": info.api_version,
                    "capabilities": info.capabilities
                }
            }))
        }
        "ping" => Ok(json!({})),
        "shutdown" => Ok(Json::Null),
        "tools/list" => Ok(json!({"tools": tools_json(&backend.plugin_tools())})),
        "tools/call" => call_tool(&params, backend),
        "resources/list" => {
            let info = backend.session_info();
            Ok(json!({"resources": resources_json_for(&backend.plugin_resources(), &info)}))
        }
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

fn known_tool(name: &str, backend: &dyn McpBackend) -> bool {
    BUILTIN_TOOLS.contains(&name)
        || backend
            .plugin_tools()
            .iter()
            .any(|t: &PluginTool| t.name == name)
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

fn read_resource(params: &Json, backend: &mut dyn McpBackend) -> Result<Json, (i64, String)> {
    let uri = params
        .get("uri")
        .and_then(Json::as_str)
        .ok_or((-32602, "resources/read exige params.uri".to_string()))?;
    match backend.read_resource(uri) {
        Ok(text) => {
            let info = backend.session_info();
            let caps = if info.capabilities.is_empty() {
                "none".to_string()
            } else {
                info.capabilities.join(",")
            };
            let body = format!(
                "# mcp resource version={} api={} caps={}\n{}",
                info.version, info.api_version, caps, text
            );
            Ok(json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "text/plain",
                    "text": body,
                    "version": info.version,
                    "capabilities": caps
                }],
                "version": info.version,
                "capabilities": info.capabilities
            }))
        }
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
