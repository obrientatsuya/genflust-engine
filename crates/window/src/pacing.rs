//! Pacing do loop de janela: tick fixo, catch-up limitado e reset em
//! suspensão (ENG-02-02-S03/S04). A medição é feita em torno de tick/present.

use std::fmt;
use std::time::Duration;

/// 60 Hz em nanossegundos (mesmo timestep do `api::TICK_DT`).
pub const TICK: Duration = Duration::from_nanos(16_666_667);

/// Opções do loop de janela.
#[derive(Debug, Clone, Copy)]
pub struct WindowOptions {
    /// Limite de frame do engine (WaitUntil). `softbuffer` não expõe vsync de
    /// hardware; desligar faz o loop rodar sem espera, ainda tickando a 60 Hz.
    pub vsync: bool,
    /// Imprime o resumo de frames/ticks/latência ao fechar.
    pub stats: bool,
    /// Máximo de ticks de simulação em um frame (evita espiral de catch-up).
    pub max_catch_up: u32,
    /// Gap acima disso (sleep/suspensão) descarta o acumulado.
    pub max_gap: Duration,
    /// Auto-fecha depois de N ticks (medição/teste); `None` = até fechar.
    pub max_frames: Option<u64>,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            vsync: true,
            stats: false,
            max_catch_up: 4,
            max_gap: Duration::from_millis(250),
            max_frames: None,
        }
    }
}

/// Acumulador de tempo real → ticks fixos, com limite de catch-up.
#[derive(Debug, Clone)]
pub struct Pacer {
    tick: Duration,
    max_catch_up: u32,
    max_gap: Duration,
    accumulator: Duration,
    dropped: u64,
}

impl Pacer {
    pub fn new(tick: Duration, max_catch_up: u32, max_gap: Duration) -> Self {
        Self {
            tick,
            max_catch_up: max_catch_up.max(1),
            max_gap,
            accumulator: Duration::ZERO,
            dropped: 0,
        }
    }

    pub fn from_options(options: WindowOptions) -> Self {
        Self::new(TICK, options.max_catch_up, options.max_gap)
    }

    /// Avança o relógio e devolve quantos ticks rodar neste frame (0..=max).
    /// Gap de suspensão zera o acumulado; excesso de catch-up é descartado.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        self.dropped = 0;
        if elapsed > self.max_gap {
            self.accumulator = Duration::ZERO;
            return 0;
        }
        self.accumulator += elapsed;
        let tick_nanos = self.tick.as_nanos();
        let mut ticks = (self.accumulator.as_nanos() / tick_nanos) as u32;
        if ticks > self.max_catch_up {
            self.dropped = u64::from(ticks - self.max_catch_up);
            ticks = self.max_catch_up;
            self.accumulator = Duration::ZERO;
        } else {
            self.accumulator = self
                .accumulator
                .saturating_sub(self.tick.saturating_mul(ticks));
        }
        ticks
    }

    /// Ticks descartados no último `advance` (catch-up acima do limite).
    pub fn dropped_last(&self) -> u64 {
        self.dropped
    }

    /// Tempo até o próximo tick; nunca zero para não busy-loop.
    pub fn next_wait(&self) -> Duration {
        self.tick
            .saturating_sub(self.accumulator)
            .max(Duration::from_millis(1))
    }

    pub fn reset(&mut self) {
        self.accumulator = Duration::ZERO;
        self.dropped = 0;
    }
}

/// Acumulador de medições do loop (tick e present).
#[derive(Debug, Default, Clone)]
pub struct FrameStats {
    frames: u64,
    ticks: u64,
    dropped: u64,
    tick_nanos: u128,
    present_nanos: u128,
    elapsed_nanos: u128,
}

impl FrameStats {
    pub fn record_elapsed(&mut self, elapsed: Duration) {
        self.elapsed_nanos += elapsed.as_nanos();
    }

    pub fn record_frame(&mut self) {
        self.frames += 1;
    }

    pub fn record_tick(&mut self, elapsed: Duration) {
        self.ticks += 1;
        self.tick_nanos += elapsed.as_nanos();
    }

    pub fn record_present(&mut self, elapsed: Duration) {
        self.present_nanos += elapsed.as_nanos();
    }

    pub fn record_dropped(&mut self, dropped: u64) {
        self.dropped = self.dropped.saturating_add(dropped);
    }

    pub fn summary(&self) -> StatsSummary {
        StatsSummary {
            frames: self.frames,
            ticks: self.ticks,
            dropped: self.dropped,
            tick_avg_ms: average_ms(self.tick_nanos, self.ticks),
            present_avg_ms: average_ms(self.present_nanos, self.frames),
            fps: if self.elapsed_nanos == 0 {
                0.0
            } else {
                self.frames as f64 / (self.elapsed_nanos as f64 / 1e9)
            },
        }
    }
}

fn average_ms(total_nanos: u128, count: u64) -> f64 {
    if count == 0 {
        0.0
    } else {
        total_nanos as f64 / count as f64 / 1e6
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatsSummary {
    pub frames: u64,
    pub ticks: u64,
    pub dropped: u64,
    pub tick_avg_ms: f64,
    pub present_avg_ms: f64,
    pub fps: f64,
}

impl fmt::Display for StatsSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "window: frames={} ticks={} dropped={} tick_avg={:.2}ms present_avg={:.2}ms fps={:.1}",
            self.frames, self.ticks, self.dropped, self.tick_avg_ms, self.present_avg_ms, self.fps
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameStats, Pacer, TICK};
    use std::time::Duration;

    fn pacer() -> Pacer {
        Pacer::new(Duration::from_millis(16), 3, Duration::from_millis(250))
    }

    #[test]
    fn pacer_accumulates_and_limits_catch_up() {
        let mut pacer = pacer();
        assert_eq!(pacer.advance(Duration::ZERO), 0);
        assert_eq!(pacer.advance(Duration::from_millis(32)), 2);
        assert_eq!(pacer.advance(Duration::from_millis(64)), 3, "cap de 3");
        assert_eq!(pacer.dropped_last(), 1, "1 tick descartado");
        assert_eq!(pacer.advance(Duration::from_millis(16)), 1);
    }

    #[test]
    fn suspension_gap_resets_instead_of_bursting() {
        let mut pacer = pacer();
        assert_eq!(pacer.advance(Duration::from_secs(10)), 0);
        assert_eq!(pacer.next_wait(), Duration::from_millis(16));
        assert_eq!(pacer.advance(Duration::from_millis(16)), 1);
    }

    #[test]
    fn next_wait_never_zero() {
        let mut pacer = pacer();
        pacer.advance(Duration::from_millis(15));
        assert!(pacer.next_wait() >= Duration::from_millis(1));
        pacer.advance(TICK);
        assert!(pacer.next_wait() >= Duration::from_millis(1));
    }

    #[test]
    fn stats_average_and_fps() {
        let mut stats = FrameStats::default();
        stats.record_elapsed(Duration::from_millis(16));
        stats.record_elapsed(Duration::from_millis(16));
        stats.record_frame();
        stats.record_frame();
        stats.record_tick(Duration::from_micros(500));
        stats.record_tick(Duration::from_micros(1500));
        stats.record_present(Duration::from_millis(2));
        stats.record_dropped(3);
        let summary = stats.summary();
        assert_eq!((summary.frames, summary.ticks, summary.dropped), (2, 2, 3));
        assert!((summary.tick_avg_ms - 1.0).abs() < 0.001);
        assert!((summary.present_avg_ms - 1.0).abs() < 0.001);
        assert!((summary.fps - 62.5).abs() < 0.001);
    }
}
