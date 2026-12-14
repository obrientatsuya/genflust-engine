//! Diff de imagens (ENG-02-10): compara dois PNGs RGB8, aponta percentual e
//! bounding box e, com `--out`, grava a região alterada em vermelho.

use std::path::Path;

use api::{EngineError, Formatter, Value};

pub fn run(
    a: Option<&Path>,
    b: Option<&Path>,
    out: Option<&Path>,
    fmt: &dyn Formatter,
) -> Result<i32, EngineError> {
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            return Err(EngineError::new(
                "E111",
                "engine diff exige dois PNGs",
                "use engine diff a.png b.png [--out out/diff.png]",
            ));
        }
    };
    let (width, height, left) = gfx::read_rgb(a)?;
    let (bw, bh, right) = gfx::read_rgb(b)?;
    if (width, height) != (bw, bh) {
        return Err(EngineError::new(
            "E111",
            format!(
                "dimensões diferentes: {} {}x{}, {} {}x{}",
                a.display(),
                width,
                height,
                b.display(),
                bw,
                bh
            ),
            "compare PNGs do mesmo tamanho (ex.: duas execuções de screenshot)",
        ));
    }

    let mut changed = 0usize;
    let (mut min_x, mut min_y) = (width, height);
    let (mut max_x, mut max_y) = (0usize, 0usize);
    for y in 0..height {
        for x in 0..width {
            let offset = (y * width + x) * 3;
            if left[offset..offset + 3] != right[offset..offset + 3] {
                changed += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    let total = width * height;
    let percent = if total == 0 {
        0.0
    } else {
        changed as f64 * 100.0 / total as f64
    };
    let bbox = if changed == 0 {
        "-".to_string()
    } else {
        format!(
            "{},{},{},{}",
            min_x,
            min_y,
            max_x - min_x + 1,
            max_y - min_y + 1
        )
    };

    if let Some(out) = out {
        let mut visual = Vec::with_capacity(left.len());
        for pixel in 0..total {
            let offset = pixel * 3;
            if left[offset..offset + 3] != right[offset..offset + 3] {
                visual.extend_from_slice(&[255, 0, 0]);
            } else {
                let gray =
                    ((left[offset] as u16 + left[offset + 1] as u16 + left[offset + 2] as u16) / 6)
                        as u8;
                visual.extend_from_slice(&[gray, gray, gray]);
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
        gfx::write_rgb_png(width, height, &visual, out)?;
    }

    let table = Value::table(
        vec![
            "width".into(),
            "height".into(),
            "changed".into(),
            "total".into(),
            "percent".into(),
            "bbox".into(),
        ],
        vec![vec![
            Value::s(width.to_string()),
            Value::s(height.to_string()),
            Value::s(changed.to_string()),
            Value::s(total.to_string()),
            Value::s(format!("{percent:.2}")),
            Value::s(bbox),
        ]],
    );
    print!("{}", fmt.format("diff", &table));
    Ok(0)
}
