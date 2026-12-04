//! Fixed-step accumulator: wall time in, whole simulation ticks out.

use std::time::{Duration, Instant};

use omni_core::simulation::MAX_STEPS_PER_FRAME;
use omni_core::FIXED_DT;

/// Turns elapsed real time into a count of `FIXED_DT` steps, in integer
/// nanoseconds so no float error builds up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accumulator {
    step_ns: u64,
    acc_ns: u64,
    dropped: u64,
}

impl Default for Accumulator {
    fn default() -> Self {
        Self::new()
    }
}

impl Accumulator {
    /// Accumulator for [`FIXED_DT`].
    pub fn new() -> Self {
        Self {
            step_ns: (f64::from(FIXED_DT) * 1e9).round() as u64,
            acc_ns: 0,
            dropped: 0,
        }
    }

    /// Adds `elapsed` and returns how many steps to run now, at most
    /// [`MAX_STEPS_PER_FRAME`]. When more are due the backlog is dropped
    /// (the simulation slows down instead of spiralling).
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        let elapsed = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        self.acc_ns = self.acc_ns.saturating_add(elapsed);
        let due = self.acc_ns / self.step_ns;
        if due > u64::from(MAX_STEPS_PER_FRAME) {
            self.dropped += due - u64::from(MAX_STEPS_PER_FRAME);
            self.acc_ns %= self.step_ns;
            MAX_STEPS_PER_FRAME
        } else {
            self.acc_ns -= due * self.step_ns;
            due as u32
        }
    }

    /// Steps skipped because of the per-frame cap.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }
}

/// When the next redraw may start after a frame that began at `start` and
/// kept the main thread busy for `busy`: one `interval` later, but never
/// sooner than `busy` after it ended. Slow frames (v2 scenes take hundreds
/// of ms) then leave the main run loop idle at least half the time, so input
/// and accessibility queries are answered between frames.
pub fn next_redraw(start: Instant, busy: Duration, interval: Duration) -> Instant {
    start + interval.max(busy * 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_frames_leave_the_main_thread_idle() {
        let t = Instant::now();
        let iv = Duration::from_millis(16);
        // Fast frame: normal cadence.
        assert_eq!(next_redraw(t, Duration::from_millis(5), iv), t + iv);
        // Busy 500 ms: next start 1 s after this start = 500 ms idle.
        assert_eq!(
            next_redraw(t, Duration::from_millis(500), iv),
            t + Duration::from_millis(1000)
        );
    }

    const STEP: Duration = Duration::from_nanos(16_666_667);

    #[test]
    fn whole_steps_and_remainder_carry() {
        let mut a = Accumulator::new();
        assert_eq!(a.advance(Duration::from_millis(10)), 0);
        assert_eq!(
            a.advance(Duration::from_millis(10)),
            1,
            "20 ms = 1 step + 3.3 ms"
        );
        assert_eq!(
            a.advance(Duration::from_millis(14)),
            1,
            "3.3 + 14 = 17.3 ms"
        );
        assert_eq!(a.advance(STEP * 3), 3);
        assert_eq!(a.dropped(), 0);
    }

    #[test]
    fn sixty_steps_per_second() {
        let mut a = Accumulator::new();
        let total: u32 = (0..1000).map(|_| a.advance(Duration::from_millis(1))).sum();
        assert_eq!(total, 59, "1.000 s / 16.666667 ms = 59.99");
        assert_eq!(a.advance(Duration::from_millis(1)), 1);
    }

    #[test]
    fn long_stall_is_clamped() {
        let mut a = Accumulator::new();
        assert_eq!(a.advance(Duration::from_secs(2)), MAX_STEPS_PER_FRAME);
        assert_eq!(
            a.dropped(),
            2_000_000_000 / 16_666_667 - u64::from(MAX_STEPS_PER_FRAME)
        );
        assert_eq!(
            a.advance(Duration::ZERO),
            0,
            "backlog dropped, not replayed"
        );
        assert_eq!(a.advance(Duration::MAX), MAX_STEPS_PER_FRAME);
    }
}
