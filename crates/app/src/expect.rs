//! Linguagem de expectativas segura (§4.3/§4.13): consultas de estado com
//! frame e operadores, sem eval/execução de código arbitrário.
//!
//! Forma: `player.pos.x==5 @frame 120`, `count.bomb==2 @frame 30`,
//! `enemy1.alive==false @frame 10`, `tick>=10`.

use api::EngineError;
use ecs::{EntityId, PropValue, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Actual {
    Num(f64),
    Bool(bool),
    Str(String),
    Missing,
}

#[derive(Debug, Clone)]
pub struct Expect {
    pub raw: String,
    pub frame: u64,
    pub path: String,
    pub op: Op,
    pub expected: Actual,
}

impl Expect {
    /// `None` = passou; `Some(actual)` = falhou no frame previsto.
    pub fn check(&self, world: &World, tick: u64) -> Option<String> {
        let actual = evaluate(&self.path, world, tick);
        if compare(&actual, self.op, &self.expected) {
            return None;
        }
        Some(display(&actual))
    }
}

pub fn parse_all(specs: &[String]) -> Result<Vec<Expect>, EngineError> {
    specs.iter().map(|s| parse(s)).collect()
}

fn parse(spec: &str) -> Result<Expect, EngineError> {
    let (body, frame) = match spec.rsplit_once("@frame") {
        Some((body, tail)) => {
            let frame = tail.trim().parse::<u64>().map_err(|_| malformed(spec))?;
            (body.trim(), frame)
        }
        None => (spec.trim(), 0),
    };
    let (path, op, value) = split_operator(body).ok_or_else(|| malformed(spec))?;
    if path.trim().is_empty() || path.contains(' ') {
        return Err(malformed(spec));
    }
    if !path
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
    {
        return Err(malformed(spec));
    }
    Ok(Expect {
        raw: spec.to_string(),
        frame,
        path: path.trim().to_string(),
        op,
        expected: parse_value(value.trim()).map_err(|_| malformed(spec))?,
    })
}

fn split_operator(body: &str) -> Option<(&str, Op, &str)> {
    for (token, op) in [
        ("==", Op::Eq),
        ("!=", Op::Ne),
        (">=", Op::Ge),
        ("<=", Op::Le),
        (">", Op::Gt),
        ("<", Op::Lt),
    ] {
        if let Some((left, right)) = body.split_once(token) {
            return Some((left, op, right));
        }
    }
    None
}

fn parse_value(text: &str) -> Result<Actual, ()> {
    let text = text.trim();
    for quote in ['"', '\''] {
        if let Some(rest) = text.strip_prefix(quote) {
            return match rest.strip_suffix(quote) {
                Some(inner) => Ok(Actual::Str(inner.to_string())),
                None => Err(()),
            };
        }
    }
    Ok(match text {
        "true" => Actual::Bool(true),
        "false" => Actual::Bool(false),
        _ => text
            .parse::<f64>()
            .map(Actual::Num)
            .unwrap_or_else(|_| Actual::Str(text.to_string())),
    })
}

fn evaluate(path: &str, world: &World, tick: u64) -> Actual {
    if path == "tick" {
        return Actual::Num(tick as f64);
    }
    if let Some(tag) = path.strip_prefix("count.") {
        return Actual::Num(world.by_tag(tag).len() as f64);
    }
    let Some((name, field)) = path.split_once('.') else {
        return Actual::Missing;
    };
    let Some(entity) = world.resolve(name) else {
        return Actual::Missing;
    };
    match field {
        "exists" => Actual::Bool(true),
        "pos.x" => number(world, entity, |w, e| w.pos(e).map(|p| p.0.to_f64())),
        "pos.y" => number(world, entity, |w, e| w.pos(e).map(|p| p.1.to_f64())),
        "vel.x" => number(world, entity, |w, e| w.velocity(e).map(|v| v.x.to_f64())),
        "vel.y" => number(world, entity, |w, e| w.velocity(e).map(|v| v.y.to_f64())),
        _ => prop(world, entity, field),
    }
}

fn number(
    world: &World,
    entity: EntityId,
    f: impl FnOnce(&World, EntityId) -> Result<f64, ecs::ComponentError>,
) -> Actual {
    f(world, entity).map(Actual::Num).unwrap_or(Actual::Missing)
}

fn prop(world: &World, entity: EntityId, key: &str) -> Actual {
    let Ok(props) = world.props(entity) else {
        return Actual::Missing;
    };
    match props.get(key) {
        Some(PropValue::Bool(v)) => Actual::Bool(*v),
        Some(PropValue::Int(v)) => Actual::Num(*v as f64),
        Some(PropValue::Float(v)) => Actual::Num(*v),
        Some(PropValue::Str(v)) => Actual::Str(v.clone()),
        None => Actual::Missing,
    }
}

fn compare(actual: &Actual, op: Op, expected: &Actual) -> bool {
    if let (Actual::Num(a), Actual::Num(b)) = (actual, expected) {
        return match op {
            Op::Eq => (a - b).abs() < 1e-6,
            Op::Ne => (a - b).abs() >= 1e-6,
            Op::Lt => a < b,
            Op::Le => a <= b,
            Op::Gt => a > b,
            Op::Ge => a >= b,
        };
    }
    if op == Op::Eq {
        return actual == expected;
    }
    if op == Op::Ne {
        return actual != expected;
    }
    false
}

fn display(value: &Actual) -> String {
    match value {
        Actual::Num(v) => format!("{v:.6}"),
        Actual::Bool(v) => v.to_string(),
        Actual::Str(v) => v.clone(),
        Actual::Missing => "<missing>".to_string(),
    }
}

fn malformed(spec: &str) -> EngineError {
    EngineError::new(
        "E120",
        format!("expectativa inválida: {spec}"),
        "use <nome>.<campo><op><valor> [@frame N], ex.: player.pos.x==5 @frame 120",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecs::{PropValue, Transform, World};

    #[test]
    fn parses_frame_and_operator() {
        let e = parse("player.pos.x==5 @frame 120").unwrap();
        assert_eq!(e.frame, 120);
        assert_eq!(e.path, "player.pos.x");
        assert_eq!(e.op, Op::Eq);
        assert_eq!(e.expected, Actual::Num(5.0));
    }

    #[test]
    fn rejects_arbitrary_code() {
        let err = parse("os.execute('x')==1").unwrap_err();
        assert_eq!(err.code, "E120");
    }

    #[test]
    fn lone_quote_is_invalid_expectation_not_a_panic() {
        let err = parse("x==\"").unwrap_err();
        assert_eq!(err.code, "E120");
        let err = parse("x==\"abc").unwrap_err();
        assert_eq!(err.code, "E120");
        // Aspas vazias continuam string vazia válida.
        assert_eq!(
            parse("x==\"\"").unwrap().expected,
            Actual::Str(String::new())
        );
    }

    #[test]
    fn evaluates_entity_and_props() {
        let mut w = World::new();
        let e = w.spawn(
            "player",
            Some(core::math::Fixed::from_int(4)),
            Some(core::math::Fixed::from_int(7)),
        );
        w.set_name(e, "player").unwrap();
        w.set_prop(e, "hp", PropValue::Int(3));
        w.barrier();
        assert!(
            parse("player.pos.x==4 @frame 1")
                .unwrap()
                .check(&w, 1)
                .is_none()
        );
        assert!(parse("player.hp==3").unwrap().check(&w, 1).is_none());
        assert!(parse("count.player==1").unwrap().check(&w, 1).is_none());
        let _ = Transform::default();
    }
}
