//! Catálogo L2 (`engine examples`): exemplos executáveis e verificáveis por
//! `engine test --expect` no CI (ENGINE_VISION2 §4.6/§4.15). Fonte única para
//! `examples`, `search` e a tool MCP `docs`.

pub struct Example {
    pub topic: &'static str,
    pub title: &'static str,
    pub keywords: &'static str,
    pub files: &'static [(&'static str, &'static str)],
    pub expect: &'static str,
}

pub const EXAMPLES: &[Example] = &[
    Example {
        topic: "movement",
        title: "move uma entidade a cada tick",
        keywords: "mover movimento input player transform pos updatedraw",
        files: &[
            (
                "engine.toml",
                "name = \"ex_movement\"\nscene = \"scenes/main.toml\"\n",
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n",
            ),
            (
                "main.luau",
                "--!strict\nfunction load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  local x, y = ent.pos(p)\n  ent.set_pos(p, x + 1, y)\nend\nfunction draw()\n  gfx.clear(0)\n  local p = ent.each(\"player\")[1]\n  local x, y = ent.pos(p)\n  gfx.rect(math.floor(x), math.floor(y), 8, 8, 12)\nend\n",
            ),
        ],
        expect: "player.pos.x==5 @frame 5",
    },
    Example {
        topic: "entities",
        title: "cria, consulta e remove entidades na barreira",
        keywords: "entidade ent.new ent.each ent.kill tag vida ciclo",
        files: &[
            ("engine.toml", "name = \"ex_entities\"\n"),
            (
                "main.luau",
                "--!strict\nlocal e\nfunction load()\n  e = ent.new(\"enemy\", 10, 20)\nend\nfunction update(dt: number)\n  if #ent.each(\"enemy\") > 0 then ent.kill(e) end\nend\nfunction draw() gfx.clear(0) end\n",
            ),
        ],
        expect: "count.enemy==0 @frame 1",
    },
    Example {
        topic: "message",
        title: "mensagem dirigida entregue ao controlador no próximo tick",
        keywords: "msg.send mensagem controlador on_message payload",
        files: &[
            (
                "engine.toml",
                "name = \"ex_message\"\nscene = \"scenes/main.toml\"\n",
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"receiver\"\ntags = [\"receiver\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.props]\nhp = 0\n[entities.controller]\nmodule = \"receiver\"\n",
            ),
            (
                "controllers/receiver.luau",
                "local M = {}\nfunction M.on_message(self, e, name, payload)\n  if name == \"hit\" then ent.set(e, \"hp\", 7) end\nend\nreturn M\n",
            ),
            (
                "main.luau",
                "--!strict\nfunction load() end\nfunction update(dt: number)\n  local r = ent.each(\"receiver\")[1]\n  if r and (ent.get(r, \"hp\") or 0) == 0 then msg.send(r, \"hit\", { dmg = 7 }) end\nend\nfunction draw() gfx.clear(0) end\n",
            ),
        ],
        expect: "receiver.hp==7 @frame 3",
    },
    Example {
        topic: "collision",
        title: "move com phys.sweep sem atravessar parede",
        keywords: "fisica collision colisao phys.sweep parede mover wall",
        files: &[
            (
                "engine.toml",
                "name = \"ex_collision\"\nscene = \"scenes/main.toml\"\n",
            ),
            (
                "scenes/main.toml",
                "schema = 1\n[[entities]]\nkey = \"player\"\ntags = [\"player\"]\n[entities.components.transform]\nx = 0\ny = 0\n[entities.components.collider]\nw = 4\nh = 4\n[[entities]]\nkey = \"wall\"\ntags = [\"solid\"]\n[entities.components.transform]\nx = 10\ny = 0\n[entities.components.collider]\nw = 4\nh = 4\nsolid = true\n",
            ),
            (
                "main.luau",
                "--!strict\nfunction load() end\nfunction update(dt: number)\n  local p = ent.each(\"player\")[1]\n  local x, y = ent.pos(p)\n  if phys.sweep(p, 2, 0) then ent.set_pos(p, x + 2, y) end\nend\nfunction draw() gfx.clear(0) end\n",
            ),
        ],
        expect: "player.pos.x<=10 @frame 8",
    },
    Example {
        topic: "trail_numbers",
        title: "juice.trail e juice.number sem alterar gameplay",
        keywords: "juice trail rastro numero flutuante feedback",
        files: &[
            (
                "engine.toml",
                "name = \"ex_trail_numbers\"\nfeatures = [\"juice\"]\n",
            ),
            (
                "main.luau",
                "--!strict\nlocal e\nfunction load() e = ent.new(\"fx\", 10, 10) end\nfunction update(dt: number)\n  juice.trail(e, 8, 0.2)\n  juice.number(10, 10, \"42\", 7)\nend\nfunction draw() gfx.clear(0) end\n",
            ),
        ],
        expect: "count.fx==1 @frame 1",
    },
];

pub fn find(topic: &str) -> Option<&'static Example> {
    EXAMPLES
        .iter()
        .find(|example| example.topic == topic || example.topic.eq_ignore_ascii_case(topic))
}

pub fn topics() -> Vec<&'static str> {
    EXAMPLES.iter().map(|example| example.topic).collect()
}
