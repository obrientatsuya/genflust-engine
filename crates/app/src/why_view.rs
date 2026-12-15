//! Diagnóstico de visibilidade (`why invisible`) — comandos de draw, posição,
//! componente Sprite e asset/placeholder; somente leitura.

use api::Command;

use crate::Project;
use crate::why::{Cause, RankCauses, resolve_subject};

pub(crate) fn invisible(project: &Project, token: &str) -> Result<Vec<Cause>, api::EngineError> {
    let entity = match resolve_subject(project, token) {
        Ok(e) => e,
        Err(causes) => return Ok(causes),
    };
    let mut causes = Vec::new();
    let world = project.world.lock().expect("poisoned");
    let transform_ok = world.pos(entity).is_ok();
    if !transform_ok {
        causes.push(Cause::new(
            "entidade sem componente Transform",
            "world.pos falhou para a entidade",
            "crie com ent.new(tag, x, y) ou adicione [entities.components.transform]",
        ));
    }
    if transform_ok {
        let (x, y) = world.pos(entity).expect("checked");
        let x = x.to_f64();
        let y = y.to_f64();
        let (width, height) = project.resolution();
        if x < 0.0 || y < 0.0 || x >= width as f64 || y >= height as f64 {
            causes.push(Cause::new(
                format!("posição fora da tela {width}x{height}"),
                format!("pos = ({x:.1}, {y:.1})"),
                format!("ajuste transform/câmera para dentro de 0..{width} × 0..{height}"),
            ));
        }
    }
    match world.sprite(entity) {
        Err(_) => causes.push(Cause::new(
            "entidade sem componente Sprite",
            "ent.sprite ausente",
            "adicione sprite/asset em [entities.components.sprite] ou desenhe em draw()",
        )),
        Ok(sprite) => {
            let registry = project.registry.lock().expect("poisoned");
            if registry.resolve(&sprite.asset).is_none() {
                causes.push(Cause::new(
                    format!("asset '{}' ausente (placeholder)", sprite.asset),
                    "nenhum PNG em assets/ com esse nome",
                    format!("crie assets/{}.png ou aceite o placeholder", sprite.asset),
                ));
            }
        }
    }
    if let Ok((x, y)) = world.pos(entity) {
        let (px, py) = (x.to_f64() as i32, y.to_f64() as i32);
        let commands = project.commands.lock().expect("poisoned");
        let drawn = commands.iter().any(|cmd| command_covers(cmd, px, py));
        if !drawn {
            causes.push(Cause::new(
                "nenhum comando de desenho cobre a posição",
                format!(
                    "draw() emitiu {} comandos; nenhum em ({px},{py})",
                    commands.len()
                ),
                "desenhe a entidade em draw() (gfx.spr/rect) e confira a tag em ent.each",
            ));
        }
    }
    drop(world);
    if causes.is_empty() {
        causes.push(Cause::new(
            "entidade parece visível no estado atual",
            "tem Transform, comando de desenho cobrindo a posição e asset resolvido",
            "rode engine state --filter para confirmar a entidade e o frame",
        ));
    }
    causes.sort_rank();
    Ok(causes)
}

fn command_covers(cmd: &Command, x: i32, y: i32) -> bool {
    match cmd {
        Command::Rect {
            x: rx, y: ry, w, h, ..
        }
        | Command::RectB {
            x: rx, y: ry, w, h, ..
        } => x >= *rx - 2 && x <= rx + w + 4 && y >= *ry - 2 && y <= ry + h + 4,
        Command::Spr { x: rx, y: ry, .. } => (x - rx).abs() <= 20 && (y - ry).abs() <= 20,
        Command::Clear { .. } | Command::Text { .. } | Command::Cam { .. } => false,
    }
}
