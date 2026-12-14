//! Protocolo JSONL e transporte local loopback do serviço de sessão
//! (ENG-04-03): requisições tipadas versionadas, servidor sequencial em
//! fronteiras de tick e cliente síncrono para wrappers/testes.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};

use api::{EngineError, Value};
use serde::{Deserialize, Serialize};

use super::Session;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Hello,
    Tick { frames: u64 },
    State,
    Eval { code: String },
    Reload,
    Snapshot { path: String },
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionError {
    pub code: String,
    pub msg: String,
    pub fix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub ok: bool,
    pub protocol: u32,
    pub frame: u64,
    pub hash: String,
    pub capabilities: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<SessionError>,
}

pub(crate) fn api_to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Str(s) => serde_json::Value::String(s.clone()),
        Value::Int(i) => serde_json::json!(i),
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Table { fields, rows } => {
            let arr: Vec<serde_json::Value> = rows
                .iter()
                .map(|row| {
                    let mut map = serde_json::Map::new();
                    for (idx, field) in fields.iter().enumerate() {
                        if let Some(v) = row.get(idx) {
                            map.insert(field.clone(), api_to_json(v));
                        }
                    }
                    serde_json::Value::Object(map)
                })
                .collect();
            serde_json::Value::Array(arr)
        }
        Value::Map(items) => {
            let mut map = serde_json::Map::new();
            for (k, v) in items {
                map.insert(k.clone(), api_to_json(v));
            }
            serde_json::Value::Object(map)
        }
    }
}

/// Servidor local loopback (JSONL): aceita conexões e processa requisições
/// sequencialmente na fronteira de tick; encerra no `Shutdown`.
pub struct LocalServer {
    listener: TcpListener,
    pub addr: SocketAddr,
}

impl LocalServer {
    pub fn bind() -> Result<Self, EngineError> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| {
            EngineError::new(
                "E137",
                format!("não consegui abrir transporte local: {e}"),
                "verifique portas loopback locais e permissões",
            )
        })?;
        let addr = listener.local_addr().map_err(|e| {
            EngineError::new(
                "E137",
                format!("não consegui obter endereço local: {e}"),
                "tente novamente",
            )
        })?;
        Ok(Self { listener, addr })
    }

    /// Serve requisições JSONL até `Shutdown` ou `max_requests`.
    pub fn serve(&self, session: &mut Session, max_requests: usize) -> Result<usize, EngineError> {
        let mut handled = 0usize;
        while handled < max_requests {
            let (stream, _) = self.listener.accept().map_err(|e| {
                EngineError::new(
                    "E137",
                    format!("falha no aceite local: {e}"),
                    "reinicie o serviço de sessão",
                )
            })?;
            let mut writer = stream.try_clone().map_err(transport_err)?;
            let reader = BufReader::new(stream);
            for line in reader.lines() {
                let line = line.map_err(transport_err)?;
                if line.trim().is_empty() {
                    continue;
                }
                let request: Request = serde_json::from_str(&line).map_err(|e| {
                    EngineError::new(
                        "E136",
                        format!("requisição de sessão inválida: {e}"),
                        "envie JSONL conforme o protocolo (ex.: {\"op\":\"hello\"})",
                    )
                })?;
                let shutdown = matches!(request, Request::Shutdown);
                let response = session.handle(request);
                let text = serde_json::to_string(&response).map_err(|e| {
                    EngineError::new(
                        "E136",
                        format!("falha ao serializar resposta: {e}"),
                        "verifique o valor retornado",
                    )
                })?;
                writer
                    .write_all(text.as_bytes())
                    .and_then(|_| writer.write_all(b"\n"))
                    .and_then(|_| writer.flush())
                    .map_err(transport_err)?;
                handled += 1;
                if shutdown || handled >= max_requests {
                    return Ok(handled);
                }
            }
        }
        Ok(handled)
    }
}

fn transport_err(e: std::io::Error) -> EngineError {
    EngineError::new(
        "E137",
        format!("erro de transporte local: {e}"),
        "verifique a conexão loopback e tente novamente",
    )
}

/// Cliente síncrono de uma requisição (usado por wrappers/testes).
pub fn request(addr: SocketAddr, request: &Request) -> Result<Response, EngineError> {
    let mut stream = TcpStream::connect(addr).map_err(transport_err)?;
    let line = serde_json::to_string(request).map_err(|e| {
        EngineError::new(
            "E136",
            format!("pedido inválido: {e}"),
            "verifique o pedido",
        )
    })?;
    stream
        .write_all(line.as_bytes())
        .and_then(|_| stream.write_all(b"\n"))
        .and_then(|_| stream.flush())
        .map_err(transport_err)?;
    let mut reader = BufReader::new(stream);
    let mut response_line = String::new();
    reader
        .read_line(&mut response_line)
        .map_err(transport_err)?;
    serde_json::from_str(&response_line).map_err(|e| {
        EngineError::new(
            "E136",
            format!("resposta de sessão inválida: {e}"),
            "confira a versão do protocolo",
        )
    })
}
