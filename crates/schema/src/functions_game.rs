//! Funções de jogo/entrada do contrato público (continuação de functions.rs).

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

pub const GAME: &[FunctionSchema] = &[
    f(
        "msg",
        "send",
        &[
            ("target", E, true),
            ("name", T, true),
            ("payload", A, false),
        ],
        "()",
        "mensagem dirigida entregue no início do próximo tick",
        "0.3",
    ),
    f(
        "evt",
        "emit",
        &[("name", T, true), ("payload", A, false)],
        "()",
        "evento de gameplay entregue no próximo tick",
        "0.3",
    ),
    f(
        "scene",
        "load",
        &[("name", T, true)],
        "()",
        "carrega scenes/<name>.toml na barreira; falha mantém atual",
        "0.3",
    ),
    f(
        "scene",
        "set",
        &[("key", T, true), ("value", A, true)],
        "()",
        "define estado de sessão escalar",
        "0.3",
    ),
    f(
        "scene",
        "get",
        &[("key", T, true)],
        "any",
        "lê estado de sessão (nil se ausente)",
        "0.3",
    ),
    f(
        "phys",
        "overlap",
        &[("a", E, true), ("b", E, true)],
        "boolean",
        "consulta AABB pura",
        "0.3",
    ),
    f(
        "phys",
        "sweep",
        &[("e", E, true), ("dx", N, true), ("dy", N, true)],
        "boolean",
        "deslocamento AABB sem colidir com sólido",
        "0.3",
    ),
    f(
        "phys",
        "raycast",
        &[
            ("x", N, true),
            ("y", N, true),
            ("dx", N, true),
            ("dy", N, true),
            ("max_dist", N, true),
        ],
        "EntityId[]",
        "entidades sólidas atingidas em ordem de distância",
        "0.9",
    ),
    f(
        "phys",
        "tile_solid",
        &[("map", T, true), ("x", N, true), ("y", N, true)],
        "boolean",
        "tile sólido do mapa em coordenadas de pixel (opcional)",
        "0.9",
    ),
    f(
        "input",
        "down",
        &[("nome", T, true), ("player", I, false)],
        "boolean",
        "tecla ou ação pressionada neste tick (player opcional; padrão 0)",
        "0.2",
    ),
    f(
        "input",
        "pressed",
        &[("nome", T, true), ("player", I, false)],
        "boolean",
        "transição para pressionado neste tick (player opcional)",
        "0.2",
    ),
    f(
        "input",
        "released",
        &[("nome", T, true), ("player", I, false)],
        "boolean",
        "transição para solto neste tick (player opcional)",
        "0.2",
    ),
    f(
        "input",
        "axis",
        &[("neg", T, true), ("pos", T, true), ("player", I, false)],
        "number",
        "-1/0/1 (ações ou teclas; opostas = 0; player opcional)",
        "0.2",
    ),
    f(
        "input",
        "queue",
        &[("key", T, true), ("down", B, true)],
        "()",
        "enfileira transição na fronteira (testes/replay)",
        "0.3",
    ),
    f(
        "global",
        "rnd",
        &[("n", I, true)],
        "number",
        "inteiro 0..n-1 determinístico pela seed",
        "0.1",
    ),
];
