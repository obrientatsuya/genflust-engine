//! Captura ao vivo de inputs (ENG-02-07): grava cada transição em JSONL no
//! frame do tick e, ao encerrar, converte a sessão para `inputs.toon`.
//! A simulação não lê o arquivo; a captura é só observação (R9).

use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use api::{EngineError, Value};
use input::{InputEvent, InputState};

use crate::replay_format;

pub struct Capture {
    input: Arc<Mutex<InputState>>,
    seed: u64,
    toon: PathBuf,
    jsonl: PathBuf,
    file: BufWriter<File>,
    events: Vec<InputEvent>,
}

impl Capture {
    pub fn start(
        input: Arc<Mutex<InputState>>,
        seed: u64,
        toon: &Path,
    ) -> Result<Self, EngineError> {
        let jsonl = toon.with_extension("jsonl");
        if let Some(parent) = jsonl.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| io_error("criar diretório do replay", parent, e))?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&jsonl)
            .map_err(|e| io_error("abrir JSONL do replay", &jsonl, e))?;
        input.lock().expect("poisoned").start_recording();
        Ok(Self {
            input,
            seed,
            toon: toon.to_path_buf(),
            jsonl,
            file: BufWriter::new(file),
            events: Vec::new(),
        })
    }

    /// Drena os eventos do último frame para o JSONL (chamado a cada tick).
    pub fn flush(&mut self) -> Result<(), EngineError> {
        let events = self.input.lock().expect("poisoned").drain_recorded();
        for event in events {
            let line = fmt_json::line(&Value::map(vec![
                ("frame".into(), Value::s(event.frame.to_string())),
                ("key".into(), Value::s(event.key.clone())),
                (
                    "action".into(),
                    Value::s(if event.down { "down" } else { "up" }),
                ),
            ]));
            self.file
                .write_all(line.as_bytes())
                .and_then(|()| self.file.write_all(b"\n"))
                .map_err(|e| io_error("gravar JSONL do replay", &self.jsonl, e))?;
            self.events.push(event);
        }
        self.file
            .flush()
            .map_err(|e| io_error("flush do JSONL do replay", &self.jsonl, e))
    }

    /// Finaliza a sessão e grava `inputs.toon` com seed/frames/hash.
    pub fn finish(mut self, frames: u64, hash: u64) -> Result<(), EngineError> {
        self.flush()?;
        self.input.lock().expect("poisoned").stop_recording();
        let text = replay_format::encode(self.seed, frames, hash, &self.events)?;
        if let Some(parent) = self.toon.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| io_error("criar diretório do transcript", parent, e))?;
        }
        fs::write(&self.toon, text).map_err(|e| io_error("gravar transcript", &self.toon, e))
    }
}

fn io_error(context: &str, path: &Path, error: std::io::Error) -> EngineError {
    EngineError::new(
        "E108",
        format!("{context} {}: {error}", path.display()),
        "verifique o caminho e as permissões de out/",
    )
    .at(path.display().to_string(), 0)
}
