//! Registry de módulos Rust e resolução de dependências versionadas
//! (ENGINE_VISION2 §3.3/§3.5/ENG-04-09): requires com faixa, feature flags e
//! ordem topológica estável; ausente/ciclo/incompatível = diagnóstico.

use api::EngineError;
use schema::{ENGINE_API_VERSION, VersionReq};

#[path = "modules.rs"]
mod modules;
pub mod native;

use modules::{BASE_MODULES, MODULES, ModuleDesc};

#[cfg(test)]
use modules::{DepReq, V01, dep};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub order: Vec<String>,
}

impl Resolution {
    pub fn contains(&self, name: &str) -> bool {
        self.order.iter().any(|m| m == name)
    }
}

/// Resolve capacidades declaradas em `engine.toml` contra os módulos
/// compilados (`available` = features Cargo ativas, ex.: ["window"]).
pub fn resolve(requested: &[String], available: &[&str]) -> Result<Resolution, EngineError> {
    let is_available = |desc: &ModuleDesc| {
        BASE_MODULES.contains(&desc.name)
            || desc
                .feature
                .is_some_and(|feature| available.contains(&feature))
    };
    resolve_in(MODULES, requested, &is_available)
}

/// Resolver puro para testes (catálogo/feature flags injetáveis).
pub fn resolve_in(
    catalog: &[ModuleDesc],
    requested: &[String],
    available: &dyn Fn(&ModuleDesc) -> bool,
) -> Result<Resolution, EngineError> {
    let mut state: std::collections::BTreeMap<&str, u8> = std::collections::BTreeMap::new();
    let mut order = Vec::new();
    let mut requested_sorted: Vec<&String> = requested.iter().collect();
    requested_sorted.sort();
    requested_sorted.dedup();
    for name in requested_sorted {
        visit(
            catalog,
            name,
            &mut Vec::new(),
            available,
            &mut state,
            &mut order,
        )?;
    }
    Ok(Resolution { order })
}

fn visit<'a>(
    catalog: &'a [ModuleDesc],
    name: &'a str,
    stack: &mut Vec<&'a str>,
    available: &dyn Fn(&ModuleDesc) -> bool,
    state: &mut std::collections::BTreeMap<&'a str, u8>,
    order: &mut Vec<String>,
) -> Result<(), EngineError> {
    match state.get(name).copied() {
        Some(2) => return Ok(()),
        Some(1) => {
            let cycle = format!("{} -> {name}", stack.join(" -> "));
            return Err(EngineError::new(
                "E081",
                format!("dependência cíclica de módulos: {cycle}"),
                "remova o ciclo em requires dos módulos/capabilities",
            )
            .at("engine.toml", 0));
        }
        _ => {}
    }
    let Some(desc) = catalog.iter().find(|m| m.name == name) else {
        return Err(EngineError::new(
            "E024",
            format!("capacidade desconhecida: {name}"),
            "use uma capacidade declarada pelo registry (ex.: physics, window)",
        )
        .at("engine.toml", 0));
    };
    let api_req = VersionReq::parse(desc.api).map_err(|e| {
        EngineError::new(
            "E082",
            format!("módulo {} com api inválida: {e}", desc.name),
            "corrija a faixa api no registry",
        )
    })?;
    if !api_req.matches(ENGINE_API_VERSION) {
        return Err(EngineError::new(
            "E082",
            format!(
                "módulo {} exige api {} (engine {ENGINE_API_VERSION})",
                desc.name, desc.api
            ),
            "use uma versão compatível do módulo ou atualize a engine",
        )
        .at("engine.toml", 0));
    }
    if !available(desc) {
        return Err(EngineError::new(
            "E025",
            format!("capacidade indisponível nesta distribuição: {}", desc.name),
            format!(
                "remova \"{}\" de features ou rode um build com feature {}",
                desc.name,
                desc.feature.unwrap_or(desc.name)
            ),
        )
        .at("engine.toml", 0));
    }
    state.insert(name, 1);
    stack.push(name);
    for req in desc.requires {
        let Some(dep_desc) = catalog.iter().find(|m| m.name == req.name) else {
            return Err(EngineError::new(
                "E080",
                format!(
                    "módulo {} exige dependência ausente: {}",
                    desc.name, req.name
                ),
                format!("adicione o módulo {} ao build/registry", req.name),
            )
            .at("engine.toml", 0));
        };
        if !api_req.matches(dep_desc.version) {
            return Err(EngineError::new(
                "E082",
                format!(
                    "módulo {} exige {} {} (disponível {})",
                    desc.name, req.name, req.version, dep_desc.version
                ),
                format!("use {} compatível com {}", req.name, req.version),
            )
            .at("engine.toml", 0));
        }
        let dep_req = VersionReq::parse(req.version).map_err(|e| {
            EngineError::new(
                "E082",
                format!("requires de {} inválido: {e}", desc.name),
                "corrija a faixa de versão no registry",
            )
        })?;
        if !dep_req.matches(dep_desc.version) {
            return Err(EngineError::new(
                "E082",
                format!(
                    "módulo {} exige {} {} (disponível {})",
                    desc.name, req.name, req.version, dep_desc.version
                ),
                format!("instale {} compatível", req.name),
            )
            .at("engine.toml", 0));
        }
        visit(catalog, req.name, stack, available, state, order)?;
    }
    stack.pop();
    state.insert(name, 2);
    order.push(name.to_string());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_builtin_dependencies_in_stable_order() {
        let res = resolve(&["physics".into(), "gfx".into()], &[]).unwrap();
        assert!(res.contains("physics"));
        let core = res.order.iter().position(|m| m == "core").unwrap();
        let gfx = res.order.iter().position(|m| m == "gfx").unwrap();
        let physics = res.order.iter().position(|m| m == "physics").unwrap();
        assert!(core < gfx);
        assert!(core < physics);
    }

    #[test]
    fn feature_flag_controls_optional_module() {
        let err = resolve(&["audio".into()], &[]).unwrap_err();
        assert_eq!(err.code, "E025");
        let res = resolve(&["window".into()], &["window"]).unwrap();
        assert!(res.contains("window"));
    }

    #[test]
    fn rejects_incompatible_module_and_dependency_versions() {
        const REQ_OLD: &[DepReq] = &[dep("b", "^0.2")];
        const REQ_EMPTY: &[DepReq] = &[];
        let catalog = [
            ModuleDesc {
                name: "a",
                version: V01,
                api: "^0.1",
                requires: REQ_OLD,
                feature: None,
                description: "a",
            },
            ModuleDesc {
                name: "b",
                version: V01,
                api: "^0.1",
                requires: REQ_EMPTY,
                feature: None,
                description: "b",
            },
        ];
        let err = resolve_in(&catalog, &["a".into()], &|_| true).unwrap_err();
        assert_eq!(err.code, "E082");
        let bad_api = [ModuleDesc {
            name: "a",
            version: V01,
            api: "^9.0",
            requires: REQ_EMPTY,
            feature: None,
            description: "a",
        }];
        let err = resolve_in(&bad_api, &["a".into()], &|_| true).unwrap_err();
        assert_eq!(err.code, "E082");
    }

    #[test]
    fn missing_dependency_and_cycle_diagnostics() {
        const REQ_MISSING: &[DepReq] = &[dep("missing", "^0.1")];
        const REQ_B: &[DepReq] = &[dep("b", "^0.1")];
        const REQ_A: &[DepReq] = &[dep("a", "^0.1")];
        let missing_catalog = [ModuleDesc {
            name: "a",
            version: V01,
            api: "^0.1",
            requires: REQ_MISSING,
            feature: None,
            description: "a",
        }];
        let err = resolve_in(&missing_catalog, &["a".into()], &|_| true).unwrap_err();
        assert_eq!(err.code, "E080");

        let cycle_catalog = [
            ModuleDesc {
                name: "a",
                version: V01,
                api: "^0.1",
                requires: REQ_B,
                feature: None,
                description: "a",
            },
            ModuleDesc {
                name: "b",
                version: V01,
                api: "^0.1",
                requires: REQ_A,
                feature: None,
                description: "b",
            },
        ];
        let err = resolve_in(&cycle_catalog, &["a".into()], &|_| true).unwrap_err();
        assert_eq!(err.code, "E081");
    }
}
