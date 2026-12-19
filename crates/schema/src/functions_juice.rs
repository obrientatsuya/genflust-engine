//! Módulos opcionais da fase 6 no contrato público: `juice.*` e `snd.play`.
//! A capacidade precisa estar em `features`; sem ela o binding responde E146.

use crate::registry::{FieldType, FunctionSchema};

const T: FieldType = FieldType::String;
const N: FieldType = FieldType::Number;
const E: FieldType = FieldType::Entity;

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

pub const JUICE_AUDIO: &[FunctionSchema] = &[
    f(
        "juice",
        "shake",
        &[("amp", N, true), ("t", N, true)],
        "()",
        "tremor curto de câmera (feature juice)",
        "0.6",
    ),
    f(
        "juice",
        "hitstop",
        &[("t", N, true)],
        "()",
        "congela a simulação por t segundos (feature juice)",
        "0.6",
    ),
    f(
        "juice",
        "tween",
        &[
            ("e", E, true),
            ("key", T, true),
            ("to", N, true),
            ("t", N, true),
            ("ease", T, false),
        ],
        "()",
        "interpola uma prop persistente no tempo",
        "0.6",
    ),
    f(
        "juice",
        "squash",
        &[("e", E, true), ("sx", N, true), ("sy", N, true)],
        "()",
        "squash visual curto da entidade",
        "0.6",
    ),
    f(
        "juice",
        "burst",
        &[
            ("x", N, true),
            ("y", N, true),
            ("kind", T, true),
            ("n", N, true),
        ],
        "()",
        "partículas em lote (Rust, sem entidades)",
        "0.6",
    ),
    f(
        "juice",
        "fx",
        &[("name", T, true), ("x", N, true), ("y", N, true)],
        "()",
        "efeito nomeado: explosion|hit|dust",
        "0.6",
    ),
    f(
        "juice",
        "trail",
        &[("e", E, true), ("color", N, true), ("t", N, true)],
        "()",
        "rastro visual curto da entidade (feature juice)",
        "0.9",
    ),
    f(
        "juice",
        "number",
        &[
            ("x", N, true),
            ("y", N, true),
            ("text", T, true),
            ("color", N, false),
        ],
        "()",
        "número/texto flutuante passageiro (feature juice)",
        "0.9",
    ),
    f(
        "snd",
        "play",
        &[("name", T, true), ("vol", N, false), ("channel", T, false)],
        "()",
        "toca som pelo Mixer (feature audio; canal opcional)",
        "0.6",
    ),
    f(
        "snd",
        "play_source",
        &[("e", E, true)],
        "()",
        "toca o AudioSource da entidade (feature audio)",
        "0.9",
    ),
];
