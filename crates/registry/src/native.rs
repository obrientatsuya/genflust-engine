//! Catálogo de plugins nativos oficiais (ENG-12-02/13): Rust estático,
//! compilado por feature, declarado aqui como fonte única para o host de
//! plugins, CLI e validação. Plugins Luau de conteúdo continuam no host Luau.

use api::EngineError;

#[derive(Debug, Clone, Copy)]
pub struct NativePluginDesc {
    pub name: &'static str,
    pub version: &'static str,
    pub api: &'static str,
    pub requires: &'static [&'static str],
    /// Feature Cargo/config que disponibiliza o plugin; `None` = sempre no build.
    pub feature: Option<&'static str>,
    pub description: &'static str,
    pub l0: Option<&'static str>,
}

macro_rules! plugin {
    ($name:literal, $requires:expr, $feature:expr, $desc:literal, $l0:expr) => {
        NativePluginDesc {
            name: $name,
            version: "0.1.0",
            api: "^0.1",
            requires: $requires,
            feature: $feature,
            description: $desc,
            l0: $l0,
        }
    };
}

pub const NATIVE_PLUGINS: &[NativePluginDesc] = &[
    plugin!(
        "window",
        &[],
        Some("window"),
        "janela desktop opcional",
        None
    ),
    plugin!(
        "audio",
        &[],
        None,
        "áudio opcional (mixer/canais)",
        Some("docs/audio")
    ),
    plugin!(
        "animation",
        &[],
        None,
        "animação opcional",
        Some("docs/animation")
    ),
    plugin!(
        "tilemap",
        &[],
        None,
        "tilemap/autotile opcional",
        Some("docs/tilemap")
    ),
    plugin!("juice", &[], None, "juice/VFX opcional", Some("docs/juice")),
    plugin!("mcp", &[], None, "servidor MCP embutido", Some("docs/mcp")),
    plugin!("live", &[], None, "Live View opcional", Some("docs/live")),
    plugin!(
        "editor",
        &[],
        Some("editor"),
        "editores GPUI opcionais",
        None
    ),
    plugin!(
        "net_udp",
        &[],
        Some("net"),
        "transporte UDP + ACK seletivo/retry",
        Some("docs/rede")
    ),
    plugin!(
        "net_rollback",
        &[],
        Some("net"),
        "rollback/predição/snapshot buffer",
        Some("docs/rede")
    ),
    plugin!(
        "net_dht",
        &["net_udp"],
        Some("net"),
        "descoberta DHT Kademlia-lite",
        Some("docs/rede")
    ),
    plugin!(
        "net_nat",
        &["net_udp"],
        Some("net"),
        "NAT/STUN/hole-punching/relay",
        Some("docs/rede")
    ),
    plugin!(
        "net_session",
        &["net_udp", "net_rollback"],
        Some("net"),
        "sessão P2P: coordenação/failover/resync",
        Some("docs/rede")
    ),
    plugin!(
        "math_q32",
        &[],
        Some("math-q32"),
        "backend matemático Q32.32 opt-in",
        Some("docs/math")
    ),
];

/// Um plugin nativo está disponível no binário quando sua feature está ativa.
pub fn is_available(desc: &NativePluginDesc, available_features: &[&str]) -> bool {
    desc.feature
        .is_none_or(|feature| available_features.contains(&feature))
}

/// Habilitado no projeto: feature Cargo disponível e (se depender de feature)
/// declarado em `engine.toml [features]` ou `[plugins] enabled`.
pub fn is_enabled(
    desc: &NativePluginDesc,
    config_features: &[String],
    enabled_plugins: &[String],
    available_features: &[&str],
) -> bool {
    if !is_available(desc, available_features) {
        return false;
    }
    match desc.feature {
        None => true,
        Some(feature) => {
            config_features.iter().any(|f| f == feature)
                || enabled_plugins
                    .iter()
                    .any(|p| p == desc.name || p == feature)
        }
    }
}

/// Valida o grafo dos plugins nativos selecionados (requires presentes,
/// disponíveis e sem ciclo). Retorna ordem topológica estável.
pub fn resolve_selected(
    selected: &[String],
    config_features: &[String],
    enabled_plugins: &[String],
    available_features: &[&str],
) -> Result<Vec<String>, EngineError> {
    let mut active: Vec<&NativePluginDesc> =
        native_enabled(config_features, enabled_plugins, available_features);
    // Plugins nativos explicitamente pedidos em `[plugins] enabled` ou features.
    for name in selected {
        if let Some(desc) = NATIVE_PLUGINS.iter().find(|p| p.name == name)
            && !active.iter().any(|p| p.name == desc.name)
        {
            active.push(desc);
        }
    }
    let mut order = Vec::new();
    let mut state = std::collections::BTreeMap::new();
    for desc in &active {
        visit(
            desc.name,
            &active,
            available_features,
            &mut Vec::new(),
            &mut state,
            &mut order,
        )?;
    }
    Ok(order)
}

fn native_enabled<'a>(
    config_features: &[String],
    enabled_plugins: &[String],
    available_features: &[&str],
) -> Vec<&'a NativePluginDesc> {
    NATIVE_PLUGINS
        .iter()
        .filter(|desc| is_enabled(desc, config_features, enabled_plugins, available_features))
        .collect()
}

fn visit<'a>(
    name: &'a str,
    active: &[&'a NativePluginDesc],
    available_features: &[&str],
    stack: &mut Vec<&'a str>,
    state: &mut std::collections::BTreeMap<&'a str, u8>,
    order: &mut Vec<String>,
) -> Result<(), EngineError> {
    match state.get(name).copied() {
        Some(2) => return Ok(()),
        Some(1) => {
            stack.push(name);
            return Err(EngineError::new(
                "E195",
                format!("ciclo de plugins nativos: {}", stack.join(" -> ")),
                "remova o requires cíclico no catálogo de plugins",
            ));
        }
        _ => {}
    }
    let Some(desc) = NATIVE_PLUGINS.iter().find(|p| p.name == name) else {
        return Err(EngineError::new(
            "E194",
            format!("plugin nativo desconhecido: {name}"),
            "use engine plugin list para ver os plugins nativos",
        ));
    };
    if !is_available(desc, available_features) {
        return Err(EngineError::new(
            "E025",
            format!(
                "plugin nativo {} indisponível neste build (feature {})",
                desc.name,
                desc.feature.unwrap_or("?")
            ),
            format!("recompile com --features {}", desc.feature.unwrap_or("?")),
        ));
    }
    state.insert(name, 1);
    stack.push(name);
    for dep in desc.requires {
        if !active.iter().any(|p| p.name == *dep) {
            return Err(EngineError::new(
                "E196",
                format!("plugin nativo {} exige {} ausente/inativo", desc.name, dep),
                format!("habilite {} junto com {} no projeto/build", dep, desc.name),
            ));
        }
        visit(dep, active, available_features, stack, state, order)?;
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
    fn native_catalog_resolves_dependencies_and_reports_missing() {
        let avail = ["net"];
        let features = vec!["net".to_string()];
        let order = resolve_selected(&[], &features, &[], &avail).unwrap();
        assert!(order.iter().any(|n| n == "net_udp"));
        assert!(order.iter().any(|n| n == "net_session"));
        let pos = |name: &str| order.iter().position(|n| n == name).unwrap();
        assert!(pos("net_udp") < pos("net_session"));
        assert!(pos("net_rollback") < pos("net_session"));
        assert!(resolve_selected(&[], &["math-q32".into()], &[], &["net"]).is_ok());
        let err = resolve_selected(&["net_dht".into()], &[], &[], &["net"]).unwrap_err();
        assert_eq!(err.code, "E196");
        let err = resolve_selected(&["net_udp".into()], &[], &[], &[]).unwrap_err();
        assert_eq!(err.code, "E025");
    }
}
