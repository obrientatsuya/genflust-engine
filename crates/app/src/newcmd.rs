//! `engine new <nome>` (§4.6/§4.7): projeto mínimo executável, com AGENTS e
//! L0 curtos. Nunca sobrescreve projeto existente (R18).

use std::path::Path;

use api::EngineError;

const MAIN: &str = r#"--!strict
-- Projeto mínimo: mova o quadrado e veja o loop responder.

local player = { x = 152, y = 84 }

function load()
end

function update(dt: number)
  local speed = 90 * dt
  player.x += input.axis("left", "right") * speed
  player.y += input.axis("up", "down") * speed
  player.x = math.max(0, math.min(308, player.x))
  player.y = math.max(0, math.min(168, player.y))
end

function draw()
  gfx.clear(0)
  gfx.rect(math.floor(player.x), math.floor(player.y), 12, 12, 12)
  gfx.text("arrows move", 4, 4, 7)
end
"#;

const AGENTS: &str = r#"# AGENTS.md — projeto de jogo

Engine CLI-first: rode `engine cycle` antes de cada mudança.
Contexto curto: `engine status`, `engine resume`, `engine map`; dúvida: `engine why`.
Docs sob demanda: `engine docs <módulo|função>`, `engine examples <tema>`, `engine search "<intenção>"`.
Saída é TOON (`chave: valor`, `nome[N]{campos}:` + linhas); use `--format json` se precisar.
`main.luau` tem `load/update(dt)/draw`; `engine.toml` tem nome, input e cena.
Use placeholders de arte por nome (`gfx.spr("player")`); pixels finais são humanos.
Design: todo texto na tela luta pela própria existência; se a mecânica só se explica com texto, revise a mecânica ou dê uma affordance (forma, som, animação, feedback) antes de escrever texto.
Não edite `out/`; `engine check` aponta arquivo/linha e correção.
"#;

const LLMS: &str = r#"# llms.txt — L0 do projeto
Loop: `load()`, `update(dt)`, `draw()`; `draw` só emite `gfx.*`.
Comandos: `engine check`, `engine cycle`, `engine test`, `engine run --frames N`, `engine state`, `engine screenshot --out out/shot.png`.
Contexto: `engine map`, `engine status`, `engine resume`, `engine docs <módulo>`, `engine examples <tema>`, `engine search "intenção"`.
Orçamento: `--budget N` (padrão 500), `--full`, `--page N`; delta `state --since last`.
TOON: `chave: valor`; listas `nome[N]{campos}:` + 1 linha por item.
Input: `input.down/pressed/released/axis` com ações do `engine.toml [input]`.
Entidades: `ent.new(tag,x,y)`, `ent.each(tag)`, `ent.pos`, `ent.set_pos`, `ent.set_vel`, `ent.kill`.
Mensagens/eventos: `msg.send(e,"name",{...})`, `evt.emit("name",{...})` (próximo tick).
Fisica: `phys.overlap(a,b)`, `phys.sweep(e,dx,dy)`, `phys.raycast(x,y,dx,dy,max)`, `phys.tile_solid(map,x,y)`; `nav.path` opcional.
Opcionais: `juice.shake/hitstop/tween/burst/fx/trail/number` e `snd.play/play_source` exigem `features=["juice","audio"]`.
Assets: sidecar `<nome>.toml`; `engine assets`; `engine art todo`; kits via `engine new --template`.
Teste: `engine test --expect "player.pos.x>0 @frame 10"`.
"#;

/// Cria `root/<name>` com os arquivos do projeto mínimo.
pub fn run(
    root: &Path,
    name: &str,
    template: Option<&str>,
    resolution: Option<&str>,
) -> Result<i32, EngineError> {
    let resolution = match resolution {
        Some(text) => {
            let lower = text.to_ascii_lowercase();
            let (w, h) = lower
                .split_once('x')
                .or_else(|| lower.split_once(','))
                .ok_or_else(|| {
                    EngineError::usage(
                        "E121",
                        format!("invalid resolution: {text}"),
                        "use WxH, e.g. 480x270",
                    )
                })?;
            let w = w.trim().parse::<u32>().map_err(|_| {
                EngineError::usage(
                    "E121",
                    format!("invalid resolution: {text}"),
                    "use WxH, e.g. 480x270",
                )
            })?;
            let h = h.trim().parse::<u32>().map_err(|_| {
                EngineError::usage(
                    "E121",
                    format!("invalid resolution: {text}"),
                    "use WxH, e.g. 480x270",
                )
            })?;
            cli::validate_resolution(Some([w, h]))?;
            Some((w, h))
        }
        None => None,
    };
    if name.is_empty()
        || name.contains(['/', '\\', '.', ' '])
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err(EngineError::usage(
            "E121",
            format!("nome de projeto inválido: {name}"),
            "use letras minúsculas, números, _ ou - (sem barra/ponto)",
        ));
    }
    let template = template.unwrap_or("none");
    let template_files = crate::templates::files(name, template)?;
    let dir = root.join(name);
    if dir.exists()
        && std::fs::read_dir(&dir)
            .map(|mut d| d.next().is_some())
            .unwrap_or(true)
    {
        return Err(EngineError::usage(
            "E121",
            format!("projeto já existe: {}", dir.display()),
            "escolha outro nome ou remova a pasta existente",
        ));
    }
    std::fs::create_dir_all(&dir).map_err(io_error("criar projeto"))?;
    write(&dir, "engine.toml", &engine_toml(name))?;
    write(&dir, "main.luau", MAIN)?;
    for (path, body) in &template_files {
        if let Some(parent) = dir.join(path).parent() {
            std::fs::create_dir_all(parent).map_err(io_error("criar pasta do template"))?;
        }
        write(&dir, path, body)?;
    }
    if let Some((w, h)) = resolution {
        let path = dir.join("engine.toml");
        let text = std::fs::read_to_string(&path).map_err(io_error("ler engine.toml"))?;
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        let at = lines
            .iter()
            .position(|line| line.trim_start().starts_with('['))
            .unwrap_or(lines.len());
        lines.insert(at, format!("resolution = [{w}, {h}]"));
        let mut next = lines.join("\n");
        next.push('\n');
        std::fs::write(&path, next).map_err(io_error("gravar engine.toml"))?;
    }
    write(&dir, "AGENTS.md", AGENTS)?;
    write(&dir, "llms.txt", LLMS)?;
    crate::lsp::sync(&dir)?;
    std::fs::create_dir_all(dir.join("assets")).map_err(io_error("criar assets"))?;
    write(
        &dir.join("assets"),
        "README.md",
        "# Assets\n\nPNG + TOML ao lado. Placeholders são gerados em runtime até a arte humana chegar.\n",
    )?;
    write(
        &dir,
        "ART_TODO.md",
        "# Arte pendente\n\nNenhum sprite final ainda; placeholders são esperados.\n",
    )?;
    println!("new: {}", dir.display());
    Ok(0)
}

fn engine_toml(name: &str) -> String {
    format!(
        "name = \"{name}\"\n\n[input]\nleft = [\"left\", \"a\"]\nright = [\"right\", \"d\"]\nup = [\"up\", \"w\"]\ndown = [\"down\", \"s\"]\n"
    )
}

fn write(dir: &Path, name: &str, body: &str) -> Result<(), EngineError> {
    std::fs::write(dir.join(name), body).map_err(io_error("gravar arquivo"))
}

fn io_error(what: &'static str) -> impl Fn(std::io::Error) -> EngineError {
    move |e| {
        EngineError::new(
            "E121",
            format!("{what}: {e}"),
            "verifique permissões e o caminho do projeto",
        )
    }
}
