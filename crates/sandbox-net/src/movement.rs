//! Real-time movement scheduling, independent of rendering and socket ownership.
use crate::{
    Result,
    packet::{Action, WorldLocation},
};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Walk { running: bool, right_foot: bool },
    Jump,
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub from: [u16; 2],
    pub to: [u16; 2],
    pub kind: Kind,
    pub started: Instant,
    pub duration: Duration,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub identity: u32,
    pub location: WorldLocation,
    pub epoch: u64,
    pub step: Option<Step>,
    pub previous_step: Option<Step>,
    pub sent: u64,
    pub confirmed: Option<[u16; 2]>,
    pub social: Option<SocialPose>,
    pub social_echo: Option<u32>,
}
#[derive(Clone, Copy, Debug)]
pub struct SocialPose {
    pub action: crate::social::Social,
    pub started: Instant,
    pub sequence: u64,
    pub cool: Option<CoolEcho>,
}
#[derive(Clone, Copy, Debug)]
pub struct CoolEcho {
    pub profession: u8,
    pub full_set: bool,
    pub started: Instant,
}
impl Snapshot {
    pub fn destination(self) -> [u16; 2] {
        [self.location.x, self.location.y]
    }
}

pub enum Plan {
    Route {
        epoch: u64,
        from: [u16; 2],
        cells: Vec<[u16; 2]>,
        running: bool,
        durations: [Duration; 4],
    },
    Jump {
        epoch: u64,
        from: [u16; 2],
        to: [u16; 2],
        duration: Duration,
        facing: u16,
    },
    Stop {
        epoch: u64,
    },
    Face {
        epoch: u64,
        facing: u16,
    },
    Social {
        epoch: u64,
        action: crate::social::Social,
    },
}
impl Plan {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Route {
                from,
                cells,
                durations,
                ..
            } => {
                if cells.len() > 256 || durations.iter().any(|d| !valid_duration(*d)) {
                    return Err("Invalid bounded movement route/timing".into());
                }
                let mut previous = *from;
                for cell in cells {
                    direction(previous, *cell)?;
                    previous = *cell;
                }
            }
            Self::Jump {
                from,
                to,
                duration,
                facing,
                ..
            } => {
                let dx = i64::from(to[0]) - i64::from(from[0]);
                let dy = i64::from(to[1]) - i64::from(from[1]);
                if dx * dx + dy * dy > 256
                    || from == to
                    || *facing > 7
                    || !valid_duration(*duration)
                {
                    return Err("Invalid jump distance/timing".into());
                }
            }
            Self::Stop { .. } => {}
            Self::Social { .. } => {}
            Self::Face { facing, .. } => {
                if *facing > 7 {
                    return Err("Invalid facing".into());
                }
            }
        }
        Ok(())
    }
    pub fn matches(&self, snapshot: Snapshot) -> bool {
        match self {
            Self::Route { epoch, from, .. } | Self::Jump { epoch, from, .. } => {
                *epoch == snapshot.epoch && *from == snapshot.destination()
            }
            Self::Stop { epoch } | Self::Face { epoch, .. } | Self::Social { epoch, .. } => {
                *epoch == snapshot.epoch
            }
        }
    }
}
fn valid_duration(duration: Duration) -> bool {
    (Duration::from_millis(5)..=Duration::from_secs(10)).contains(&duration)
}
pub const DIRECTIONS: [[i32; 2]; 8] = [
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
];
pub fn direction(from: [u16; 2], to: [u16; 2]) -> Result<u8> {
    let delta = [
        i32::from(to[0]) - i32::from(from[0]),
        i32::from(to[1]) - i32::from(from[1]),
    ];
    DIRECTIONS
        .iter()
        .position(|d| *d == delta)
        .map(|n| n as u8)
        .ok_or("Walk must advance one adjacent tile".into())
}
#[derive(Default)]
pub struct Movement {
    status_flags: u64,
    pub snapshot: Option<Snapshot>,
    route: VecDeque<[u16; 2]>,
    jump: Option<([u16; 2], Duration, u16)>,
    running: bool,
    durations: [Duration; 4],
    right_foot: bool,
    jumps: VecDeque<[u16; 2]>,
    face: Option<u16>,
    social: Option<crate::social::Social>,
}
impl Movement {
    pub fn set_status_flags(&mut self, flags: u64) {
        self.status_flags = flags;
    }
    pub fn transfer(&mut self, location: WorldLocation) {
        if let Some(old) = self.snapshot {
            self.activate(old.identity, location);
            if let Some(s) = &mut self.snapshot {
                s.epoch = old.epoch.wrapping_add(1);
            }
        }
    }
    pub fn activate(&mut self, identity: u32, location: WorldLocation) {
        *self = Self {
            snapshot: Some(Snapshot {
                identity,
                location,
                epoch: 0,
                step: None,
                previous_step: None,
                sent: 0,
                confirmed: Some([location.x, location.y]),
                social: None,
                social_echo: None,
            }),
            ..Self::default()
        };
    }
    pub fn plan(&mut self, plan: Plan) -> Result<()> {
        plan.validate()?;
        if !self.snapshot.is_some_and(|snapshot| plan.matches(snapshot)) {
            return Ok(());
        }
        self.route.clear();
        self.jump = None;
        self.face = None;
        self.social = None;
        match plan {
            Plan::Route {
                cells,
                running,
                durations,
                ..
            } => {
                self.route = cells.into();
                self.running = running;
                self.durations = durations;
            }
            Plan::Jump {
                to,
                duration,
                facing,
                ..
            } => self.jump = Some((to, duration, facing)),
            Plan::Stop { .. } => {}
            Plan::Face { facing, .. } => self.face = Some(facing),
            Plan::Social { action, .. } => self.social = Some(action),
        }
        Ok(())
    }
    pub fn advance(&mut self, now: Instant, timestamp: u32) -> Result<Option<Vec<u8>>> {
        let Some(snapshot) = &mut self.snapshot else {
            return Ok(None);
        };
        if snapshot
            .step
            .is_some_and(|step| now.saturating_duration_since(step.started) < step.duration)
        {
            return Ok(None);
        }
        let from = snapshot.destination();
        if let Some(action) = self.social.take() {
            snapshot.social_echo = None;
            snapshot.sent = snapshot.sent.wrapping_add(1);
            snapshot.social = Some(SocialPose {
                action,
                started: now,
                sequence: snapshot.sent,
                cool: None,
            });
            snapshot.step = None;
            snapshot.previous_step = None;
            return Ok(Some(
                Action {
                    timestamp,
                    identity: snapshot.identity,
                    data: action.id(),
                    x: from[0],
                    y: from[1],
                    facing: snapshot.location.facing,
                    subtype: 81,
                }
                .encode(),
            ));
        }
        if let Some(facing) = self.face.take() {
            snapshot.location.facing = facing;
            snapshot.step = None;
            snapshot.previous_step = None;
            return Ok(Some(
                Action {
                    timestamp,
                    identity: snapshot.identity,
                    data: 0,
                    x: from[0],
                    y: from[1],
                    facing,
                    subtype: 79,
                }
                .encode(),
            ));
        }
        let started = snapshot
            .step
            .and_then(|step| {
                let end = step.started + step.duration;
                (now.saturating_duration_since(end)
                    <= Duration::from_millis(50).min(step.duration / 2))
                .then_some(end)
            })
            .unwrap_or(now);
        let (to, kind, duration, packet) = if let Some((to, duration, facing)) = self.jump.take() {
            let bytes = Action {
                timestamp,
                identity: snapshot.identity,
                data: u32::from(to[0]) | (u32::from(to[1]) << 16),
                x: from[0],
                y: from[1],
                facing,
                subtype: 133,
            }
            .encode();
            snapshot.location.facing = facing;
            if self.jumps.len() == 64 {
                self.jumps.pop_front();
            }
            self.jumps.push_back(to);
            (
                to,
                Kind::Jump,
                crate::combat::locomotion_duration(duration, self.status_flags),
                bytes,
            )
        } else if let Some(to) = self.route.pop_front() {
            let facing = direction(from, to)?;
            let duration = crate::combat::locomotion_duration(
                self.durations[usize::from(self.running) * 2 + usize::from(self.right_foot)],
                self.status_flags,
            );
            let kind = Kind::Walk {
                running: self.running,
                right_foot: self.right_foot,
            };
            self.right_foot = !self.right_foot;
            let mut bytes = vec![0; 12];
            bytes[..2].copy_from_slice(&12_u16.to_le_bytes());
            bytes[2..4].copy_from_slice(&1005_u16.to_le_bytes());
            bytes[4..8].copy_from_slice(&snapshot.identity.to_le_bytes());
            bytes[8] = facing;
            bytes[9] = u8::from(self.running);
            snapshot.location.facing = u16::from(facing);
            (to, kind, duration, bytes)
        } else {
            if snapshot.step.is_some() {
                snapshot.previous_step = snapshot.step;
            }
            snapshot.step = None;
            return Ok(None);
        };
        snapshot.sent = snapshot.sent.wrapping_add(1);
        snapshot.location.x = to[0];
        snapshot.social = None;
        snapshot.location.y = to[1];
        if snapshot.step.is_some() {
            snapshot.previous_step = snapshot.step;
        }
        snapshot.step = Some(Step {
            from,
            to,
            kind,
            started,
            duration,
            sequence: snapshot.sent,
        });
        Ok(Some(packet))
    }
    pub fn receive(&mut self, action: Action, timestamp: u32) -> Result<Option<Vec<u8>>> {
        let Some(snapshot) = self.snapshot else {
            return Ok(None);
        };
        if action.identity != snapshot.identity && action.subtype != 74 {
            return Ok(None);
        }
        if action.subtype == 79 {
            if action.facing <= 7 {
                self.snapshot
                    .as_mut()
                    .expect("active movement")
                    .location
                    .facing = action.facing;
            }
            return Ok(None);
        }
        if action.subtype == 81 {
            self.snapshot.as_mut().expect("active movement").social_echo = Some(action.data);
            let motion = action.data & 0xffff;
            if motion == 100 {
                self.snapshot.as_mut().expect("active movement").social = None;
            } else if let Some(social) = crate::social::Social::from_id(motion)
                && snapshot.social.is_none_or(|s| s.action != social)
            {
                self.snapshot.as_mut().expect("active movement").social = Some(SocialPose {
                    action: social,
                    started: Instant::now(),
                    sequence: snapshot.sent,
                    cool: None,
                });
            }
            if motion == 230
                && let Some(pose) = &mut self.snapshot.as_mut().expect("active movement").social
                && pose.action == crate::social::Social::Cool
                && pose.cool.is_none()
                && (action.data >> 16) as u8 != 0
            {
                pose.cool = Some(CoolEcho {
                    profession: (action.data >> 16) as u8,
                    full_set: action.data >> 24 != 0,
                    started: Instant::now(),
                });
            }
            return Ok(None);
        }
        let position = match action.subtype {
            108 => [action.x, action.y],
            133 => [action.data as u16, (action.data >> 16) as u16],
            74 | 86 => [action.x, action.y],
            _ => return Ok(None),
        };
        if action.subtype == 133 && snapshot.confirmed == Some(position) {
            return Ok(None);
        }
        if action.subtype == 133
            && let Some(index) = self.jumps.iter().position(|to| *to == position)
        {
            self.jumps.drain(..=index);
            self.snapshot.as_mut().expect("active movement").confirmed = Some(position);
            return Ok(None);
        }
        self.route.clear();
        self.jump = None;
        self.jumps.clear();
        self.face = None;
        self.social = None;
        let current = self.snapshot.as_mut().expect("active movement");
        current.location.x = position[0];
        current.location.y = position[1];
        if [74, 86].contains(&action.subtype) && action.facing <= 7 {
            current.location.facing = action.facing;
        }
        current.confirmed = Some(position);
        current.epoch = current.epoch.wrapping_add(1);
        current.step = None;
        current.previous_step = None;
        current.social = None;
        current.social_echo = None;
        if action.subtype == 108 {
            return Ok(Some(
                Action {
                    timestamp,
                    identity: snapshot.identity,
                    data: u32::from(position[0]) | (u32::from(position[1]) << 16),
                    x: 0,
                    y: 0,
                    facing: snapshot.location.facing,
                    subtype: 138,
                }
                .encode(),
            ));
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn social_action_finishes_a_step_and_its_own_echo_does_not_restart_it() {
        let mut m = state();
        let now = Instant::now();
        m.plan(route()).unwrap();
        m.advance(now, 1).unwrap();
        let step = m.snapshot.unwrap().step.unwrap();
        m.plan(Plan::Social {
            epoch: 0,
            action: crate::social::Social::Sit,
        })
        .unwrap();
        assert!(m.advance(now, 2).unwrap().is_none());
        let bytes = m.advance(step.started + step.duration, 3).unwrap().unwrap();
        let action = Action::decode(&bytes).unwrap();
        assert_eq!((action.subtype, action.data), (81, 250));
        let social = m.snapshot.unwrap().social.unwrap();
        m.receive(action, 4).unwrap();
        assert_eq!(m.snapshot.unwrap().social.unwrap().started, social.started);
        let from = m.snapshot.unwrap().destination();
        m.plan(Plan::Route {
            epoch: 0,
            from,
            cells: vec![[from[0] + 1, from[1]]],
            running: true,
            durations: [Duration::from_millis(200); 4],
        })
        .unwrap();
        m.advance(step.started + step.duration, 5).unwrap();
        assert!(m.snapshot.unwrap().social.is_none());
    }
    #[test]
    fn facing_waits_for_the_current_step_and_changes_no_position() {
        let mut movement = state();
        let now = Instant::now();
        movement.plan(route()).unwrap();
        movement.advance(now, 1).unwrap().unwrap();
        let step = movement.snapshot.unwrap().step.unwrap();
        let destination = movement.snapshot.unwrap().destination();
        movement
            .plan(Plan::Face {
                epoch: 0,
                facing: 5,
            })
            .unwrap();
        assert!(movement.advance(now, 2).unwrap().is_none());
        let bytes = movement
            .advance(step.started + step.duration, 3)
            .unwrap()
            .unwrap();
        let action = Action::decode(&bytes).unwrap();
        assert_eq!((action.subtype, action.facing), (79, 5));
        assert_eq!([action.x, action.y], destination);
        assert_eq!(movement.snapshot.unwrap().destination(), destination);
        assert_eq!(movement.snapshot.unwrap().location.facing, 5);
        assert!(movement.snapshot.unwrap().step.is_none());
        assert!(
            movement
                .plan(Plan::Face {
                    epoch: 0,
                    facing: 8
                })
                .is_err()
        );
    }
    #[test]
    fn packed_cool_echo_selects_server_variant_without_restarting_or_repeating() {
        let mut movement = state();
        movement
            .plan(Plan::Social {
                epoch: 0,
                action: crate::social::Social::Cool,
            })
            .unwrap();
        let packet = movement.advance(Instant::now(), 1).unwrap().unwrap();
        let mut action = Action::decode(&packet).unwrap();
        let pose_started = movement.snapshot.unwrap().social.unwrap().started;
        action.data = 230 | 15 << 16 | 1 << 24;
        movement.receive(action, 2).unwrap();
        let pose = movement.snapshot.unwrap().social.unwrap();
        assert_eq!(pose.started, pose_started);
        let echo = pose.cool.unwrap();
        assert_eq!(echo.profession, 15);
        assert!(echo.full_set);
        movement.receive(action, 3).unwrap();
        assert_eq!(
            movement
                .snapshot
                .unwrap()
                .social
                .unwrap()
                .cool
                .unwrap()
                .started,
            echo.started
        );
        movement
            .plan(Plan::Social {
                epoch: 0,
                action: crate::social::Social::Cool,
            })
            .unwrap();
        let packet = movement.advance(Instant::now(), 4).unwrap().unwrap();
        let action = Action::decode(&packet).unwrap();
        movement.receive(action, 5).unwrap();
        assert!(movement.snapshot.unwrap().social.unwrap().cool.is_none()); // Native cooldown: no packed effect grant.
    }
    fn state() -> Movement {
        let mut state = Movement::default();
        state.activate(
            42,
            WorldLocation {
                map: 1002,
                x: 100,
                y: 100,
                facing: 0,
            },
        );
        state
    }
    fn route() -> Plan {
        Plan::Route {
            epoch: 0,
            from: [100, 100],
            cells: vec![[101, 100], [102, 100], [103, 100]],
            running: true,
            durations: [Duration::from_millis(200); 4],
        }
    }
    #[test]
    fn real_time_steps_do_not_depend_on_redraws_or_burst_after_a_stall() {
        let start = Instant::now();
        for fps in [30, 60, 144, 240] {
            let mut state = state();
            state.plan(route()).unwrap();
            for frame in 0..fps {
                state
                    .advance(
                        start + Duration::from_secs_f64(f64::from(frame) / f64::from(fps)),
                        0,
                    )
                    .unwrap();
            }
            assert_eq!(state.snapshot.unwrap().destination(), [103, 100]);
            assert_eq!(state.snapshot.unwrap().sent, 3);
        }
        let mut state = state();
        state.plan(route()).unwrap();
        let packet = state.advance(start, 0).unwrap().unwrap();
        assert_eq!(&packet[8..10], &[6, 1]);
        assert!(
            state
                .advance(start + Duration::from_millis(199), 0)
                .unwrap()
                .is_none()
        );
        state
            .advance(start + Duration::from_secs(5), 0)
            .unwrap()
            .unwrap();
        assert!(
            state
                .advance(start + Duration::from_secs(5), 0)
                .unwrap()
                .is_none()
        );
        assert_eq!(state.snapshot.unwrap().sent, 2);
    }
    #[test]
    fn correction_cancels_routes_invalidates_old_intents_and_acknowledges_native_coordinates() {
        let start = Instant::now();
        let mut state = state();
        state.plan(route()).unwrap();
        state.advance(start, 1).unwrap();
        let action = Action {
            timestamp: 0,
            identity: 42,
            data: 0,
            x: 90,
            y: 91,
            facing: 3,
            subtype: 108,
        };
        let ack = Action::decode(&state.receive(action, 7).unwrap().unwrap()).unwrap();
        assert_eq!(
            (ack.subtype, ack.data, ack.x, ack.y, ack.facing),
            (138, 90 | (91 << 16), 0, 0, 6)
        );
        let snapshot = state.snapshot.unwrap();
        assert_eq!(snapshot.epoch, 1);
        assert_eq!(snapshot.destination(), [90, 91]);
        assert!(snapshot.step.is_none());
        state.plan(route()).unwrap();
        assert!(
            state
                .advance(start + Duration::from_secs(10), 0)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn jump_uses_packed_destination_and_origin_fields_and_echo_does_not_replay_it() {
        let start = Instant::now();
        let mut state = state();
        state
            .plan(Plan::Jump {
                epoch: 0,
                from: [100, 100],
                to: [102, 103],
                duration: Duration::from_millis(500),
                facing: 7,
            })
            .unwrap();
        let packet = state.advance(start, 123).unwrap().unwrap();
        let mut action = Action::decode(&packet).unwrap();
        assert_eq!(
            (action.subtype, action.data, action.x, action.y),
            (133, 102 | (103 << 16), 100, 100)
        );
        assert!(state.receive(action, 124).unwrap().is_none());
        assert!(state.receive(action, 124).unwrap().is_none());
        assert_eq!(state.snapshot.unwrap().epoch, 0);
        assert_eq!(state.snapshot.unwrap().confirmed, Some([102, 103]));
        action.identity = 99;
        action.subtype = 108;
        assert!(state.receive(action, 125).unwrap().is_none());
        assert_eq!(state.snapshot.unwrap().epoch, 0);
        assert!(
            Plan::Jump {
                epoch: 0,
                from: [0, 0],
                to: [65535, 65535],
                duration: Duration::from_secs(1),
                facing: 0
            }
            .validate()
            .is_err()
        );
    }
    #[test]
    fn small_polling_delays_preserve_step_deadlines_and_history_without_catchup_bursts() {
        let start = Instant::now();
        let mut state = state();
        state.plan(route()).unwrap();
        state.advance(start, 0).unwrap();
        state
            .advance(start + Duration::from_millis(207), 0)
            .unwrap();
        let s = state.snapshot.unwrap();
        assert_eq!(s.step.unwrap().started, start + Duration::from_millis(200));
        assert_eq!(s.previous_step.unwrap().to, [101, 100]);
        state
            .advance(start + Duration::from_millis(416), 0)
            .unwrap();
        assert_eq!(
            state.snapshot.unwrap().step.unwrap().started,
            start + Duration::from_millis(400)
        );
        let mut tiny = self::state(); // Separate minimum-duration route: never emit a burst.
        tiny.plan(Plan::Route {
            epoch: 0,
            from: [100, 100],
            cells: vec![[101, 100], [102, 100], [103, 100]],
            running: true,
            durations: [Duration::from_millis(5); 4],
        })
        .unwrap();
        tiny.advance(start, 0).unwrap();
        tiny.advance(start + Duration::from_millis(40), 0).unwrap();
        assert!(
            tiny.advance(start + Duration::from_millis(40), 0)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn stopping_finishes_only_the_already_sent_step() {
        let start = Instant::now();
        let mut state = state();
        state.plan(route()).unwrap();
        state.advance(start, 0).unwrap();
        state.plan(Plan::Stop { epoch: 0 }).unwrap();
        assert!(
            state
                .advance(start + Duration::from_secs(1), 0)
                .unwrap()
                .is_none()
        );
        assert_eq!(state.snapshot.unwrap().sent, 1);
        assert_eq!(state.snapshot.unwrap().destination(), [101, 100]);
        assert!(state.snapshot.unwrap().step.is_none());
    }
    #[test]
    fn cyclone_changes_future_steps_and_clear_restores_authored_duration() {
        let start = Instant::now();
        let mut state = state();
        state.plan(route()).unwrap();
        state.advance(start, 0).unwrap();
        assert_eq!(
            state.snapshot.unwrap().step.unwrap().duration,
            Duration::from_millis(200)
        );
        state.set_status_flags(0x800000);
        // The committed step finishes on its existing deadline.
        assert!(
            state
                .advance(start + Duration::from_millis(100), 0)
                .unwrap()
                .is_none()
        );
        state
            .advance(start + Duration::from_millis(200), 0)
            .unwrap();
        assert_eq!(
            state.snapshot.unwrap().step.unwrap().duration,
            Duration::from_millis(100)
        );
        state.set_status_flags(0);
        state
            .advance(start + Duration::from_millis(300), 0)
            .unwrap();
        assert_eq!(
            state.snapshot.unwrap().step.unwrap().duration,
            Duration::from_millis(200)
        );
    }
}
