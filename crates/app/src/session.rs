//! Serviço local de sessão persistente (ENGINE_VISION2 §4.10/ENG-04-03):
//! sessão em memória com operações agendadas em fronteiras de tick, pausa
//! recuperável, encerramento com snapshot em `out/session.toml`. Transporte e
//! protocolo tipado ficam em `session_wire.rs`.

use std::path::{Path, PathBuf};

use api::EngineError;

use crate::Project;

#[path = "session_wire.rs"]
mod wire;
pub use wire::{LocalServer, Request, Response, SessionError, request};

use wire::api_to_json;

pub const PROTOCOL_VERSION: u32 = 1;
pub const SESSION_FILE: &str = "out/session.toml";

/// Sessão em memória: toda operação acontece entre ticks (barreira lógica).
pub struct Session {
    pub project: Project,
    root: PathBuf,
    paused: Option<SessionError>,
}

impl Session {
    pub fn open(root: &Path, seed: u64) -> Result<Self, EngineError> {
        let project = Project::build(root, seed)?;
        Ok(Self {
            project,
            root: root.to_path_buf(),
            paused: None,
        })
    }

    /// Recupera de `out/session.toml` (ou inicia limpa se ainda não existe).
    pub fn recover_from(root: &Path, seed: u64) -> Result<Self, EngineError> {
        let mut session = Self::open(root, seed)?;
        let path = root.join(SESSION_FILE);
        if path.is_file() {
            session.project.restore_file(&path)?;
        }
        Ok(session)
    }

    pub fn paused(&self) -> bool {
        self.paused.is_some()
    }

    pub fn capabilities(&self) -> Vec<String> {
        let mut caps = vec![
            "eval".into(),
            "reload".into(),
            "snapshot".into(),
            "tick".into(),
        ];
        if cfg!(feature = "desktop") {
            caps.push("window".into());
        }
        caps
    }

    pub fn handle(&mut self, req: Request) -> Response {
        let result = self.dispatch(&req);
        match result {
            Ok(value) => Response {
                ok: true,
                protocol: PROTOCOL_VERSION,
                frame: self.project.clock.frame,
                hash: format!("{:016x}", self.project.frame_hash),
                capabilities: self.capabilities(),
                value,
                error: None,
            },
            Err(err) => {
                if !matches!(req, Request::Eval { .. }) {
                    self.paused = Some(SessionError {
                        code: err.code.to_string(),
                        msg: err.msg.clone(),
                        fix: err.fix.clone(),
                    });
                }
                Response {
                    ok: false,
                    protocol: PROTOCOL_VERSION,
                    frame: self.project.clock.frame,
                    hash: format!("{:016x}", self.project.frame_hash),
                    capabilities: self.capabilities(),
                    value: None,
                    error: Some(SessionError {
                        code: err.code.to_string(),
                        msg: err.msg,
                        fix: err.fix,
                    }),
                }
            }
        }
    }

    fn dispatch(&mut self, req: &Request) -> Result<Option<serde_json::Value>, EngineError> {
        if self.paused.is_some()
            && !matches!(
                req,
                Request::Hello | Request::State | Request::Reload | Request::Shutdown
            )
        {
            let err = self.paused.clone().expect("checked");
            return Err(EngineError::new(
                "E138",
                format!("sessão pausada após falha: {}: {}", err.code, err.msg),
                "corrija o código e envie reload (ou encerre e recupere do snapshot)",
            ));
        }
        match req {
            Request::Hello => Ok(Some(serde_json::json!({
                "protocol": PROTOCOL_VERSION,
                "capabilities": self.capabilities(),
            }))),
            Request::Tick { frames } => {
                let backup = self.project.snapshot()?;
                if let Err(err) = self.project.run_frames(*frames) {
                    let _ = self.project.restore(&backup);
                    return Err(err);
                }
                Ok(None)
            }
            Request::State => Ok(Some(serde_json::json!({
                "frame": self.project.clock.frame,
                "hash": format!("{:016x}", self.project.frame_hash),
                "scene": self.project.scene,
                "entities": self.project.world.lock().expect("poisoned").active().len(),
                "paused": self.paused.is_some(),
            }))),
            Request::Eval { code } => {
                let value = self.project.eval(code)?;
                Ok(Some(api_to_json(&value)))
            }
            Request::Reload => {
                self.project.hot_reload()?;
                self.paused = None;
                Ok(None)
            }
            Request::Snapshot { path } => {
                let path = validate_rel(path)?;
                self.project.save_snapshot(&self.root.join(path))?;
                Ok(None)
            }
            Request::Shutdown => {
                let path = self.root.join(SESSION_FILE);
                self.project.save_snapshot(&path)?;
                Ok(None)
            }
        }
    }
}

fn validate_rel(path: &str) -> Result<PathBuf, EngineError> {
    let p = Path::new(path);
    if path.is_empty()
        || p.is_absolute()
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(EngineError::new(
            "E023",
            format!("caminho fora do projeto: {path}"),
            "use caminho relativo dentro do projeto (ex.: out/snap.toml)",
        ));
    }
    Ok(p.to_path_buf())
}
