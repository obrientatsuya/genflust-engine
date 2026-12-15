//! Contadores e combos reais do Live View (ENG-08-05-S02): derivados apenas
//! dos eventos observados; erro/reset derruba a sequência e task_done após
//! falha não celebra tarefa incompleta.
use std::collections::VecDeque;

use api::{ObservationEvent, Value};

pub const WINDOW_TICKS: u64 = 60 * 60; // 1 minuto a 60Hz

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveMetrics {
    pub check_streak: u64,
    pub best_check_streak: u64,
    pub test_pass_streak: u64,
    pub tests_passed: u64,
    pub tests_failed: u64,
    pub errors: u64,
    pub task_done: u64,
    pub rejected_tasks: u64,
    pub last_failure: bool,
    cycle_ticks: VecDeque<u64>,
    clock_tick: u64,
}

impl LiveMetrics {
    pub fn on_event(&mut self, event: &ObservationEvent) {
        self.clock_tick = self.clock_tick.max(event.tick);
        match event.kind.as_str() {
            "check_ok" => {
                self.check_streak += 1;
                self.best_check_streak = self.best_check_streak.max(self.check_streak);
                self.last_failure = false;
            }
            "check_fail" => {
                self.check_streak = 0;
                self.test_pass_streak = 0;
                self.errors += 1;
                self.last_failure = true;
            }
            "test_pass" => {
                self.test_pass_streak += 1;
                self.tests_passed += 1;
                self.last_failure = false;
                if self.check_streak > 0 {
                    self.cycle_ticks.push_back(event.tick);
                }
            }
            "test_fail" => {
                self.test_pass_streak = 0;
                self.tests_failed += 1;
                self.errors += 1;
                self.last_failure = true;
            }
            "error" => {
                self.check_streak = 0;
                self.test_pass_streak = 0;
                self.errors += 1;
                self.last_failure = true;
            }
            "task_done" => {
                let payload_ok = event.field("ok").as_deref() != Some("false");
                if payload_ok && !self.last_failure {
                    self.task_done += 1;
                } else {
                    self.rejected_tasks += 1;
                }
            }
            _ => {}
        }
        self.trim();
    }

    pub fn set_clock_tick(&mut self, tick: u64) {
        self.clock_tick = self.clock_tick.max(tick);
        self.trim();
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn cycles_per_minute(&self) -> usize {
        self.cycle_ticks.len()
    }

    fn trim(&mut self) {
        let floor = self.clock_tick.saturating_sub(WINDOW_TICKS);
        while self.cycle_ticks.front().is_some_and(|t| *t < floor) {
            self.cycle_ticks.pop_front();
        }
    }

    pub fn summary_value(&self) -> Value {
        Value::map(vec![
            ("check_streak".into(), Value::i(self.check_streak as i64)),
            (
                "best_check_streak".into(),
                Value::i(self.best_check_streak as i64),
            ),
            (
                "test_pass_streak".into(),
                Value::i(self.test_pass_streak as i64),
            ),
            ("tests_passed".into(), Value::i(self.tests_passed as i64)),
            ("tests_failed".into(), Value::i(self.tests_failed as i64)),
            (
                "cycles_per_min".into(),
                Value::i(self.cycles_per_minute() as i64),
            ),
            ("task_done".into(), Value::i(self.task_done as i64)),
            (
                "rejected_tasks".into(),
                Value::i(self.rejected_tasks as i64),
            ),
            ("errors".into(), Value::i(self.errors as i64)),
        ])
    }
}
