//! Wall-clock fixed-step accumulator shared by Live View and VFX preview:
//! simulation advances 60 ticks per real second even when UI frames are slow.

const TICK_MS: f64 = 1000.0 / 60.0;
const MAX_STEPS: u32 = 4;
const MAX_ELAPSED_MS: f64 = 100.0;

#[derive(Debug, Default)]
pub(crate) struct StepClock {
    accum_ms: f64,
}

impl StepClock {
    pub(crate) fn reset(&mut self) {
        self.accum_ms = 0.0;
    }

    /// Feed real elapsed milliseconds; returns how many fixed 60 Hz steps to run.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) -> u32 {
        let elapsed = if elapsed_ms.is_finite() {
            elapsed_ms.clamp(0.0, MAX_ELAPSED_MS)
        } else {
            0.0
        };
        self.accum_ms += elapsed;
        let mut steps = 0;
        while self.accum_ms >= TICK_MS && steps < MAX_STEPS {
            self.accum_ms -= TICK_MS;
            steps += 1;
        }
        if steps == MAX_STEPS {
            self.accum_ms = 0.0;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_fixed_steps_from_wall_time() {
        let mut clock = StepClock::default();
        assert_eq!(clock.advance(16.0), 0);
        assert_eq!(clock.advance(17.0), 1);
        assert_eq!(clock.advance(50.0), 3);
    }

    #[test]
    fn caps_catch_up_after_a_long_stall() {
        let mut clock = StepClock::default();
        assert_eq!(clock.advance(10_000.0), MAX_STEPS);
        assert_eq!(clock.advance(0.0), 0);
        assert_eq!(clock.advance(17.0), 1);
    }
}
