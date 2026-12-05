//! Entrance checks run between committed steps, independently of redraws.
use crate::{Result, movement::Snapshot};
use std::time::Instant;
#[derive(Default)]
pub struct Portals {
    epoch: Option<u64>,
    map: Option<u32>,
    points: Vec<[u16; 2]>,
    latched: bool,
}
impl Portals {
    pub fn configure(&mut self, state: Snapshot, points: Vec<[u16; 2]>) -> Result<()> {
        if points.len() > 4096 {
            return Err("Too many portal entrances".into());
        }
        self.epoch = Some(state.epoch);
        self.map = Some(state.location.map);
        self.points = points;
        self.latched = self.near(state).is_some();
        Ok(())
    }
    fn near(&self, state: Snapshot) -> Option<[u16; 2]> {
        self.points
            .iter()
            .copied()
            .find(|p| p[0].abs_diff(state.location.x) <= 1 && p[1].abs_diff(state.location.y) <= 1)
    }
    pub fn poll(&mut self, state: Snapshot, now: Instant) -> Option<[u16; 2]> {
        if self.map != Some(state.location.map) {
            return None;
        }
        if self.epoch != Some(state.epoch) {
            self.epoch = Some(state.epoch);
            self.latched = self.near(state).is_some();
            return None;
        }
        if state
            .step
            .is_some_and(|s| now.saturating_duration_since(s.started) < s.duration)
        {
            return None;
        }
        let entrance = self.near(state);
        let fire = entrance.is_some() && !self.latched;
        self.latched = entrance.is_some();
        entrance.filter(|_| fire)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        movement::{Kind, Step},
        packet::WorldLocation,
    };
    use std::time::Duration;
    #[test]
    fn arrival_is_latched_and_reentry_fires_once_between_steps() {
        let now = Instant::now();
        let mut state = Snapshot {
            identity: 1,
            location: WorldLocation {
                map: 1002,
                x: 10,
                y: 10,
                facing: 0,
            },
            epoch: 3,
            step: None,
            previous_step: None,
            sent: 0,
            confirmed: None,
            social: None,
            social_echo: None,
        };
        let mut gates = Portals::default();
        gates.configure(state, vec![[10, 10]]).unwrap();
        assert!(gates.poll(state, now).is_none());
        state.location.x = 12;
        assert!(gates.poll(state, now).is_none());
        state.location.x = 11;
        state.step = Some(Step {
            from: [12, 10],
            to: [11, 10],
            kind: Kind::Walk {
                running: true,
                right_foot: false,
            },
            started: now,
            duration: Duration::from_millis(200),
            sequence: 1,
        });
        assert!(
            gates
                .poll(state, now + Duration::from_millis(199))
                .is_none()
        );
        assert_eq!(
            gates.poll(state, now + Duration::from_millis(200)),
            Some([10, 10])
        );
        assert!(gates.poll(state, now + Duration::from_secs(3)).is_none());
        state.epoch = 4;
        state.location.x = 12;
        gates.poll(state, now + Duration::from_secs(3));
        state.location.x = 10;
        assert_eq!(
            gates.poll(state, now + Duration::from_secs(3)),
            Some([10, 10])
        );
        state.location.map = 1006;
        state.location.x = 12;
        gates.poll(state, now + Duration::from_secs(3));
        state.location.x = 10;
        assert!(gates.poll(state, now + Duration::from_secs(3)).is_none());
    }
}
