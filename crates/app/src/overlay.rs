//! Overlay de depuração (ENG-02-09): grade, caixas/IDs e contadores escritos
//! como comandos visuais. Só lê o mundo; a simulação não muda (R9).

use api::Command;
use ecs::World;

/// Opções determinísticas do overlay (FPS fica no `--stats`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Overlay {
    pub selected: Option<u64>,
}

pub fn append(
    commands: &mut Vec<Command>,
    world: &World,
    tick: u64,
    width: i32,
    height: i32,
    overlay: Overlay,
) {
    for x in (0..width).step_by(16) {
        commands.push(Command::Rect {
            x,
            y: 0,
            w: 1,
            h: height,
            color: 1,
        });
    }
    for y in (0..height).step_by(16) {
        commands.push(Command::Rect {
            x: 0,
            y,
            w: width,
            h: 1,
            color: 1,
        });
    }

    let entities = world.active();
    for entity in &entities {
        let Ok((x, y)) = world.pos(*entity) else {
            continue;
        };
        let x = x.to_int();
        let y = y.to_int();
        let selected = overlay.selected == Some(entity.raw());
        let color = if selected { 8 } else { 7 };
        commands.push(Command::RectB {
            x: x - 4,
            y: y - 4,
            w: 9,
            h: 9,
            color,
        });
        commands.push(Command::Text {
            s: format!("{}", entity.raw()),
            x: x - 4,
            y: y - 12,
            color,
        });
    }

    commands.push(Command::Text {
        s: format!("t{tick} e{}", entities.len()),
        x: 2,
        y: 2,
        color: 7,
    });
}
