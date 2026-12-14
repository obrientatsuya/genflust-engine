//! Filmstrip (ENG-02-08): roda até o maior frame pedido e grava um único PNG
//! com os frames lado a lado. Só lê o framebuffer; não altera a simulação (R9).

use std::path::Path;

use api::EngineError;

use crate::Project;

/// `frames` são índices 0-based depois do tick correspondente.
pub fn run(
    root: &Path,
    seed: u64,
    frames: Option<&[u64]>,
    out: &Path,
    overlay: bool,
    select: Option<u64>,
) -> Result<i32, EngineError> {
    let frames = frames.ok_or_else(|| {
        EngineError::new(
            "E110",
            "filmstrip exige --frames com índices",
            "use engine filmstrip --frames 0,10,20,30",
        )
    })?;
    if frames.is_empty() {
        return Err(EngineError::new(
            "E110",
            "lista de frames vazia",
            "use pelo menos um índice, ex.: 0",
        ));
    }
    if frames.windows(2).any(|pair| pair[0] > pair[1]) {
        return Err(EngineError::new(
            "E110",
            "frames fora de ordem",
            "ordene os índices de forma crescente",
        ));
    }
    let max = *frames.last().expect("frames não vazio");

    let mut project = Project::build(root, seed)?;
    if overlay {
        project.set_overlay(select);
    }
    let mut captured: Vec<Vec<u8>> = Vec::with_capacity(frames.len());
    for frame in 0..=max {
        project.run_frames(1)?;
        if frames.contains(&frame) {
            captured.push(project.framebuffer().pixels().to_vec());
        }
    }

    let width = project.framebuffer().width;
    let height = project.framebuffer().height;
    let stride = width * captured.len();
    let mut mosaic = vec![0u8; stride * height];
    for (index, pixels) in captured.iter().enumerate() {
        for row in 0..height {
            let dst = row * stride + index * width;
            let src = row * width;
            mosaic[dst..dst + width].copy_from_slice(&pixels[src..src + width]);
        }
    }
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineError::new(
                "E103",
                format!("não consegui criar {}: {e}", parent.display()),
                "verifique permissões de escrita do diretório de saída",
            )
        })?;
    }
    gfx::write_indexed_png(stride, height, &mosaic, project.palette(), out)?;
    Ok(0)
}
