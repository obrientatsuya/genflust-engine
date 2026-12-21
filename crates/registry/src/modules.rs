//! Catálogo estático de módulos Rust e capacidades (ENG-04-09):
//! versões, requires com faixa e feature flag que habilita o módulo.

use schema::Version;

#[derive(Debug, Clone, Copy)]
pub struct DepReq {
    pub name: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ModuleDesc {
    pub name: &'static str,
    pub version: Version,
    pub api: &'static str,
    pub requires: &'static [DepReq],
    pub feature: Option<&'static str>,
    pub description: &'static str,
}

pub(crate) const fn dep(name: &'static str, version: &'static str) -> DepReq {
    DepReq { name, version }
}

pub(crate) const V01: Version = Version::new(0, 1, 0);

macro_rules! module {
    ($name:literal, $api:literal, $req:expr, $feature:expr, $desc:literal) => {
        ModuleDesc {
            name: $name,
            version: V01,
            api: $api,
            requires: $req,
            feature: $feature,
            description: $desc,
        }
    };
}

pub const MODULES: &[ModuleDesc] = &[
    module!("core", "^0.1", &[], None, "núcleo, ECS, cenas e tick"),
    module!(
        "ecs",
        "^0.1",
        &[dep("core", "^0.1")],
        None,
        "mundo e componentes"
    ),
    module!(
        "gfx",
        "^0.1",
        &[dep("core", "^0.1")],
        None,
        "renderer software"
    ),
    module!(
        "assets",
        "^0.1",
        &[dep("gfx", "^0.1")],
        None,
        "carregador PNG/paleta"
    ),
    module!(
        "input",
        "^0.1",
        &[dep("core", "^0.1")],
        None,
        "input por tick"
    ),
    module!("events", "^0.1", &[], None, "barramento de observação"),
    module!(
        "physics",
        "^0.1",
        &[dep("ecs", "^0.1")],
        None,
        "AABB/sweep/contatos"
    ),
    module!(
        "script",
        "^0.1",
        &[dep("ecs", "^0.1"), dep("assets", "^0.1")],
        None,
        "VM Luau e controladores"
    ),
    module!(
        "window",
        "^0.1",
        &[dep("gfx", "^0.1"), dep("input", "^0.1")],
        Some("window"),
        "janela desktop (feature Cargo desktop)"
    ),
    module!(
        "audio",
        "^0.1",
        &[dep("core", "^0.1")],
        Some("audio"),
        "áudio opcional (fase 6)"
    ),
    module!(
        "animation",
        "^0.1",
        &[dep("core", "^0.1")],
        Some("animation"),
        "animação opcional"
    ),
    module!(
        "tilemap",
        "^0.1",
        &[dep("gfx", "^0.1")],
        Some("tilemap"),
        "tilemap opcional"
    ),
    module!(
        "juice",
        "^0.1",
        &[dep("gfx", "^0.1")],
        Some("juice"),
        "juice/VFX opcional"
    ),
    module!("mcp", "^0.1", &[], Some("mcp"), "servidor MCP (fase 5)"),
    module!(
        "live",
        "^0.1",
        &[dep("events", "^0.1")],
        Some("live"),
        "Live View (fase 5/8)"
    ),
    module!(
        "editor",
        "^0.1",
        &[dep("gfx", "^0.1"), dep("assets", "^0.1")],
        Some("editor"),
        "editores (fase 7+)"
    ),
    module!(
        "net",
        "^0.1",
        &[
            dep("net_udp", "^0.1"),
            dep("net_rollback", "^0.1"),
            dep("net_session", "^0.1")
        ],
        Some("net"),
        "netcode modular opcional (UDP/rollback/sessão)"
    ),
    module!(
        "net_udp",
        "^0.1",
        &[],
        Some("net"),
        "plugin nativo transporte UDP + ACK"
    ),
    module!(
        "net_rollback",
        "^0.1",
        &[],
        Some("net"),
        "plugin nativo rollback/predição"
    ),
    module!(
        "net_dht",
        "^0.1",
        &[dep("net_udp", "^0.1")],
        Some("net"),
        "plugin nativo DHT/descoberta"
    ),
    module!(
        "net_nat",
        "^0.1",
        &[dep("net_udp", "^0.1")],
        Some("net"),
        "plugin nativo NAT/STUN/relay"
    ),
    module!(
        "net_session",
        "^0.1",
        &[dep("net_udp", "^0.1"), dep("net_rollback", "^0.1")],
        Some("net"),
        "plugin nativo sessão/failover/resync"
    ),
    module!(
        "math_q32",
        "^0.1",
        &[],
        Some("math-q32"),
        "plugin nativo backend matemática Q32.32"
    ),
];

/// Módulos sempre compilados no binário base (não são features opcionais).
pub const BASE_MODULES: &[&str] = &[
    "core", "ecs", "gfx", "assets", "input", "events", "physics", "script",
];
