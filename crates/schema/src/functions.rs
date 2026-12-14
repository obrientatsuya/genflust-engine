//! Funções públicas Luau (§5/R14): fonte única de `.d.luau`, docs e `api`.

use crate::registry::{FieldType, FunctionSchema};

const T: FieldType = FieldType::String;
const I: FieldType = FieldType::Int;
const N: FieldType = FieldType::Number;
const B: FieldType = FieldType::Bool;
const E: FieldType = FieldType::Entity;
const A: FieldType = FieldType::Table;

const fn f(
    module: &'static str,
    name: &'static str,
    params: &'static [(&'static str, FieldType, bool)],
    returns: &'static str,
    description: &'static str,
    since: &'static str,
) -> FunctionSchema {
    FunctionSchema {
        module,
        name,
        params,
        returns,
        description,
        since,
    }
}

pub const GFX: &[FunctionSchema] = &[
    f(
        "gfx",
        "clear",
        &[("c", I, true)],
        "()",
        "limpa a tela com cor 0..31",
        "0.1",
    ),
    f(
        "gfx",
        "rect",
        &[
            ("x", I, true),
            ("y", I, true),
            ("w", I, true),
            ("h", I, true),
            ("c", I, true),
        ],
        "()",
        "retângulo preenchido",
        "0.1",
    ),
    f(
        "gfx",
        "rectb",
        &[
            ("x", I, true),
            ("y", I, true),
            ("w", I, true),
            ("h", I, true),
            ("c", I, true),
        ],
        "()",
        "contorno de retângulo",
        "0.1",
    ),
    f(
        "gfx",
        "spr",
        &[
            ("name", T, true),
            ("x", I, true),
            ("y", I, true),
            ("flipx", B, false),
            ("flipy", B, false),
        ],
        "()",
        "sprite por nome; ausente = placeholder + rótulo",
        "0.1",
    ),
    f(
        "gfx",
        "text",
        &[
            ("s", T, true),
            ("x", I, true),
            ("y", I, true),
            ("c", I, true),
        ],
        "()",
        "texto na fonte 5x7 embutida",
        "0.1",
    ),
    f(
        "gfx",
        "cam",
        &[("x", I, true), ("y", I, true)],
        "()",
        "desloca a câmera",
        "0.1",
    ),
    f(
        "ent",
        "new",
        &[("tag", T, true), ("x", N, false), ("y", N, false)],
        "EntityId",
        "cria entidade; ativa na barreira do próximo tick",
        "0.1",
    ),
    f(
        "ent",
        "spawn",
        &[("preset", T, true), ("x", N, false), ("y", N, false)],
        "EntityId",
        "cria entidade com componentes/controlador do preset",
        "0.3",
    ),
    f(
        "ent",
        "each",
        &[("tag", T, true)],
        "EntityId[]",
        "entidades ativas/pendentes da tag em ordem estável",
        "0.1",
    ),
    f(
        "ent",
        "kill",
        &[("e", E, true)],
        "()",
        "agenda remoção; handle fica obsoleto",
        "0.1",
    ),
    f(
        "ent",
        "pos",
        &[("e", E, true)],
        "(number, number)",
        "posição x,y do Transform (E012 sem ele)",
        "0.2",
    ),
    f(
        "ent",
        "set_vel",
        &[("e", E, true), ("vx", N, true), ("vy", N, true)],
        "()",
        "intenção de velocidade (exige Transform; E013)",
        "0.2",
    ),
    f(
        "ent",
        "set_pos",
        &[("e", E, true), ("x", N, true), ("y", N, true)],
        "()",
        "move a posição (barreira não; uso em controlador)",
        "0.3",
    ),
    f(
        "ent",
        "get",
        &[("e", E, true), ("key", T, true)],
        "boolean|number|string|nil",
        "estado persistente escalar",
        "0.3",
    ),
    f(
        "ent",
        "set",
        &[("e", E, true), ("key", T, true), ("value", A, true)],
        "()",
        "grava número/texto/boolean (tabela = E020)",
        "0.3",
    ),
    f(
        "ent",
        "props",
        &[("e", E, true)],
        "{ [string]: any }",
        "cópia somente-leitura das props",
        "0.3",
    ),
    f(
        "ent",
        "has",
        &[("e", E, true), ("componente", T, true)],
        "boolean",
        "consulta componente: transform|sprite|velocity|collider|controller",
        "0.3",
    ),
    f(
        "ent",
        "alive",
        &[("e", E, true)],
        "boolean",
        "true enquanto o handle está ativo",
        "0.3",
    ),
    f(
        "ent",
        "attach",
        &[
            ("child", E, true),
            ("parent", E, true),
            ("socket", T, false),
            ("opts", A, false),
        ],
        "()",
        "relação espacial; ciclo = E017; socket = E018",
        "0.3",
    ),
    f(
        "ent",
        "detach",
        &[("child", E, true)],
        "()",
        "vira raiz mantendo a posição mundial",
        "0.3",
    ),
    f(
        "ent",
        "controller",
        &[("e", E, true), ("nome", T, true), ("eventos", A, false)],
        "()",
        "troca controlador em runtime (barreira)",
        "0.3",
    ),
];
