//! Expressões seguras de invariantes: tipos, avaliação e resolução de
//! caminhos no mundo (parser em invariants_parse.rs).
//! Linguagem segura de invariantes (§4.13/ENG-04-07): sem eval de Luau.
//! Gramática: literais, caminhos (`player.pos.x`, `player.hp`, `count.bullet`,
//! `tick`), `ent.count('tag')`, operadores aritméticos/comparação e `and/or/not`.

use ecs::{EntityId, PropValue, World};

#[derive(Debug, Clone, PartialEq)]
pub enum InvValue {
    Num(f64),
    Bool(bool),
    Str(String),
    Missing,
}

impl InvValue {
    pub fn display(&self) -> String {
        match self {
            Self::Num(v) if v.fract() == 0.0 => format!("{}", *v as i64),
            Self::Num(v) => format!("{v}"),
            Self::Bool(v) => v.to_string(),
            Self::Str(v) => v.clone(),
            Self::Missing => "<missing>".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Bool(bool),
    Str(String),
    Path(Vec<String>),
    Count(String),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

pub use crate::invariants_parse::parse;
pub fn eval(expr: &Expr, world: &World, tick: u64) -> Result<InvValue, String> {
    match expr {
        Expr::Num(v) => Ok(InvValue::Num(*v)),
        Expr::Bool(v) => Ok(InvValue::Bool(*v)),
        Expr::Str(v) => Ok(InvValue::Str(v.clone())),
        Expr::Path(path) => Ok(resolve_path(path, world, tick)),
        Expr::Count(tag) => Ok(InvValue::Num(world.by_tag(tag).len() as f64)),
        Expr::Not(inner) => match eval(inner, world, tick)? {
            InvValue::Bool(v) => Ok(InvValue::Bool(!v)),
            other => Err(format!("'not' exige boolean, veio {}", other.display())),
        },
        Expr::Neg(inner) => match eval(inner, world, tick)? {
            InvValue::Num(v) => Ok(InvValue::Num(-v)),
            other => Err(format!("'-' exige número, veio {}", other.display())),
        },
        Expr::Binary(op, left, right) => eval_binary(*op, left, right, world, tick),
    }
}

fn eval_binary(
    op: BinOp,
    l: &Expr,
    r: &Expr,
    world: &World,
    tick: u64,
) -> Result<InvValue, String> {
    if op == BinOp::And {
        let lv = eval(l, world, tick)?.as_bool()?;
        return Ok(InvValue::Bool(lv && eval(r, world, tick)?.as_bool()?));
    }
    if op == BinOp::Or {
        let lv = eval(l, world, tick)?.as_bool()?;
        return Ok(InvValue::Bool(lv || eval(r, world, tick)?.as_bool()?));
    }
    let lv = eval(l, world, tick)?;
    let rv = eval(r, world, tick)?;
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
            let (a, b) = (lv.as_num()?, rv.as_num()?);
            let value = match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => {
                    if b == 0.0 {
                        return Err("divisão por zero na invariante".into());
                    }
                    a / b
                }
                _ => unreachable!(),
            };
            if !value.is_finite() {
                return Err("resultado não finito na invariante".into());
            }
            Ok(InvValue::Num(value))
        }
        BinOp::Eq | BinOp::Ne => {
            let equal = match (&lv, &rv) {
                (InvValue::Num(a), InvValue::Num(b)) => (a - b).abs() < 1e-6,
                (InvValue::Bool(a), InvValue::Bool(b)) => a == b,
                (InvValue::Str(a), InvValue::Str(b)) => a == b,
                _ => false,
            };
            Ok(InvValue::Bool(if op == BinOp::Eq { equal } else { !equal }))
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let (a, b) = match (&lv, &rv) {
                (InvValue::Num(a), InvValue::Num(b)) => (*a, *b),
                (InvValue::Str(a), InvValue::Str(b)) => {
                    return Ok(InvValue::Bool(match op {
                        BinOp::Lt => a < b,
                        BinOp::Le => a <= b,
                        BinOp::Gt => a > b,
                        BinOp::Ge => a >= b,
                        _ => unreachable!(),
                    }));
                }
                _ => return Err("comparação entre tipos incompatíveis".into()),
            };
            Ok(InvValue::Bool(match op {
                BinOp::Lt => a < b,
                BinOp::Le => a <= b,
                BinOp::Gt => a > b,
                BinOp::Ge => a >= b,
                _ => unreachable!(),
            }))
        }
        BinOp::And | BinOp::Or => unreachable!(),
    }
}

impl InvValue {
    fn as_num(&self) -> Result<f64, String> {
        match self {
            Self::Num(v) => Ok(*v),
            other => Err(format!("esperado número, veio {}", other.display())),
        }
    }

    fn as_bool(&self) -> Result<bool, String> {
        match self {
            Self::Bool(v) => Ok(*v),
            other => Err(format!("esperado boolean, veio {}", other.display())),
        }
    }

    pub fn is_truthy(&self) -> bool {
        matches!(self, Self::Bool(true))
    }
}

fn resolve_path(path: &[String], world: &World, tick: u64) -> InvValue {
    if path.len() == 1 && (path[0] == "tick" || path[0] == "frame") {
        return InvValue::Num(tick as f64);
    }
    if path.len() == 2 && path[0] == "count" {
        return InvValue::Num(world.by_tag(&path[1]).len() as f64);
    }
    if path.len() == 1 && path[0] == "entities" {
        return InvValue::Num(world.active().len() as f64);
    }
    let Some(first) = path.first() else {
        return InvValue::Missing;
    };
    let Some(entity) = world.resolve(first) else {
        return InvValue::Missing;
    };
    let field = path[1..].join(".");
    entity_field(world, entity, &field)
}

fn entity_field(world: &World, entity: EntityId, field: &str) -> InvValue {
    match field {
        "exists" | "alive" => InvValue::Bool(true),
        "pos.x" => world
            .pos(entity)
            .map(|p| InvValue::Num(p.0.to_f64()))
            .unwrap_or(InvValue::Missing),
        "pos.y" => world
            .pos(entity)
            .map(|p| InvValue::Num(p.1.to_f64()))
            .unwrap_or(InvValue::Missing),
        "vel.x" => world
            .velocity(entity)
            .map(|v| InvValue::Num(v.x.to_f64()))
            .unwrap_or(InvValue::Missing),
        "vel.y" => world
            .velocity(entity)
            .map(|v| InvValue::Num(v.y.to_f64()))
            .unwrap_or(InvValue::Missing),
        other => match world.props(entity).ok().and_then(|p| p.get(other)) {
            Some(PropValue::Bool(v)) => InvValue::Bool(*v),
            Some(PropValue::Int(v)) => InvValue::Num(*v as f64),
            Some(PropValue::Float(v)) => InvValue::Num(*v),
            Some(PropValue::Str(v)) => InvValue::Str(v.clone()),
            None => InvValue::Missing,
        },
    }
}
