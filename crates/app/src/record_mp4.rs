//! MP4 opcional via ffmpeg externo (ENG-08-08-S02): ausência/falha do codec
//! informa a dependência com correção e nunca impede GIF/screenshot/replay;
//! temporários próprios são sempre limpos.
use std::path::{Path, PathBuf};
use std::process::Command;

use api::EngineError;
use gfx::Palette;

use crate::record::record_err;

pub fn encoder_name() -> String {
    std::env::var("ENGINE_FFMPEG").unwrap_or_else(|_| "ffmpeg".to_string())
}

fn probe(encoder: &str) -> bool {
    Command::new(encoder)
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn encode_mp4(
    out: &Path,
    width: usize,
    height: usize,
    fps: u32,
    frames: &[Vec<u8>],
    palette: &Palette,
) -> Result<(), EngineError> {
    encode_mp4_with(out, width, height, fps, frames, palette, &encoder_name())
}

pub(crate) fn encode_mp4_with(
    out: &Path,
    width: usize,
    height: usize,
    fps: u32,
    frames: &[Vec<u8>],
    palette: &Palette,
    encoder: &str,
) -> Result<(), EngineError> {
    if frames.is_empty() {
        return Err(record_err("sem frames para MP4"));
    }
    if !probe(encoder) {
        return Err(EngineError::new(
            "E165",
            format!("codec MP4 indisponível: '{encoder}' não encontrado/executável"),
            "instale ffmpeg (ou defina ENGINE_FFMPEG) e tente de novo; use .gif como fallback sem codec",
        ));
    }
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| record_err(format!("não consegui criar {}: {e}", parent.display())))?;
    }
    let temp_dir = out
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!(".record-tmp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| record_err(format!("não consegui criar temporários: {e}")))?;
    let result = encode_in_temp(out, width, height, fps, frames, palette, encoder, &temp_dir);
    let _ = std::fs::remove_dir_all(&temp_dir);
    result
}

#[allow(clippy::too_many_arguments)]
fn encode_in_temp(
    out: &Path,
    width: usize,
    height: usize,
    fps: u32,
    frames: &[Vec<u8>],
    palette: &Palette,
    encoder: &str,
    temp_dir: &Path,
) -> Result<(), EngineError> {
    for (index, frame) in frames.iter().enumerate() {
        gfx::write_indexed_png(
            width,
            height,
            frame,
            palette,
            &temp_dir.join(format!("frame_{index:05}.png")),
        )?;
    }
    let temp_out = temp_mp4_path(out);
    let _ = std::fs::remove_file(&temp_out);
    let status = Command::new(encoder)
        .args([
            "-y",
            "-loglevel",
            "error",
            "-framerate",
            &fps.to_string(),
            "-i",
        ])
        .arg(temp_dir.join("frame_%05d.png"))
        .args([
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(&temp_out)
        .output()
        .map_err(|e| {
            EngineError::new(
                "E165",
                format!("falha ao executar encoder '{encoder}': {e}"),
                "instale ffmpeg (ou defina ENGINE_FFMPEG) ou exporte .gif",
            )
        })?;
    if !status.status.success() {
        let _ = std::fs::remove_file(&temp_out);
        let stderr = String::from_utf8_lossy(&status.stderr);
        let tail: String = stderr
            .chars()
            .rev()
            .take(180)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        return Err(EngineError::new(
            "E165",
            format!("encoder MP4 falhou: {}", tail.trim()),
            "verifique o ffmpeg/libx264 ou exporte .gif; screenshots e replay continuam disponíveis",
        ));
    }
    if let Err(e) = std::fs::rename(&temp_out, out) {
        let _ = std::fs::remove_file(&temp_out);
        return Err(record_err(format!(
            "não consegui publicar {}: {e}",
            out.display()
        )));
    }
    Ok(())
}

pub(crate) fn temp_mp4_path(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("record.mp4");
    out.with_file_name(format!(".{name}.{}.tmp.mp4", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_codec_is_structured_and_leaves_no_temp_dir() {
        let dir = std::env::temp_dir().join(format!("genflust-mp4-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("clip.mp4");
        let err = encode_mp4_with(
            &out,
            2,
            1,
            30,
            &[vec![1, 2]],
            &Palette::default(),
            "genflust_encoder_absent_xyz",
        )
        .unwrap_err();
        assert_eq!(err.code, "E165");
        assert!(err.fix.contains("gif"));
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("record-tmp"))
            .collect();
        assert!(leftovers.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
