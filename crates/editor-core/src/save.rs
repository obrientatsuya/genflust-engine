//! Escrita atômica PNG + TOML (ENG-07-11-S02): ambos os temporários são
//! gravados antes da publicação; `image_hash` no sidecar impede que um par
//! inconsistente seja aceito como versão válida (E155).
use std::path::{Path, PathBuf};

use api::EngineError;

fn io_err(path: &Path, e: std::io::Error, what: &str) -> EngineError {
    EngineError::new(
        "E158",
        format!("{what} {}: {e}", path.display()),
        "verifique permissões de escrita e espaço em disco",
    )
}

pub(crate) fn temp_path(target: &Path, tag: &str) -> PathBuf {
    let name = target.file_name().and_then(|n| n.to_str()).unwrap_or("tmp");
    let temp = format!(".{name}.{tag}.{}.tmp", std::process::id());
    target.with_file_name(temp)
}

/// Grava um arquivo via temporário + rename na mesma pasta.
pub(crate) fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e, "não consegui criar"))?;
    }
    let temp = temp_path(target, "atomic");
    std::fs::write(&temp, bytes).map_err(|e| io_err(&temp, e, "não consegui escrever"))?;
    if let Err(e) = std::fs::rename(&temp, target) {
        let _ = std::fs::remove_file(&temp);
        return Err(io_err(target, e, "não consegui publicar"));
    }
    Ok(())
}

/// Publica par PNG+TOML depois de ambos os temporários existirem.
/// `fail_after_first` existe para testar falha no meio (par não vira válido).
pub(crate) fn publish_pair(
    png_path: &Path,
    png_bytes: &[u8],
    toml_path: &Path,
    toml_bytes: &[u8],
    fail_after_first: bool,
) -> Result<(), EngineError> {
    if let Some(parent) = png_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e, "não consegui criar"))?;
    }
    let png_tmp = temp_path(png_path, "pair");
    let toml_tmp = temp_path(toml_path, "pair");
    let cleanup = || {
        let _ = std::fs::remove_file(&png_tmp);
        let _ = std::fs::remove_file(&toml_tmp);
    };
    if let Err(e) = std::fs::write(&png_tmp, png_bytes) {
        cleanup();
        return Err(io_err(&png_tmp, e, "não consegui escrever"));
    }
    if let Err(e) = std::fs::write(&toml_tmp, toml_bytes) {
        cleanup();
        return Err(io_err(&toml_tmp, e, "não consegui escrever"));
    }
    if let Err(e) = std::fs::rename(&png_tmp, png_path) {
        cleanup();
        return Err(io_err(png_path, e, "não consegui publicar"));
    }
    if fail_after_first {
        let _ = std::fs::remove_file(&toml_tmp);
        return Err(EngineError::new(
            "E158",
            "falha simulada após publicar o PNG e antes do sidecar",
            "reabra o asset: o par inconsistente é diagnosticado como E155",
        ));
    }
    if let Err(e) = std::fs::rename(&toml_tmp, toml_path) {
        cleanup();
        return Err(io_err(toml_path, e, "não consegui publicar"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_between_renames_is_not_published_as_valid_pair() {
        let dir = std::env::temp_dir().join(format!("genflust-editor-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("hero.png");
        let toml_path = dir.join("hero.toml");
        // Estado inicial consistente (sem image_hash para simplificar).
        let palette = gfx::Palette::default();
        let old_png = gfx::encode_indexed_rgba_png(1, 1, &[1], &palette).unwrap();
        std::fs::write(&png, &old_png).unwrap();
        let old_hash = assets::hash_hex(&old_png);
        std::fs::write(
            &toml_path,
            format!("frames = 1\nfps = 8\nimage_hash = \"{old_hash}\"\n"),
        )
        .unwrap();
        // Novo PNG válido com hash, mas falha antes de publicar o sidecar.
        let new_png = gfx::encode_indexed_rgba_png(1, 1, &[2], &palette).unwrap();
        let hash = assets::hash_hex(&new_png);
        let new_sidecar = format!("frames = 1\nfps = 8\nimage_hash = \"{hash}\"\n");
        let err = publish_pair(&png, &new_png, &toml_path, new_sidecar.as_bytes(), true);
        assert_eq!(err.unwrap_err().code, "E158");
        // O par agora é inconsistente e load_sidecar recusa como versão válida.
        let err = assets::load_sidecar(&png).unwrap_err();
        assert_eq!(err.code, "E155");
        // Sem resíduo de temporários.
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
