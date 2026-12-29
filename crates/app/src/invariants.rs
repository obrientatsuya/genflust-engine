//! Invariantes declarativas por tick (§4.13/ENG-04-07): `invariants.toml`
//! com `[[invariant]] expr = "..."` e agenda opcional (`from`, `to`, `every`).
//! Custo limitado (máx 64 invariantes, expressão curta) e sem código Luau.

use std::path::Path;

use api::EngineError;
use ecs::World;
use serde::Deserialize;

use crate::invariants_expr::{self, Expr};

pub const MAX_INVARIANTS: usize = 64;
const MAX_FRAMES_PER_TICK: usize = 100_000;

#[derive(Debug, Clone)]
pub struct Invariant {
    pub raw: String,
    pub expr: Expr,
    pub from: Option<u64>,
    pub to: Option<u64>,
    pub every: u64,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct InvariantSet {
    invariants: Vec<Invariant>,
    evaluations: usize,
}

#[derive(Debug, Deserialize)]
struct RawFile {
    #[serde(default)]
    invariant: Vec<RawInvariant>,
}

#[derive(Debug, Deserialize)]
struct RawInvariant {
    expr: String,
    #[serde(default)]
    from: Option<u64>,
    #[serde(default)]
    to: Option<u64>,
    #[serde(default = "default_every")]
    every: u64,
    #[serde(default)]
    message: Option<String>,
}

fn default_every() -> u64 {
    1
}

impl InvariantSet {
    /// Carrega `invariants.toml` na raiz; ausente = conjunto vazio.
    pub fn load(root: &Path) -> Result<Self, EngineError> {
        let path = root.join("invariants.toml");
        if !path.is_file() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(&path).map_err(|e| {
            EngineError::new(
                "E124",
                format!("nao consegui ler invariants.toml: {e}"),
                "verifique permissoes do arquivo",
            )
            .at("invariants.toml", 0)
        })?;
        Self::from_toml(&text)
    }

    /// Parses invariants TOML text (packaged runtime reads it from the .pak).
    pub fn from_toml(text: &str) -> Result<Self, EngineError> {
        let raw: RawFile = toml::from_str(text).map_err(|e| {
            EngineError::new(
                "E124",
                format!("invariants.toml inválido: {e}"),
                "use [[invariant]] expr = \"...\" (from/to/every opcionais)",
            )
            .at("invariants.toml", 0)
        })?;
        if raw.invariant.len() > MAX_INVARIANTS {
            return Err(EngineError::new(
                "E124",
                format!("invariants.toml excede o limite de {MAX_INVARIANTS} invariantes"),
                "reduza o número de invariantes (custo por tick limitado)",
            )
            .at("invariants.toml", 0));
        }
        let mut invariants = Vec::with_capacity(raw.invariant.len());
        for (index, item) in raw.invariant.into_iter().enumerate() {
            let expr_text = item.expr.trim().to_string();
            if !expr_text.is_empty() && expr_text.len() > MAX_FRAMES_PER_TICK.min(240) {
                return Err(EngineError::new(
                    "E124",
                    format!("invariante {index}: expressão longa demais"),
                    "mantenha a expressão com até 240 caracteres",
                )
                .at("invariants.toml", 0));
            }
            let expr = invariants_expr::parse(&expr_text).map_err(|e| {
                EngineError::new(
                    "E124",
                    format!("invariante {index} inválida ({expr_text}): {e}"),
                    "use comparações seguras: player.hp >= 0 ou ent.count('bullet') < 200",
                )
                .at("invariants.toml", 0)
            })?;
            if item.every == 0 {
                return Err(EngineError::new(
                    "E124",
                    format!("invariante {index}: every precisa ser >= 1"),
                    "use every = 1 para avaliar a cada tick",
                )
                .at("invariants.toml", 0));
            }
            if let (Some(from), Some(to)) = (item.from, item.to)
                && from > to
            {
                return Err(EngineError::new(
                    "E124",
                    format!("invariante {index}: from {from} maior que to {to}"),
                    "ajuste a janela from/to do invariante",
                )
                .at("invariants.toml", 0));
            }
            invariants.push(Invariant {
                raw: expr_text,
                expr,
                from: item.from,
                to: item.to,
                every: item.every,
                message: item.message,
            });
        }
        Ok(Self {
            invariants,
            evaluations: 0,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.invariants.is_empty()
    }

    /// Avalia as invariantes agendadas para o tick; falha com E125.
    pub fn check(&mut self, world: &World, tick: u64) -> Result<(), EngineError> {
        for inv in &self.invariants {
            if let Some(from) = inv.from
                && tick < from
            {
                continue;
            }
            if let Some(to) = inv.to
                && tick > to
            {
                continue;
            }
            if !tick.is_multiple_of(inv.every) {
                continue;
            }
            self.evaluations += 1;
            let value = invariants_expr::eval(&inv.expr, world, tick).map_err(|e| {
                EngineError::new(
                    "E125",
                    format!("invariante inválida no frame {tick}: {} ({e})", inv.raw),
                    "ajuste a expressão ou o estado; veja invariants.toml",
                )
                .at("invariants.toml", 0)
            })?;
            if !value.is_truthy() {
                let detail = inv
                    .message
                    .clone()
                    .unwrap_or_else(|| format!("valor: {}", value.display()));
                return Err(EngineError::new(
                    "E125",
                    format!("invariante violada no frame {tick}: {} ({detail})", inv.raw),
                    "corrija o estado do jogo ou a invariante em invariants.toml",
                )
                .at("invariants.toml", 0));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecs::{PropValue, World};

    #[test]
    fn parses_and_checks_expression() {
        let expr = invariants_expr::parse("ent.count('bullet') < 2 and player.hp >= 0").unwrap();
        let mut world = World::new();
        let e = world.spawn("player", None, None);
        world.set_name(e, "player").unwrap();
        world.set_prop(e, "hp", PropValue::Int(-1));
        let inv = Invariant {
            raw: "ent.count('bullet') < 2 and player.hp >= 0".into(),
            expr,
            from: None,
            to: None,
            every: 1,
            message: None,
        };
        let mut set = InvariantSet {
            invariants: vec![inv],
            evaluations: 0,
        };
        let err = set.check(&world, 1).unwrap_err();
        assert_eq!(err.code, "E125");
        assert!(err.msg.contains("player.hp"));
    }

    #[test]
    fn rejects_unsafe_expressions() {
        assert!(invariants_expr::parse("os.execute('x')").is_err());
        assert!(invariants_expr::parse("player.hp = 0").is_err());
        assert!(invariants_expr::parse("ent.count(1) < 2").is_err());
    }

    #[test]
    fn absent_file_is_empty() {
        let dir = std::env::temp_dir().join("genflust-invariants-absent");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(dir.join("invariants.toml"));
        let set = InvariantSet::load(&dir).unwrap();
        assert!(set.is_empty());
    }
}
