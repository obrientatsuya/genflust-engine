//! Trajetória do bot no playtest (ENG-08-06-S03): só lê posição do mundo
//! (nunca altera inputs/RNG/hash) e limita o histórico visual.
use std::collections::BTreeMap;

use api::Value;
use ecs::World;
use serde::{Deserialize, Serialize};

pub const MAX_TRACE_POINTS: usize = 1024;
pub const HEAT_CELL: f32 = 16.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotPoint {
    pub frame: u64,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BotDeath {
    pub frame: u64,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BotTrace {
    pub points: Vec<BotPoint>,
    pub deaths: Vec<BotDeath>,
    pub heatmap: BTreeMap<(i32, i32), u32>,
    pub sampled_frames: u64,
    pub truncated: bool,
}

impl BotTrace {
    /// Lê a posição do primeiro bot (tag/player preferido; fallback primeira
    /// entidade com Transform) sem tocar no mundo.
    pub fn sample(&mut self, world: &World, frame: u64) -> Option<(f32, f32)> {
        let pos = find_bot(world)?;
        self.sampled_frames += 1;
        if self.points.len() < MAX_TRACE_POINTS {
            self.points.push(BotPoint {
                frame,
                x: pos.0,
                y: pos.1,
            });
        } else {
            self.truncated = true;
        }
        let cell = (
            (pos.0 / HEAT_CELL).floor() as i32,
            (pos.1 / HEAT_CELL).floor() as i32,
        );
        *self.heatmap.entry(cell).or_insert(0) += 1;
        Some(pos)
    }

    pub fn record_death(&mut self, frame: u64, x: f32, y: f32) {
        self.deaths.push(BotDeath { frame, x, y });
    }

    pub fn hash(&self) -> u64 {
        let mut bytes = Vec::new();
        for p in &self.points {
            bytes.extend_from_slice(&p.frame.to_le_bytes());
            bytes.extend_from_slice(&p.x.to_bits().to_le_bytes());
            bytes.extend_from_slice(&p.y.to_bits().to_le_bytes());
        }
        for d in &self.deaths {
            bytes.extend_from_slice(&d.frame.to_le_bytes());
            bytes.extend_from_slice(&d.x.to_bits().to_le_bytes());
        }
        crate::fingerprint::fnv1a(&bytes)
    }

    pub fn value(&self) -> Value {
        let points = Value::table(
            vec!["frame".into(), "x".into(), "y".into()],
            self.points
                .iter()
                .map(|p| {
                    vec![
                        Value::i(p.frame as i64),
                        Value::s(format!("{:.2}", p.x)),
                        Value::s(format!("{:.2}", p.y)),
                    ]
                })
                .collect(),
        );
        let deaths = Value::table(
            vec!["frame".into(), "x".into(), "y".into()],
            self.deaths
                .iter()
                .map(|d| {
                    vec![
                        Value::i(d.frame as i64),
                        Value::s(format!("{:.2}", d.x)),
                        Value::s(format!("{:.2}", d.y)),
                    ]
                })
                .collect(),
        );
        let heat = Value::table(
            vec!["cx".into(), "cy".into(), "hits".into()],
            self.heatmap
                .iter()
                .map(|((cx, cy), hits)| {
                    vec![
                        Value::i(*cx as i64),
                        Value::i(*cy as i64),
                        Value::i(*hits as i64),
                    ]
                })
                .collect(),
        );
        Value::map(vec![
            ("points".into(), points),
            ("deaths".into(), deaths),
            ("heatmap".into(), heat),
            (
                "sampled_frames".into(),
                Value::i(self.sampled_frames as i64),
            ),
            ("truncated".into(), Value::Bool(self.truncated)),
        ])
    }
}

fn find_bot(world: &World) -> Option<(f32, f32)> {
    let ids = world.active();
    for id in ids {
        if let Ok((x, y)) = world.pos(id) {
            let name = world.name(id).ok().flatten().unwrap_or_default();
            if name.contains("player") || name.contains("bot") {
                return Some((x.to_f32(), y.to_f32()));
            }
        }
    }
    for id in world.active() {
        if let Ok((x, y)) = world.pos(id) {
            return Some((x.to_f32(), y.to_f32()));
        }
    }
    None
}
