use std::time::Duration;

pub const STEP: Duration = Duration::from_millis(10);
pub const MAX_GAP: Duration = Duration::from_secs(1);

/// Fixed simulation time with a bounded catch-up policy. A suspended window
/// resets its remainder; ordinary stalls up to one second retain elapsed time.
#[derive(Default)]
pub struct SimulationClock {
    remainder: Duration,
    elapsed: Duration,
}
impl SimulationClock {
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        if elapsed > MAX_GAP {
            self.reset();
            return 0;
        }
        self.remainder += elapsed;
        let steps = (self.remainder.as_nanos() / STEP.as_nanos()) as u32;
        self.remainder -= STEP * steps;
        self.elapsed += STEP * steps;
        steps
    }
    pub fn reset(&mut self) {
        self.remainder = Duration::ZERO;
    }
    pub fn alpha(&self) -> f32 {
        self.remainder.as_secs_f32() / STEP.as_secs_f32()
    }
    pub fn presentation_seconds(&self) -> f32 {
        (self.elapsed + self.remainder)
            .saturating_sub(STEP)
            .as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_partitioning_preserves_elapsed_time_and_interpolation() {
        for fps in [5u64, 30, 60, 144, 240] {
            let mut clock = SimulationClock::default();
            let mut previous = Duration::ZERO;
            let mut steps = 0;
            for frame in 1..=fps * 4 {
                let now = Duration::from_nanos(frame * 1_000_000_000 / fps);
                steps += clock.advance(now - previous);
                assert!((0.0..1.0).contains(&clock.alpha()));
                previous = now;
            }
            assert_eq!(steps, 400, "fps={fps}");
            assert!((clock.presentation_seconds() - 3.99).abs() < 0.0001);
        }
    }
    #[test]
    fn ordinary_stalls_catch_up_and_suspensions_do_not_teleport() {
        let mut clock = SimulationClock::default();
        assert_eq!(clock.advance(Duration::from_millis(250)), 25);
        assert_eq!(clock.advance(Duration::from_millis(5)), 0);
        clock.reset();
        assert_eq!(clock.advance(Duration::from_millis(5)), 0);
        assert_eq!(clock.advance(Duration::from_secs(30)), 0);
        assert_eq!(clock.advance(STEP), 1);
        assert_eq!(clock.elapsed, Duration::from_millis(260));
    }
    #[test]
    fn presentation_time_does_not_run_backwards_at_the_first_tick() {
        let mut clock = SimulationClock::default();
        let mut last = 0.0;
        for _ in 0..30 {
            clock.advance(Duration::from_millis(1));
            let time = clock.presentation_seconds();
            assert!(time >= last);
            last = time;
        }
    }
}
