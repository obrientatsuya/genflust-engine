//! Autotile básico (ENG-07-10-S03): vizinhança declarada N/E/S/W → variante.
use api::EngineError;
use serde::{Deserialize, Serialize};

pub const DIRS: [&str; 4] = ["north", "east", "south", "west"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutotileRule {
    #[serde(default)]
    pub neighbors: Vec<String>,
    pub tile: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Autotile {
    pub name: String,
    pub base: u32,
    #[serde(default)]
    pub rules: Vec<AutotileRule>,
}

/// Converte a lista declarada de vizinhos em máscara de 4 bits (N=1,E=2,S=4,W=8).
pub fn mask_for_dirs(neighbors: &[String]) -> Result<u8, EngineError> {
    let mut mask = 0u8;
    for neighbor in neighbors {
        let bit = DIRS
            .iter()
            .position(|d| d == neighbor)
            .ok_or_else(|| invalid_dir(neighbor))?;
        let bit = 1u8 << bit;
        if mask & bit != 0 {
            return Err(EngineError::new(
                "E153",
                format!("vizinhança duplicada no autotile: {neighbor}"),
                "declare cada direção (north/east/south/west) uma vez",
            ));
        }
        mask |= bit;
    }
    Ok(mask)
}

/// Lista canônica de vizinhos de uma máscara (ordem N,E,S,W).
pub fn dirs_for_mask(mask: u8) -> Vec<String> {
    DIRS.iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, d)| (*d).to_string())
        .collect()
}

fn invalid_dir(dir: &str) -> EngineError {
    EngineError::new(
        "E153",
        format!("direção de autotile inválida: {dir}"),
        "use apenas north, east, south e west",
    )
}

/// Variante para uma vizinhança exata (None = regra ausente).
pub fn resolve(autotile: &Autotile, neighbor_mask: u8) -> Option<u32> {
    autotile.rules.iter().find_map(|rule| {
        let mask = mask_for_dirs(&rule.neighbors).ok()?;
        (mask == neighbor_mask).then_some(rule.tile)
    })
}

/// Resolve com fallback para `base`; devolve também se a regra faltou.
pub fn resolve_or_base(autotile: &Autotile, neighbor_mask: u8) -> (u32, bool) {
    match resolve(autotile, neighbor_mask) {
        Some(tile) => (tile, true),
        None => (autotile.base, false),
    }
}

/// Avisos de regras incompletas: máscaras de 0..16 sem regra declarada.
pub fn rule_warnings(autotile: &Autotile) -> Vec<String> {
    let mut warnings = Vec::new();
    for mask in 0u8..16 {
        if resolve(autotile, mask).is_none() {
            let missing = dirs_for_mask(mask);
            let label = if missing.is_empty() {
                "nenhum vizinho".to_string()
            } else {
                missing.join("+")
            };
            warnings.push(format!(
                "autotile '{}': regra ausente para vizinhança [{label}]; usa base {}",
                autotile.name, autotile.base
            ));
        }
    }
    warnings
}
