//! Medição do loop headless (ENG-02-09): acumula ns por fase quando ligada.
//! Desligada é `None` no `Project`; o caminho normal não chama `Instant`.

use std::time::Instant;

use api::{EngineError, Value};

pub struct Profile {
    frames: u64,
    barrier_ns: u128,
    tick_ns: u128,
    raster_ns: u128,
    hash_ns: u128,
}

impl Profile {
    pub fn new() -> Self {
        Self {
            frames: 0,
            barrier_ns: 0,
            tick_ns: 0,
            raster_ns: 0,
            hash_ns: 0,
        }
    }

    pub fn add(&mut self, barrier_ns: u128, tick_ns: u128, raster_ns: u128, hash_ns: u128) {
        self.frames += 1;
        self.barrier_ns += barrier_ns;
        self.tick_ns += tick_ns;
        self.raster_ns += raster_ns;
        self.hash_ns += hash_ns;
    }

    pub fn table(&self, hash: u64) -> Value {
        let frames = self.frames.max(1);
        let ms = |ns: u128| format!("{:.3}", ns as f64 / frames as f64 / 1_000_000.0);
        let total = self.barrier_ns + self.tick_ns + self.raster_ns + self.hash_ns;
        Value::table(
            vec![
                "frames".into(),
                "frame_ms".into(),
                "barrier_ms".into(),
                "tick_ms".into(),
                "raster_ms".into(),
                "hash_ms".into(),
                "hash".into(),
            ],
            vec![vec![
                Value::s(self.frames.to_string()),
                Value::s(ms(total)),
                Value::s(ms(self.barrier_ns)),
                Value::s(ms(self.tick_ns)),
                Value::s(ms(self.raster_ns)),
                Value::s(ms(self.hash_ns)),
                Value::s(format!("{hash:016x}")),
            ]],
        )
    }
}

impl Default for Profile {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn since(start: Option<Instant>, end: Option<Instant>) -> u128 {
    match (start, end) {
        (Some(start), Some(end)) => end.duration_since(start).as_nanos(),
        _ => 0,
    }
}

/// Executa `engine profile` e imprime a média por fase.
pub fn run(
    root: &std::path::Path,
    seed: u64,
    frames: u64,
    fmt: &dyn api::Formatter,
) -> Result<i32, EngineError> {
    let mut project = crate::Project::build(root, seed)?;
    project.start_profiling();
    project.run_frames(frames)?;
    let profile = project.take_profile().unwrap_or_default();
    print!(
        "{}",
        fmt.format("profile", &profile.table(project.frame_hash))
    );
    Ok(0)
}

/// Executa `engine bench`: tempo total e fps headless.
pub fn bench(
    root: &std::path::Path,
    seed: u64,
    frames: u64,
    fmt: &dyn api::Formatter,
) -> Result<i32, EngineError> {
    let mut project = crate::Project::build(root, seed)?;
    let start = Instant::now();
    project.run_frames(frames)?;
    let elapsed = start.elapsed().as_secs_f64();
    let fps = if elapsed > 0.0 {
        frames as f64 / elapsed
    } else {
        0.0
    };
    let frame_ms = if frames > 0 {
        elapsed * 1000.0 / frames as f64
    } else {
        0.0
    };
    let table = Value::table(
        vec![
            "frames".into(),
            "fps".into(),
            "frame_ms".into(),
            "hash".into(),
        ],
        vec![vec![
            Value::s(frames.to_string()),
            Value::s(format!("{fps:.1}")),
            Value::s(format!("{frame_ms:.3}")),
            Value::s(format!("{:016x}", project.frame_hash)),
        ]],
    );
    print!("{}", fmt.format("bench", &table));
    Ok(0)
}
