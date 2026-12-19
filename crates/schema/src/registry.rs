//! Registro único de contratos (R14): tipos e catálogo montado de
//! `components.rs` + `functions.rs`; nenhum segundo cadastro manual.

use crate::components::COMPONENTS;
use crate::functions::GFX;
use crate::functions_game::GAME;
use crate::functions_juice::JUICE_AUDIO;
use crate::functions_nav::NAV;
use crate::version::Version;

pub const ENGINE_API_VERSION: Version = Version::new(0, 1, 0);
pub const SCENE_SCHEMA: u32 = 1;
pub const SNAPSHOT_SCHEMA: u32 = 1;
pub const PLUGIN_SCHEMA: u32 = 1;
pub const MAX_PAYLOAD_FIELDS: usize = 16;
/// R16: API básica estável; crescer além disso exige remover ou justificar.
pub const MAX_PUBLIC_FUNCTIONS: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    Bool,
    Int,
    Number,
    String,
    Fixed,
    Entity,
    Table,
}

impl FieldType {
    pub fn luau(self) -> &'static str {
        match self {
            Self::Bool => "boolean",
            Self::Int | Self::Number | Self::Fixed => "number",
            Self::String => "string",
            Self::Entity => "number",
            Self::Table => "{ [string]: any }",
        }
    }

    pub fn toml(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Number => "float",
            Self::String => "string",
            Self::Fixed => "fixed",
            Self::Entity => "entity",
            Self::Table => "table",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: &'static str,
    pub ty: FieldType,
    pub required: bool,
    pub default: Option<&'static str>,
    pub description: &'static str,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl Field {
    pub const fn new(name: &'static str, ty: FieldType, description: &'static str) -> Self {
        Self {
            name,
            ty,
            required: true,
            default: None,
            description,
            min: None,
            max: None,
        }
    }

    pub const fn optional(mut self, default: &'static str) -> Self {
        self.required = false;
        self.default = Some(default);
        self
    }

    pub const fn range(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }
}

#[derive(Debug, Clone)]
pub struct ComponentSchema {
    pub name: &'static str,
    pub description: &'static str,
    pub requires: &'static [&'static str],
    pub fields: &'static [Field],
}

#[derive(Debug, Clone)]
pub struct FunctionSchema {
    pub module: &'static str,
    pub name: &'static str,
    pub params: &'static [(&'static str, FieldType, bool)],
    pub returns: &'static str,
    pub description: &'static str,
    pub since: &'static str,
}

impl FunctionSchema {
    pub fn qualified(&self) -> String {
        if self.module == "global" {
            self.name.to_string()
        } else {
            format!("{}.{}", self.module, self.name)
        }
    }
}

#[derive(Debug, Clone)]
pub struct MessageSchema {
    pub name: &'static str,
    pub description: &'static str,
    pub fields: &'static [(&'static str, FieldType)],
}

#[derive(Debug, Clone)]
pub struct SchemaRegistry {
    pub components: Vec<ComponentSchema>,
    pub functions: Vec<FunctionSchema>,
    pub payload: Vec<Field>,
}

impl SchemaRegistry {
    pub fn builtin() -> Self {
        Self {
            components: COMPONENTS.to_vec(),
            functions: GFX
                .iter()
                .chain(GAME)
                .chain(JUICE_AUDIO)
                .chain(NAV)
                .cloned()
                .collect(),
            payload: vec![
                Field::new("key", FieldType::String, "chave do payload").optional("—"),
                Field::new("value", FieldType::Table, "valor escalar serializável").optional("—"),
            ],
        }
    }

    pub fn component(&self, name: &str) -> Option<&ComponentSchema> {
        self.components.iter().find(|c| c.name == name)
    }

    pub fn function(&self, module: &str, name: &str) -> Option<&FunctionSchema> {
        self.functions
            .iter()
            .find(|f| f.module == module && f.name == name)
    }

    pub fn function_count(&self) -> usize {
        self.functions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_budget_is_respected() {
        let registry = SchemaRegistry::builtin();
        assert!(registry.function_count() <= MAX_PUBLIC_FUNCTIONS);
        assert_eq!(registry.function("gfx", "rect").unwrap().name, "rect");
        assert!(
            registry
                .component("sprite")
                .unwrap()
                .requires
                .contains(&"transform")
        );
    }
}
