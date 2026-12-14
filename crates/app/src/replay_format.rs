//! Formato do transcript de replay (`inputs.toon`): cabeçalho seed/frames/hash
//! e tabela uniforme `inputs[N]{frame,key,action}`. O decoder é o de
//! referência do encoder TOON (R12).

use std::fs;
use std::path::Path;

use api::{EngineError, Formatter, Value};
use fmt_toon::Toon;
use input::InputEvent;

#[derive(Debug, Clone)]
pub struct Transcript {
    pub seed: u64,
    pub frames: u64,
    pub hash: Option<u64>,
    pub events: Vec<InputEvent>,
}

/// Lê e valida o transcript TOON.
pub fn load(path: &Path) -> Result<Transcript, EngineError> {
    let text = fs::read_to_string(path).map_err(|e| io_error("ler transcript", path, e))?;
    parse(&text, path)
}

fn parse(text: &str, path: &Path) -> Result<Transcript, EngineError> {
    let mut seed = None;
    let mut frames = None;
    let mut hash = None;
    let mut declared = None;
    let mut events: Vec<InputEvent> = Vec::new();
    let mut in_table = false;

    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        if !in_table {
            if let Some(value) = line.strip_prefix("seed:") {
                seed = Some(parse_u64(value.trim(), path, line_no, "seed")?);
            } else if let Some(value) = line.strip_prefix("frames:") {
                frames = Some(parse_u64(value.trim(), path, line_no, "frames")?);
            } else if let Some(value) = line.strip_prefix("hash:") {
                let value = value.trim();
                hash = Some(u64::from_str_radix(value, 16).map_err(|_| {
                    bad(
                        path,
                        line_no,
                        format!("hash hexadecimal inválido: {value}"),
                        "use o hash de 16 dígitos gravado por engine run --record",
                    )
                })?);
            } else if line.starts_with("inputs[") {
                declared = Some(parse_table_header(line, path, line_no)?);
                in_table = true;
            } else {
                return Err(bad(
                    path,
                    line_no,
                    format!("linha desconhecida no transcript: {line}"),
                    "use o formato gerado por engine run --record",
                ));
            }
            continue;
        }
        let fields: Vec<&str> = line.trim().split(',').collect();
        if fields.len() != 3 {
            return Err(bad(
                path,
                line_no,
                format!("linha de input inválida: {line}"),
                "cada linha tem frame,key,action",
            ));
        }
        let frame = parse_u64(fields[0].trim(), path, line_no, "frame")?;
        let key = fields[1].trim();
        validate_key(key, path, line_no)?;
        let down = match fields[2].trim() {
            "down" => true,
            "up" => false,
            other => {
                return Err(bad(
                    path,
                    line_no,
                    format!("ação inválida: {other}"),
                    "use down ou up",
                ));
            }
        };
        events.push(InputEvent {
            frame,
            key: key.to_string(),
            down,
        });
    }

    let seed = seed.ok_or_else(|| missing(path, "seed"))?;
    let frames = frames.ok_or_else(|| missing(path, "frames"))?;
    let declared = declared.ok_or_else(|| missing(path, "inputs[N]{frame,key,action}:"))?;
    if declared != events.len() {
        return Err(bad(
            path,
            0,
            format!("tabela declara {declared} inputs, mas há {}", events.len()),
            "regere o transcript com engine run --record",
        ));
    }
    if events.iter().any(|event| event.frame >= frames) {
        return Err(bad(
            path,
            0,
            "input fora do total de frames",
            "ajuste frames ou remova o evento",
        ));
    }
    if events.windows(2).any(|pair| pair[0].frame > pair[1].frame) {
        return Err(bad(
            path,
            0,
            "inputs fora de ordem de frame",
            "ordene por frame antes do replay",
        ));
    }
    Ok(Transcript {
        seed,
        frames,
        hash,
        events,
    })
}

/// Serializa o transcript no mesmo TOON que o decoder de referência lê.
pub fn encode(
    seed: u64,
    frames: u64,
    hash: u64,
    events: &[InputEvent],
) -> Result<String, EngineError> {
    let mut rows = Vec::with_capacity(events.len());
    for event in events {
        validate_key(&event.key, Path::new("<transcript>"), 0)?;
        if event.frame >= frames {
            return Err(EngineError::new(
                "E108",
                format!("evento no frame {} fora do total {frames}", event.frame),
                "grave novamente ou ajuste frames",
            ));
        }
        rows.push(vec![
            Value::s(event.frame.to_string()),
            Value::s(event.key.clone()),
            Value::s(if event.down { "down" } else { "up" }),
        ]);
    }
    let value = Value::map(vec![
        ("seed".into(), Value::s(seed.to_string())),
        ("frames".into(), Value::s(frames.to_string())),
        ("hash".into(), Value::s(format!("{hash:016x}"))),
        (
            "inputs".into(),
            Value::table(vec!["frame".into(), "key".into(), "action".into()], rows),
        ),
    ]);
    Ok(Toon.format("", &value))
}

fn parse_table_header(line: &str, path: &Path, line_no: usize) -> Result<usize, EngineError> {
    let rest = line
        .strip_prefix("inputs[")
        .and_then(|rest| rest.strip_suffix("]{frame,key,action}:"))
        .ok_or_else(|| {
            bad(
                path,
                line_no,
                format!("cabeçalho de inputs inválido: {line}"),
                "use inputs[N]{frame,key,action}:",
            )
        })?;
    rest.parse().map_err(|_| {
        bad(
            path,
            line_no,
            format!("N inválido em inputs[{rest}]"),
            "use a contagem real de linhas",
        )
    })
}

fn parse_u64(value: &str, path: &Path, line_no: usize, field: &str) -> Result<u64, EngineError> {
    value.parse().map_err(|_| {
        bad(
            path,
            line_no,
            format!("{field} inválido: {value}"),
            "use um inteiro decimal sem sinal",
        )
    })
}

fn validate_key(key: &str, path: &Path, line_no: usize) -> Result<(), EngineError> {
    let valid = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if valid {
        Ok(())
    } else {
        Err(bad(
            path,
            line_no,
            format!("tecla inválida no transcript: {key:?}"),
            "use nomes canônicos de tecla (a-z, 0-9, _ . -)",
        ))
    }
}

fn missing(path: &Path, field: &str) -> EngineError {
    EngineError::new(
        "E108",
        format!("transcript sem {field}: {}", path.display()),
        "use o formato gerado por engine run --record",
    )
    .at(path.display().to_string(), 0)
}

fn bad(path: &Path, line: usize, msg: impl Into<String>, fix: &str) -> EngineError {
    EngineError::new("E108", msg, fix).at(path.display().to_string(), line)
}

fn io_error(context: &str, path: &Path, error: std::io::Error) -> EngineError {
    EngineError::new(
        "E108",
        format!("{context} {}: {error}", path.display()),
        "verifique o caminho e as permissões do transcript",
    )
    .at(path.display().to_string(), 0)
}

#[cfg(test)]
mod tests {
    use super::{encode, load};
    use input::InputEvent;

    fn temp(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("genflust-replay-{}-{tag}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn transcript_roundtrip() {
        let dir = temp("roundtrip");
        let path = dir.join("inputs.toon");
        let events = vec![
            InputEvent {
                frame: 0,
                key: "right".into(),
                down: true,
            },
            InputEvent {
                frame: 2,
                key: "right".into(),
                down: false,
            },
        ];
        let text = encode(42, 4, 0x00ab_cdef, &events).unwrap();
        assert!(text.contains("inputs[2]{frame,key,action}:"));
        std::fs::write(&path, &text).unwrap();
        let parsed = load(&path).unwrap();
        assert_eq!(parsed.seed, 42);
        assert_eq!(parsed.frames, 4);
        assert_eq!(parsed.hash, Some(0x00ab_cdef));
        assert_eq!(parsed.events, events);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn invalid_transcript_is_structured() {
        let dir = temp("invalid");
        let path = dir.join("inputs.toon");
        std::fs::write(
            &path,
            "seed: 1\nframes: 2\ninputs[1]{frame,key,action}:\n  5,bad/x,down\n",
        )
        .unwrap();
        let err = load(&path).unwrap_err();
        assert_eq!(err.code, "E108");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_file_is_structured() {
        let err = load(std::path::Path::new("definitely/not/here.toon")).unwrap_err();
        assert_eq!(err.code, "E108");
    }
}
