//! Kits de gênero para `engine new --template` (ENGINE_VISION2 §4.15/§9
//! fase 6). Cada template é um projeto Luau/TOML pequeno e executável; quem
//! não escolhe o template não carrega nenhuma capacidade extra.

use api::EngineError;

pub const TEMPLATES: &[&str] = &["platformer", "topdown", "shmup", "puzzle"];

pub fn files(name: &str, template: &str) -> Result<Vec<(&'static str, String)>, EngineError> {
    match template {
        "none" | "minimal" | "blank" => Ok(Vec::new()),
        "platformer" => Ok(vec![
            (
                "engine.toml",
                format!(
                    "name = \"{name}\"\nscene = \"scenes/main.toml\"\n\n[input]\nleft = [\"left\", \"a\"]\nright = [\"right\", \"d\"]\njump = [\"space\", \"z\"]\n"
                ),
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"player\"\npreset = \"player\"\n[entities.components.transform]\nx = 40\ny = 120\n[entities.controller]\nmodule = \"platformer\"\n[[entities]]\nkey = \"ground\"\npreset = \"wall\"\ntags = [\"ground\"]\n[entities.components.transform]\nx = 0\ny = 160\n[entities.components.collider]\nw = 320\nh = 16\nsolid = true\n".into(),
            ),
            (
                "controllers/platformer.luau",
                "--!strict\n-- Kit platformer: anda e cai com phys.sweep (troque por system Rust se virar hot path).\nlocal M = {}\n\nfunction M.update(self, e: number, dt: number)\n  local x, y = ent.pos(e)\n  local vx = input.axis(\"left\", \"right\") * 90 * dt\n  local vy = 120 * dt\n  if phys.sweep(e, 0, vy) then ent.set_pos(e, x, y + vy) end\n  if phys.sweep(e, vx, 0) then ent.set_pos(e, x + vx, y) end\nend\n\nreturn M\n".into(),
            ),
            ("main.luau", main_draw("platformer", 12)),
        ]),
        "topdown" => Ok(vec![
            (
                "engine.toml",
                format!(
                    "name = \"{name}\"\nscene = \"scenes/main.toml\"\nfeatures = [\"juice\"]\n\n[input]\nleft = [\"left\", \"a\"]\nright = [\"right\", \"d\"]\nup = [\"up\", \"w\"]\ndown = [\"down\", \"s\"]\n"
                ),
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"player\"\npreset = \"player\"\n[entities.components.transform]\nx = 152\ny = 84\n[entities.controller]\nmodule = \"topdown\"\n".into(),
            ),
            (
                "controllers/topdown.luau",
                "--!strict\n-- Kit topdown: movimento 8-way com colisão e feedback de juice opcional.\nlocal M = {}\n\nfunction M.update(self, e: number, dt: number)\n  local x, y = ent.pos(e)\n  local vx = input.axis(\"left\", \"right\") * 70 * dt\n  local vy = input.axis(\"up\", \"down\") * 70 * dt\n  if phys.sweep(e, vx, vy) then ent.set_pos(e, x + vx, y + vy) end\n  if vx ~= 0 or vy ~= 0 then juice.shake(0.5, 0.04) end\nend\n\nreturn M\n".into(),
            ),
            ("main.luau", main_draw("topdown", 14)),
        ]),
        "shmup" => Ok(vec![
            (
                "engine.toml",
                format!(
                    "name = \"{name}\"\nscene = \"scenes/main.toml\"\nfeatures = [\"juice\"]\n\n[input]\nleft = [\"left\", \"a\"]\nright = [\"right\", \"d\"]\nshoot = [\"space\", \"z\"]\n"
                ),
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"player\"\npreset = \"player\"\n[entities.components.transform]\nx = 152\ny = 150\n[entities.controller]\nmodule = \"shmup\"\n".into(),
            ),
            (
                "controllers/shmup.luau",
                "--!strict\n-- Kit shmup: nave, tiro em lote e burst de partículas (sem entidade por bala cosmética).\nlocal M = {}\nlocal cooldown = 0\n\nfunction M.update(self, e: number, dt: number)\n  local x, y = ent.pos(e)\n  local vx = input.axis(\"left\", \"right\") * 120 * dt\n  ent.set_pos(e, math.max(4, math.min(316, x + vx)), y)\n  cooldown = math.max(0, cooldown - dt)\n  if input.pressed(\"shoot\") and cooldown <= 0 then\n    cooldown = 0.12\n    juice.burst(x + 4, y, \"spark\", 6)\n  end\nend\n\nreturn M\n".into(),
            ),
            ("main.luau", main_draw("shmup", 11)),
        ]),
        "puzzle" => Ok(vec![
            (
                "engine.toml",
                format!(
                    "name = \"{name}\"\nscene = \"scenes/main.toml\"\n\n[input]\nleft = [\"left\", \"a\"]\nright = [\"right\", \"d\"]\nup = [\"up\", \"w\"]\ndown = [\"down\", \"s\"]\n"
                ),
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"player\"\npreset = \"player\"\n[entities.components.transform]\nx = 80\ny = 80\n[entities.controller]\nmodule = \"puzzle\"\n".into(),
            ),
            (
                "controllers/puzzle.luau",
                "--!strict\n-- Kit puzzle: cursor em grid, pronto para regras de empurrar/coletar.\nlocal M = {}\n\nfunction M.update(self, e: number, dt: number)\n  local x, y = ent.pos(e)\n  local step = 16\n  if input.pressed(\"left\") then ent.set_pos(e, x - step, y) end\n  if input.pressed(\"right\") then ent.set_pos(e, x + step, y) end\n  if input.pressed(\"up\") then ent.set_pos(e, x, y - step) end\n  if input.pressed(\"down\") then ent.set_pos(e, x, y + step) end\nend\n\nreturn M\n".into(),
            ),
            ("main.luau", main_draw("puzzle", 10)),
        ]),
        other => Err(EngineError::new(
            "E121",
            format!("template desconhecido: {other}"),
            format!("use --template {}", std::iter::once("none".to_string()).chain(TEMPLATES.iter().map(|s| s.to_string())).collect::<Vec<_>>().join("|")),
        )),
    }
}

fn main_draw(kit: &str, color: i32) -> String {
    format!(
        "--!strict\n-- Kit {kit}: cena + controlador gerados por engine new --template.\nfunction load() end\nfunction update(dt: number) end\nfunction draw()\n  gfx.clear(0)\n  for _, e in ipairs(ent.each(\"player\")) do\n    local x, y = ent.pos(e)\n    gfx.rect(math.floor(x), math.floor(y), 12, 12, {color})\n  end\n  gfx.text(\"{kit}\", 4, 4, 7)\nend\n"
    )
}
