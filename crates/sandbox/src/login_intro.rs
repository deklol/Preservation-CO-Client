//! Original loginFlash.swf sprite 11: one 27-frame opening at 30 Hz.
use std::time::Duration;
pub const FRAMES: usize = 27;
#[derive(Default)]
pub struct Playback {
    started: Option<Duration>,
    final_presented: bool,
}
impl Playback {
    pub fn frame(&self, now: Duration) -> usize {
        self.started.map_or(1, |start| {
            (now.saturating_sub(start).as_nanos() * 30 / 1_000_000_000).min((FRAMES - 1) as u128)
                as usize
                + 1
        })
    }
    pub fn presented(&mut self, now: Duration) {
        self.started.get_or_insert(now);
        if self.frame(now) == FRAMES {
            self.final_presented = true;
        }
    }
    pub fn finished(&self, now: Duration) -> bool {
        self.final_presented
            && self
                .started
                .is_some_and(|start| now.saturating_sub(start) >= Duration::from_millis(900))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waits_for_presentation_then_uses_authored_time_and_holds_the_end() {
        let mut clip = Playback::default();
        assert_eq!(clip.frame(Duration::from_secs(60)), 1);
        clip.presented(Duration::from_secs(60));
        for (elapsed, frame) in [
            (0, 1),
            (33_333_334, 2),
            (400_000_000, 13),
            (866_666_667, 27),
        ] {
            assert_eq!(
                clip.frame(Duration::from_secs(60) + Duration::from_nanos(elapsed)),
                frame
            );
        }
        assert!(!clip.finished(Duration::from_secs(70)));
        clip.presented(Duration::from_secs(70));
        assert!(clip.finished(Duration::from_secs(70)));
        assert_eq!(clip.frame(Duration::from_secs(90)), 27);
    }
}
