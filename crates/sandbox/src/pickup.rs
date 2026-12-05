//! One click-to-pick-up intent, cancelled by changes of movement context.
use sandbox_net::movement::Snapshot;
use std::time::{Duration, Instant};
#[derive(Clone, Copy)]
pub struct Intent {
    pub identity: u32,
    position: [u16; 2],
    map: u32,
    epoch: u64,
    since: Instant,
}
#[derive(Debug, PartialEq, Eq)]
pub enum State {
    Waiting,
    Ready,
    Cancelled,
}
impl Intent {
    pub fn new(identity: u32, position: [u16; 2], movement: Snapshot) -> Self {
        Self {
            identity,
            position,
            map: movement.location.map,
            epoch: movement.epoch,
            since: Instant::now(),
        }
    }
    pub fn poll(&self, movement: Snapshot, item: Option<[u16; 2]>, presented: [f32; 2]) -> State {
        if movement.location.map != self.map
            || movement.epoch != self.epoch
            || item != Some(self.position)
            || self.since.elapsed() > Duration::from_secs(30)
        {
            State::Cancelled
        } else if movement.destination() == self.position
            && movement.step.is_none()
            && presented
                .iter()
                .zip(self.position)
                .all(|(a, b)| (*a - f32::from(b)).abs() < 0.0001)
        {
            State::Ready
        } else {
            State::Waiting
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pickup_waits_for_the_last_step_and_rejects_stale_context() {
        let mut movement = Snapshot {
            identity: 1,
            location: sandbox_net::packet::WorldLocation {
                map: 1002,
                x: 10,
                y: 10,
                facing: 0,
            },
            epoch: 7,
            step: None,
            previous_step: None,
            sent: 0,
            confirmed: None,
            social: None,
            social_echo: None,
        };
        let intent = Intent::new(42, [11, 10], movement);
        assert_eq!(
            intent.poll(movement, Some([11, 10]), [11.0, 10.0]),
            State::Waiting
        );
        movement.location.x = 11;
        movement.step = Some(sandbox_net::movement::Step {
            from: [10, 10],
            to: [11, 10],
            kind: sandbox_net::movement::Kind::Walk {
                running: true,
                right_foot: false,
            },
            started: Instant::now(),
            duration: Duration::from_millis(200),
            sequence: 1,
        });
        assert_eq!(
            intent.poll(movement, Some([11, 10]), [11.0, 10.0]),
            State::Waiting
        );
        movement.step = None;
        assert_eq!(
            intent.poll(movement, Some([11, 10]), [10.5, 10.0]),
            State::Waiting
        );
        assert_eq!(
            intent.poll(movement, Some([11, 10]), [11.0, 10.0]),
            State::Ready
        );
        assert_eq!(intent.poll(movement, None, [11.0, 10.0]), State::Cancelled);
        assert_eq!(
            intent.poll(movement, Some([12, 10]), [11.0, 10.0]),
            State::Cancelled
        );
        movement.epoch += 1;
        assert_eq!(
            intent.poll(movement, Some([11, 10]), [11.0, 10.0]),
            State::Cancelled
        );
        movement.epoch -= 1;
        movement.location.map = 1036;
        assert_eq!(
            intent.poll(movement, Some([11, 10]), [11.0, 10.0]),
            State::Cancelled
        );
    }
}
