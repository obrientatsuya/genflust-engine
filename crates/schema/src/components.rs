//! Schemas de componentes do projeto (dados puros, R14).

use crate::registry::{ComponentSchema, Field, FieldType};

const fn field(name: &'static str, ty: FieldType, desc: &'static str) -> Field {
    Field::new(name, ty, desc)
}

pub const COMPONENTS: &[ComponentSchema] = &[
    ComponentSchema {
        name: "transform",
        description: "posição em Q16.16 (x, y)",
        requires: &[],
        fields: &[
            field("x", FieldType::Fixed, "posição x em pixels"),
            field("y", FieldType::Fixed, "posição y em pixels"),
        ],
    },
    ComponentSchema {
        name: "sprite",
        description: "sprite nomeado; asset ausente vira placeholder",
        requires: &["transform"],
        fields: &[
            field("asset", FieldType::String, "nome do sprite"),
            Field::new("flipx", FieldType::Bool, "espelha em x").optional("false"),
            Field::new("flipy", FieldType::Bool, "espelha em y").optional("false"),
        ],
    },
    ComponentSchema {
        name: "velocity",
        description: "velocidade em Q16.16",
        requires: &["transform"],
        fields: &[
            field("vx", FieldType::Fixed, "velocidade x"),
            field("vy", FieldType::Fixed, "velocidade y"),
        ],
    },
    ComponentSchema {
        name: "collider",
        description: "AABB local para física",
        requires: &["transform"],
        fields: &[
            field("w", FieldType::Fixed, "largura").range(0.0, 4096.0),
            field("h", FieldType::Fixed, "altura").range(0.0, 4096.0),
            Field::new("solid", FieldType::Bool, "corpo estático").optional("false"),
        ],
    },
    ComponentSchema {
        name: "audio_source",
        description: "emissor de som opcional (sound/volume/channel)",
        requires: &["transform"],
        fields: &[
            field("sound", FieldType::String, "nome do som/asset"),
            Field::new("volume", FieldType::Number, "volume 0..1")
                .optional("1")
                .range(0.0, 1.0),
            Field::new("channel", FieldType::String, "canal sfx|music|voice").optional("\"sfx\""),
        ],
    },
    ComponentSchema {
        name: "controller",
        description: "controlador único por entidade",
        requires: &[],
        fields: &[
            field("module", FieldType::String, "controllers/<module>.luau"),
            Field::new("events", FieldType::Table, "eventos assinados").optional("[]"),
        ],
    },
    ComponentSchema {
        name: "props",
        description: "estado persistente escalar do controlador",
        requires: &[],
        fields: &[field("map", FieldType::Table, "chave → escalar")],
    },
];
