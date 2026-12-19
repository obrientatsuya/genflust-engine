//! Optional grid navigation contract (ENG-06-07): deterministic bounded A*
//! over `maps/<name>.toml` solid tiles. Does not require every project to use it.
use crate::registry::{FieldType, FunctionSchema};

const T: FieldType = FieldType::String;
const N: FieldType = FieldType::Number;

const fn f(
    name: &'static str,
    params: &'static [(&'static str, FieldType, bool)],
    returns: &'static str,
    description: &'static str,
) -> FunctionSchema {
    FunctionSchema {
        module: "nav",
        name,
        params,
        returns,
        description,
        since: "0.9",
    }
}

pub const NAV: &[FunctionSchema] = &[
    f(
        "path",
        &[
            ("map", T, true),
            ("sx", N, true),
            ("sy", N, true),
            ("tx", N, true),
            ("ty", N, true),
            ("max_nodes", N, false),
        ],
        "{x:number,y:number}[]",
        "caminho de tiles entre células (A* com orçamento; E153/E173)",
    ),
    f(
        "path_many",
        &[
            ("map", T, true),
            ("requests", FieldType::Table, true),
            ("max_nodes", N, false),
        ],
        "table",
        "lote de caminhos: requests[{sx,sy,tx,ty}] -> lista de caminhos",
    ),
];
