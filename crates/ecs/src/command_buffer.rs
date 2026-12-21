//! Command buffer Rust↔Luau (ENG-06-01-S03): fixed-size records grouped at the
//! script boundary (mutations and draw commands) and validated by the host
//! before any mutation. A malformed record or stale handle rejects the batch
//! atomically (E172).
use api::{Command, EngineError};
use math::{Fixed, Raw};

use crate::{ComponentError, EntityId, Transform, World};

const FIX_BYTES: usize = std::mem::size_of::<Raw>();
const FIX_OFF: usize = 12;
const B_OFF: usize = FIX_OFF + FIX_BYTES;
pub const COMMAND_RECORD_BYTES: usize = if FIX_BYTES == 4 {
    24
} else {
    B_OFF + FIX_BYTES
};
const VERSION: u8 = 1;
const OP_SET_POS: u8 = 1;
const OP_SET_VEL: u8 = 2;
const OP_KILL: u8 = 3;
const OP_DRAW_RECT: u8 = 4;
const MAX_DRAW_SIZE: i32 = 4096;

#[derive(Debug, Default, Clone)]
pub struct CommandBuffer {
    bytes: Vec<u8>,
}

impl CommandBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(records: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(records * COMMAND_RECORD_BYTES),
        }
    }

    /// Host/test entry point for untrusted bytes (malformed input must fail).
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
    }

    pub fn len(&self) -> usize {
        self.bytes.len() / COMMAND_RECORD_BYTES
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn push_set_pos(&mut self, entity: EntityId, x: Fixed, y: Fixed) {
        self.push(OP_SET_POS, entity, x, y);
    }

    pub fn push_set_vel(&mut self, entity: EntityId, vx: Fixed, vy: Fixed) {
        self.push(OP_SET_VEL, entity, vx, vy);
    }

    pub fn push_kill(&mut self, entity: EntityId) {
        self.push(OP_KILL, entity, Fixed::ZERO, Fixed::ZERO);
    }

    /// Groups a draw command with script mutations; validated before emitting.
    pub fn push_draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        let mut rec = [0u8; COMMAND_RECORD_BYTES];
        rec[0] = OP_DRAW_RECT;
        rec[1] = VERSION;
        rec[2] = color;
        rec[4..8].copy_from_slice(&x.to_le_bytes());
        rec[8..12].copy_from_slice(&y.to_le_bytes());
        rec[FIX_OFF..B_OFF].copy_from_slice(&Raw::from(w).to_le_bytes());
        rec[B_OFF..B_OFF + FIX_BYTES].copy_from_slice(&Raw::from(h).to_le_bytes());
        self.bytes.extend_from_slice(&rec);
    }

    fn push(&mut self, op: u8, entity: EntityId, a: Fixed, b: Fixed) {
        let mut rec = [0u8; COMMAND_RECORD_BYTES];
        rec[0] = op;
        rec[1] = VERSION;
        rec[4..12].copy_from_slice(&entity.raw().to_le_bytes());
        rec[FIX_OFF..B_OFF].copy_from_slice(&a.to_bits().to_le_bytes());
        rec[B_OFF..B_OFF + FIX_BYTES].copy_from_slice(&b.to_bits().to_le_bytes());
        self.bytes.extend_from_slice(&rec);
    }

    /// Applies only world mutations (draw records are validated, no sink).
    pub fn apply(&self, world: &mut World) -> Result<usize, EngineError> {
        let mut ignored = Vec::new();
        self.apply_with(world, &mut ignored)
    }

    /// Two-phase apply: decode/validate every record (size, version, reserved
    /// bytes, opcode, live handles/components, draw bounds) then mutate world
    /// and append draw commands. Any error leaves both untouched.
    pub fn apply_with(
        &self,
        world: &mut World,
        commands: &mut Vec<Command>,
    ) -> Result<usize, EngineError> {
        let records = decode_all(&self.bytes)?;
        for rec in &records {
            validate(world, rec)?;
        }
        for rec in records {
            match rec.op {
                OP_SET_POS => {
                    let id = EntityId::from_raw(rec.raw);
                    world
                        .set_transform(
                            id,
                            Transform {
                                x: Fixed::from_bits(rec.a),
                                y: Fixed::from_bits(rec.b),
                            },
                        )
                        .map_err(|e| to_err(e, id))?;
                }
                OP_SET_VEL => {
                    let id = EntityId::from_raw(rec.raw);
                    world
                        .set_velocity(id, Fixed::from_bits(rec.a), Fixed::from_bits(rec.b))
                        .map_err(|e| to_err(e, id))?;
                }
                OP_KILL => {
                    let id = EntityId::from_raw(rec.raw);
                    world.kill(id).map_err(|e| to_err(e, id))?;
                }
                OP_DRAW_RECT => {
                    commands.push(Command::Rect {
                        x: rec.raw as u32 as i32,
                        y: (rec.raw >> 32) as u32 as i32,
                        w: raw_i32(rec.a),
                        h: raw_i32(rec.b),
                        color: rec.extra,
                    });
                }
                _ => unreachable!("decode_all validated opcode"),
            }
        }
        Ok(records_len(&self.bytes))
    }
}

#[derive(Debug, Clone, Copy)]
struct Record {
    op: u8,
    extra: u8,
    raw: u64,
    a: Raw,
    b: Raw,
}

#[allow(clippy::unnecessary_cast)]
fn raw_i32(value: Raw) -> i32 {
    value as i32
}

fn read_raw(bytes: &[u8]) -> Raw {
    const N: usize = std::mem::size_of::<Raw>();
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes[..N]);
    Raw::from_le_bytes(out)
}

fn records_len(bytes: &[u8]) -> usize {
    bytes.len() / COMMAND_RECORD_BYTES
}

fn malformed(msg: &str) -> EngineError {
    EngineError::new(
        "E172",
        format!("malformed command buffer: {msg}"),
        "send complete v1 records produced by CommandBuffer",
    )
}

fn decode_all(bytes: &[u8]) -> Result<Vec<Record>, EngineError> {
    if !bytes.len().is_multiple_of(COMMAND_RECORD_BYTES) {
        return Err(malformed("truncated record"));
    }
    let mut out = Vec::with_capacity(records_len(bytes));
    let (chunks, _) = bytes.as_chunks::<COMMAND_RECORD_BYTES>();
    for chunk in chunks {
        if chunk[1] != VERSION {
            return Err(malformed("unsupported record version"));
        }
        if chunk[3] != 0
            || chunk[B_OFF + FIX_BYTES..COMMAND_RECORD_BYTES]
                .iter()
                .any(|b| *b != 0)
        {
            return Err(malformed("non-zero reserved bytes"));
        }
        let op = chunk[0];
        if !matches!(op, OP_SET_POS | OP_SET_VEL | OP_KILL | OP_DRAW_RECT) {
            return Err(malformed("unknown opcode"));
        }
        if op != OP_DRAW_RECT && chunk[2] != 0 {
            return Err(malformed("non-zero reserved bytes"));
        }
        let raw = u64::from_le_bytes(chunk[4..12].try_into().unwrap_or([0; 8]));
        let a = read_raw(&chunk[FIX_OFF..B_OFF]);
        let b = read_raw(&chunk[B_OFF..B_OFF + FIX_BYTES]);
        if op == OP_KILL && (a != 0 || b != 0) {
            return Err(malformed("kill record carries arguments"));
        }
        out.push(Record {
            op,
            extra: chunk[2],
            raw,
            a,
            b,
        });
    }
    Ok(out)
}

fn validate(world: &World, rec: &Record) -> Result<(), EngineError> {
    if rec.op == OP_DRAW_RECT {
        let max = Raw::from(MAX_DRAW_SIZE);
        if rec.a <= 0 || rec.b <= 0 || rec.a > max || rec.b > max {
            return Err(malformed("draw rect size out of range"));
        }
        return Ok(());
    }
    let id = EntityId::from_raw(rec.raw);
    match world.lifecycle(id) {
        Ok(crate::Lifecycle::Active) => {}
        _ => return Err(malformed(&format!("stale or inactive handle {id}"))),
    }
    if rec.op != OP_KILL && world.transform(id).is_err() {
        return Err(malformed(&format!("entity {id} has no Transform")));
    }
    Ok(())
}

fn to_err(e: ComponentError, id: EntityId) -> EngineError {
    crate::error::to_engine_error(e, id)
}
