//! Contrato público único (ENGINE_VISION2 §3.7–3.9/§4.15, R14): schema Rust
//! gera `.d.luau`, metadados de docs/editor, validação e `engine api`.
//! Registry + versionamento de schema + proposta de migração determinística.

pub mod components;
pub mod emit;
pub mod functions;
pub mod functions_game;
pub mod functions_juice;
pub mod functions_nav;
pub mod registry;
pub mod scene_check;
pub mod version;

pub use registry::{
    ComponentSchema, ENGINE_API_VERSION, Field, FieldType, FunctionSchema, MAX_PAYLOAD_FIELDS,
    MAX_PUBLIC_FUNCTIONS, MessageSchema, PLUGIN_SCHEMA, SCENE_SCHEMA, SNAPSHOT_SCHEMA,
    SchemaRegistry,
};
pub use version::{Version, VersionReq};

/// Schema de arquivo reconhecido (documentos versionados do projeto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaKind {
    Scene,
    Snapshot,
    Plugin,
}

/// Valida a versão declarada; versões futuras/desconhecidas falham com fix.
pub fn check_schema_version(kind: SchemaKind, version: u32) -> Result<(), String> {
    let current = match kind {
        SchemaKind::Scene => SCENE_SCHEMA,
        SchemaKind::Snapshot => SNAPSHOT_SCHEMA,
        SchemaKind::Plugin => PLUGIN_SCHEMA,
    };
    if version == current {
        return Ok(());
    }
    let what = match kind {
        SchemaKind::Scene => "cena",
        SchemaKind::Snapshot => "snapshot",
        SchemaKind::Plugin => "plugin.toml",
    };
    Err(format!(
        "{what} schema {version} incompatível (atual {current}); migre para schema {current} ou use a engine compatível"
    ))
}

/// Migração declarativa mais recente; só existe quando há transformação
/// determinística entre versões. `None` = sem caminho automático.
pub fn migration_hint(kind: SchemaKind, version: u32) -> Option<&'static str> {
    match (kind, version) {
        (SchemaKind::Plugin, 0) => Some("adicione schema = 1 no plugin.toml"),
        (SchemaKind::Scene, 0) => Some("adicione schema = 1 no topo da cena"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generators_are_deterministic_and_include_contracts() {
        let registry = SchemaRegistry::builtin();
        let d1 = emit::d_luau(&registry);
        let d2 = emit::d_luau(&registry);
        assert_eq!(d1, d2);
        assert!(d1.contains("declare gfx: {"));
        assert!(d1.contains("spr: (name: string"));
        assert!(emit::docs_markdown(&registry).contains("Componentes"));
        let editor = emit::editor_toml(&registry);
        assert!(editor.contains("requires = [\"transform\"]"));
        assert!(editor.contains("field"));
    }

    #[test]
    fn schema_versions_fail_with_hint() {
        assert!(check_schema_version(SchemaKind::Scene, 1).is_ok());
        let err = check_schema_version(SchemaKind::Snapshot, 99).unwrap_err();
        assert!(err.contains("incompatível"));
        assert_eq!(
            migration_hint(SchemaKind::Plugin, 0),
            Some("adicione schema = 1 no plugin.toml")
        );
    }
}
