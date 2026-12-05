// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::action::Action;
use crate::map::Map;
use crate::motion_math::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    time::Duration,
};

struct Segment {
    start: [f32; 2],
    target: [f32; 2],
    elapsed: Duration,
    duration: Duration,
    peak: f32,
    jump: bool,
}
#[derive(Clone, Copy)]
pub struct Pose {
    pub position: [f32; 2],
    pub height: f32,
    pub facing: f32,
    pub action: Action,
    pub progress: Option<f32>,
    instance: u64,
    pub action_elapsed: Option<f32>,
    pub cool_echo: Option<sandbox_net::movement::CoolEcho>,
}
impl Pose {
    pub fn interpolate(previous: Self, current: Self, alpha: f32) -> Self {
        let alpha = alpha.clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * alpha;
        Self {
            position: [0, 1].map(|axis| mix(previous.position[axis], current.position[axis])),
            height: mix(previous.height, current.height),
            progress: if previous.instance == current.instance && previous.action == current.action
            {
                previous
                    .progress
                    .zip(current.progress)
                    .map(|(a, b)| mix(a, b))
            } else {
                current.progress
            },
            ..current
        }
    }
}
pub struct Player {
    pub position: [f32; 2],
    pub facing: f32,
    pub running: bool,
    pub height: f32,
    pub action: Action,
    pub action_instance: u64,
    right_foot: bool,
    step_durations: [Duration; 4],
    route: VecDeque<[i32; 2]>,
    segment: Option<Segment>,
    social: Option<sandbox_net::movement::SocialPose>,
    pending_social: Option<sandbox_net::social::Social>,
}
impl Player {
    pub fn new(
        map: &Map,
        spawn: Option<[i32; 2]>,
        step_durations: [Duration; 4],
    ) -> Result<Self, String> {
        if step_durations.iter().any(Duration::is_zero) {
            return Err("Movement clip has zero duration".into());
        }
        let spawn = spawn
            .or_else(|| {
                let center = [map.data.width as i32 / 2, map.data.height as i32 / 2];
                (0..map.data.width.max(map.data.height) as i32).find_map(|r| {
                    (-r..=r)
                        .flat_map(|i| {
                            [
                                [center[0] + i, center[1] - r],
                                [center[0] + i, center[1] + r],
                                [center[0] - r, center[1] + i],
                                [center[0] + r, center[1] + i],
                            ]
                        })
                        .find(|p| map.walkable(*p))
                })
            })
            .ok_or("Map has no walkable spawn")?;
        if !map.walkable(spawn) {
            return Err("Requested spawn is blocked or outside map".into());
        }
        Ok(Self {
            position: spawn.map(|v| v as f32),
            facing: -std::f32::consts::FRAC_PI_4,
            running: true,
            height: 0.0,
            action: Action::Idle,
            action_instance: 0,
            right_foot: false,
            step_durations,
            route: VecDeque::new(),
            segment: None,
            social: None,
            pending_social: None,
        })
    }
    pub fn cell(&self) -> [i32; 2] {
        self.position.map(|v| v.round() as i32)
    }
    pub fn moving(&self) -> bool {
        self.segment.is_some() || !self.route.is_empty()
    }
    pub fn progress(&self) -> Option<f32> {
        self.segment
            .as_ref()
            .map(|s| (s.elapsed.as_secs_f32() / s.duration.as_secs_f32()).clamp(0.0, 1.0))
    }
    pub fn pose(&self) -> Pose {
        Pose {
            position: self.position,
            height: self.height,
            facing: self.facing,
            action: self.action,
            progress: self.progress(),
            instance: self.action_instance,
            action_elapsed: self.social.map(|s| s.started.elapsed().as_secs_f32()),
            cool_echo: self.social.and_then(|s| s.cool),
        }
    }
    pub fn stop(&mut self) {
        self.route.clear();
    }
    pub fn play_social(&mut self, action: sandbox_net::social::Social) {
        self.route.clear();
        self.pending_social = Some(action);
    }
    pub fn present_network(
        &mut self,
        map: &Map,
        snapshot: sandbox_net::movement::Snapshot,
        now: std::time::Instant,
    ) -> Result<(), String> {
        // A destination position may become visible before its queued map event.
        // Keep the last pose until the matching map is installed.
        if snapshot.location.map != map.id {
            return Ok(());
        }
        if u32::from(snapshot.location.x) >= map.data.width
            || u32::from(snapshot.location.y) >= map.data.height
            || snapshot.location.facing > 7
            || snapshot.step.is_some_and(|step| {
                [step.from, step.to].into_iter().any(|p| {
                    u32::from(p[0]) >= map.data.width || u32::from(p[1]) >= map.data.height
                })
            })
        {
            return Err("Server movement position is outside the loaded map".into());
        }
        let render_time = now.checked_sub(Duration::from_millis(20)).unwrap_or(now);
        self.sample_network(snapshot, render_time);
        Ok(())
    }
    fn sample_network(
        &mut self,
        snapshot: sandbox_net::movement::Snapshot,
        now: std::time::Instant,
    ) {
        use sandbox_net::movement::Kind;
        self.route.clear();
        self.segment = None;
        self.height = 0.0;
        self.action = Action::Idle;
        self.social = None;
        self.position = snapshot.destination().map(f32::from);
        self.facing = -(f32::from(snapshot.location.facing) + 1.0) * std::f32::consts::FRAC_PI_4;
        let step = match snapshot.step {
            Some(step) if now >= step.started => Some(step),
            current => {
                let previous = snapshot
                    .previous_step
                    .filter(|s| now >= s.started && now < s.started + s.duration);
                if previous.is_none()
                    && let Some(next) = current
                {
                    self.position = next.from.map(f32::from);
                }
                previous
            }
        };
        if let Some(step) = step {
            let from = step.from.map(f32::from);
            let to = step.to.map(f32::from);
            self.action_instance = step.sequence;
            if let Kind::Walk { .. } = step.kind
                && let Ok(direction) = sandbox_net::movement::direction(step.from, step.to)
            {
                self.facing = -(f32::from(direction) + 1.0) * std::f32::consts::FRAC_PI_4;
            }
            if step.kind == Kind::Jump {
                self.facing = jump_facing(from, to).unwrap_or(self.facing);
            }
            let elapsed = now
                .saturating_duration_since(step.started)
                .min(step.duration);
            {
                let progress = elapsed.as_secs_f32() / step.duration.as_secs_f32();
                let peak = if step.kind == Kind::Jump {
                    jump_motion(from, to, step.duration).peak_screen_pixels
                } else {
                    0.0
                };
                self.action = match step.kind {
                    Kind::Jump => Action::Jump,
                    Kind::Walk {
                        running: false,
                        right_foot: false,
                    } => Action::WalkLeft,
                    Kind::Walk {
                        running: false,
                        right_foot: true,
                    } => Action::WalkRight,
                    Kind::Walk {
                        running: true,
                        right_foot: false,
                    } => Action::RunLeft,
                    Kind::Walk {
                        running: true,
                        right_foot: true,
                    } => Action::RunRight,
                };
                self.position = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * progress);
                self.height = if step.kind == Kind::Jump && progress < 1.0 {
                    jump_screen_height(peak, progress)
                } else {
                    0.0
                };
                self.segment = Some(Segment {
                    start: from,
                    target: to,
                    elapsed,
                    duration: step.duration,
                    peak,
                    jump: step.kind == Kind::Jump,
                });
            }
        } else if let Some(social) = snapshot.social {
            self.action = Action::Social(social.action);
            self.action_instance = social.sequence;
            self.social = Some(social);
        }
    }
    pub fn go(&mut self, map: &Map, target: [i32; 2]) {
        self.social = None;
        self.pending_social = None;
        let start = self
            .segment
            .as_ref()
            .map_or(self.cell(), |s| s.target.map(|v| v as i32));
        if let Some(route) = route(start, target, |p| map.walkable(p)) {
            self.route = route.into();
        }
    }
    pub fn jump(&mut self, map: &Map, requested: [i32; 2], animation: std::time::Duration) {
        if self.segment.is_some() {
            return;
        }
        self.social = None;
        self.pending_social = None;
        let start = self.cell();
        let clamped =
            clamp_jump_target(self.position, requested.map(|v| v as f32)).map(|v| v.round() as i32);
        let Some(target) = line(start, clamped)
            .into_iter()
            .skip(1)
            .rfind(|p| jump_allowed(map, start, *p))
        else {
            return;
        };
        let target = target.map(|v| v as f32);
        let motion = jump_motion(self.position, target, animation);
        self.facing = jump_facing(self.position, target).unwrap_or(self.facing);
        self.route.clear();
        self.action = Action::Jump;
        self.action_instance = self.action_instance.wrapping_add(1);
        self.segment = Some(Segment {
            start: self.position,
            target,
            elapsed: Duration::ZERO,
            duration: motion.duration,
            peak: motion.peak_screen_pixels,
            jump: true,
        });
    }
    pub fn face(&mut self, target: [i32; 2]) {
        if !self.moving() {
            self.facing =
                -f32::from(direction_towards(self.position, target.map(|v| v as f32)) + 1)
                    * std::f32::consts::FRAC_PI_4;
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.segment.is_none() {
            if let Some(action) = self.pending_social.take() {
                self.action_instance = self.action_instance.wrapping_add(1);
                self.social = Some(sandbox_net::movement::SocialPose {
                    action,
                    started: std::time::Instant::now(),
                    sequence: self.action_instance,
                    cool: None,
                });
            }
            if let Some(social) = self.social {
                self.action = Action::Social(social.action);
                return;
            }
        }
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let mut remaining = Duration::from_secs_f32(dt.min(1.0));
        loop {
            if self.segment.is_none() {
                if let Some(target) = self.route.pop_front() {
                    let target = target.map(|v| v as f32);
                    self.facing = -f32::from(direction_towards(self.position, target) + 1)
                        * std::f32::consts::FRAC_PI_4;
                    self.action = match (self.running, self.right_foot) {
                        (false, false) => Action::WalkLeft,
                        (false, true) => Action::WalkRight,
                        (true, false) => Action::RunLeft,
                        (true, true) => Action::RunRight,
                    };
                    self.right_foot = !self.right_foot;
                    self.action_instance = self.action_instance.wrapping_add(1);
                    self.segment = Some(Segment {
                        start: self.position,
                        target,
                        elapsed: Duration::ZERO,
                        duration: self.step_durations[self.action.index() - 1],
                        peak: 0.0,
                        jump: false,
                    });
                } else {
                    self.action = Action::Idle;
                    return;
                }
            }
            let segment = self.segment.as_mut().unwrap();
            let used = remaining.min(segment.duration - segment.elapsed);
            segment.elapsed += used;
            remaining -= used;
            let progress =
                (segment.elapsed.as_secs_f32() / segment.duration.as_secs_f32()).min(1.0);
            self.position = [
                segment.start[0] + (segment.target[0] - segment.start[0]) * progress,
                segment.start[1] + (segment.target[1] - segment.start[1]) * progress,
            ];
            self.height = if segment.jump {
                jump_screen_height(segment.peak, progress)
            } else {
                0.0
            };
            if segment.elapsed >= segment.duration {
                self.position = segment.target;
                self.height = 0.0;
                self.segment = None;
                self.action = Action::Idle;
            }
            if self.segment.is_some() {
                break;
            }
        }
    }
}
fn line(start: [i32; 2], end: [i32; 2]) -> Vec<[i32; 2]> {
    let steps = (end[0] - start[0])
        .abs()
        .max((end[1] - start[1]).abs())
        .max(1);
    (0..=steps)
        .map(|i| {
            [0, 1].map(|axis| {
                (start[axis] as f32 + (end[axis] - start[axis]) as f32 * i as f32 / steps as f32)
                    .round() as i32
            })
        })
        .collect()
}
pub fn network_route(map: &Map, from: [u16; 2], target: [i32; 2]) -> Option<Vec<[u16; 2]>> {
    let route = route(from.map(i32::from), target, |p| map.walkable(p))?;
    if route.len() > 256 {
        return None;
    }
    route
        .into_iter()
        .map(|p| Some([p[0].try_into().ok()?, p[1].try_into().ok()?]))
        .collect()
}
pub fn network_jump(map: &Map, from: [u16; 2], target: [i32; 2]) -> Option<[u16; 2]> {
    let start = from.map(i32::from);
    let clamped =
        clamp_jump_target(from.map(f32::from), target.map(|v| v as f32)).map(|v| v.round() as i32);
    let to = line(start, clamped)
        .into_iter()
        .skip(1)
        .rfind(|p| jump_allowed(map, start, *p))?;
    Some([to[0].try_into().ok()?, to[1].try_into().ok()?])
}
fn jump_allowed(map: &Map, start: [i32; 2], target: [i32; 2]) -> bool {
    if start == target
        || !map.walkable(target)
        || cell_distance(start.map(|v| v as f32), target.map(|v| v as f32)) > MAX_JUMP_DISTANCE
    {
        return false;
    }
    let Some(a) = map.data.cell(start[0] as u32, start[1] as u32) else {
        return false;
    };
    let Some(b) = map.data.cell(target[0] as u32, target[1] as u32) else {
        return false;
    };
    if i32::from(b.elevation) - i32::from(a.elevation) > MAX_JUMP_CLIMB {
        return false;
    }
    let ceiling = i32::from(a.elevation.max(b.elevation)) + MAX_JUMP_RISE;
    line(start, target).into_iter().skip(1).all(|p| {
        map.data
            .cell(p[0] as u32, p[1] as u32)
            .is_some_and(|c| i32::from(c.elevation) <= ceiling)
    })
}
fn route(
    start: [i32; 2],
    goal: [i32; 2],
    open: impl Fn([i32; 2]) -> bool,
) -> Option<Vec<[i32; 2]>> {
    if !open(goal) {
        return None;
    }
    let heuristic = |p: [i32; 2]| (p[0] - goal[0]).abs().max((p[1] - goal[1]).abs()) * 10;
    let mut queue = BinaryHeap::from([Reverse((heuristic(start), 0, start))]);
    let mut costs = HashMap::from([(start, 0)]);
    let mut parents = HashMap::new();
    for _ in 0..100_000 {
        let Reverse((_, cost, p)) = queue.pop()?;
        if cost != costs[&p] {
            continue;
        }
        if p == goal {
            let mut path = Vec::new();
            let mut p = p;
            while p != start {
                path.push(p);
                p = parents[&p];
            }
            path.reverse();
            return Some(path);
        }
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let q = [p[0] + dx, p[1] + dy];
                if !open(q)
                    || (dx != 0
                        && dy != 0
                        && (!open([p[0] + dx, p[1]]) || !open([p[0], p[1] + dy])))
                {
                    continue;
                }
                let next = cost + if dx != 0 && dy != 0 { 14 } else { 10 };
                if costs.get(&q).is_none_or(|old| next < *old) {
                    costs.insert(q, next);
                    parents.insert(q, p);
                    queue.push(Reverse((next + heuristic(q), next, q)));
                }
            }
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn destination_snapshot_before_map_install_keeps_the_old_pose_but_bad_same_map_coordinates_fail()
     {
        use sandbox_data::{
            VirtualPath,
            map::{DMap, MapCell},
        };
        let map = Map {
            id: 1002,
            extent: [128., 128.],
            sprites: Vec::new(),
            data: DMap {
                header: [0; 2],
                puzzle_path: VirtualPath::try_from("synthetic.pul").unwrap(),
                width: 2,
                height: 2,
                cells: vec![
                    MapCell {
                        access: 0,
                        surface: 0,
                        elevation: 0
                    };
                    4
                ],
                row_checksums: Vec::new(),
                portals: Vec::new(),
                scene_objects: Vec::new(),
                terrain_objects: Vec::new(),
                effect_objects: Vec::new(),
                sound_objects: Vec::new(),
                transformed_effect_objects: Vec::new(),
                additional_layer_prefix: None,
                additional_puzzle_layers: Vec::new(),
                trailing_bytes: Vec::new(),
            },
        };
        let mut player = straight_route(false);
        let mut network = sandbox_net::movement::Movement::default();
        network.activate(
            42,
            sandbox_net::packet::WorldLocation {
                map: 1036,
                x: 193,
                y: 195,
                facing: 0,
            },
        );
        let now = std::time::Instant::now();
        assert!(
            player
                .present_network(&map, network.snapshot.unwrap(), now)
                .is_ok()
        );
        assert_eq!(player.position, [0., 0.]);
        network.transfer(sandbox_net::packet::WorldLocation {
            map: 1002,
            x: 9,
            y: 9,
            facing: 0,
        });
        assert!(
            player
                .present_network(&map, network.snapshot.unwrap(), now)
                .is_err()
        );
        network.transfer(sandbox_net::packet::WorldLocation {
            map: 1002,
            x: 1,
            y: 1,
            facing: 0,
        });
        assert!(
            player
                .present_network(&map, network.snapshot.unwrap(), now)
                .is_ok()
        );
        assert_eq!(player.position, [1., 1.]);
    }
    #[test]
    fn buffered_pose_crosses_jittered_step_boundaries_at_constant_speed_and_snaps_corrections() {
        use sandbox_net::{
            movement::{Movement, Plan},
            packet::{Action as NetAction, WorldLocation},
        };
        let start = std::time::Instant::now();
        let mut network = Movement::default();
        network.activate(
            42,
            WorldLocation {
                map: 1002,
                x: 100,
                y: 100,
                facing: 6,
            },
        );
        network
            .plan(Plan::Route {
                epoch: 0,
                from: [100, 100],
                cells: vec![[101, 100], [102, 100], [103, 100]],
                running: true,
                durations: [Duration::from_millis(200); 4],
            })
            .unwrap();
        let mut player = straight_route(true);
        for ms in 0..=620 {
            let now = start + Duration::from_millis(ms);
            if [0, 207, 416, 616].contains(&ms) {
                network.advance(now, 0).unwrap();
            }
            player.sample_network(
                network.snapshot.unwrap(),
                now.checked_sub(Duration::from_millis(20)).unwrap(),
            );
            let expected = 100.0 + ms.saturating_sub(20).min(600) as f32 / 200.0;
            assert!(
                (player.position[0] - expected).abs() < 0.0001,
                "ms {ms}: {:?} expected {expected}",
                player.position
            );
        }
        assert_eq!(player.action, Action::Idle);
        network
            .receive(
                NetAction {
                    timestamp: 0,
                    identity: 42,
                    data: 0,
                    x: 90,
                    y: 91,
                    facing: 6,
                    subtype: 108,
                },
                0,
            )
            .unwrap();
        player.sample_network(
            network.snapshot.unwrap(),
            start + Duration::from_millis(601),
        );
        assert_eq!(player.position, [90.0, 91.0]);
        assert!(network.snapshot.unwrap().previous_step.is_none());
    }
    #[test]
    fn online_pose_samples_real_time_without_redraw_dependent_advancement() {
        use sandbox_net::{
            movement::{Kind, Snapshot, Step},
            packet::WorldLocation,
        };
        let start = std::time::Instant::now();
        let mut snapshot = Snapshot {
            identity: 42,
            location: WorldLocation {
                map: 1002,
                x: 101,
                y: 100,
                facing: 6,
            },
            epoch: 0,
            sent: 1,
            confirmed: Some([100, 100]),
            social: None,
            social_echo: None,
            previous_step: None,
            step: Some(Step {
                from: [100, 100],
                to: [101, 100],
                kind: Kind::Walk {
                    running: true,
                    right_foot: false,
                },
                started: start,
                duration: Duration::from_millis(200),
                sequence: 1,
            }),
        };
        for fps in [30, 60, 144, 240] {
            let mut player = straight_route(true);
            for frame in 0..fps {
                player.sample_network(
                    snapshot,
                    start + Duration::from_secs_f64(f64::from(frame) / f64::from(fps)),
                );
            }
            player.sample_network(snapshot, start + Duration::from_millis(100));
            assert_eq!(player.position, [100.5, 100.0]);
            assert_eq!(player.action, Action::RunLeft);
            assert!(player.route.is_empty());
            assert_eq!(player.progress(), Some(0.5));
            player.sample_network(snapshot, start + Duration::from_millis(205));
            assert_eq!(player.action, Action::RunLeft);
            assert_eq!(player.progress(), Some(1.0));
            let mut stopped = snapshot;
            stopped.step = None;
            player.sample_network(stopped, start + Duration::from_millis(206));
            assert_eq!(player.action, Action::Idle);
        }
        let mut player = straight_route(true);
        snapshot.location.x = 104;
        snapshot.step = Some(Step {
            from: [100, 100],
            to: [104, 100],
            kind: Kind::Jump,
            started: start,
            duration: Duration::from_millis(600),
            sequence: 2,
        });
        player.sample_network(snapshot, start + Duration::from_millis(300));
        assert_eq!(player.position, [102.0, 100.0]);
        assert!(player.height > 0.0);
        assert_eq!(player.action, Action::Jump);
        player.sample_network(snapshot, start + Duration::from_millis(600));
        assert_eq!(player.position, [104.0, 100.0]);
        assert_eq!(player.action, Action::Jump);
        assert_eq!(player.height, 0.0);
        snapshot.step = None;
        snapshot.location.x = 90;
        snapshot.epoch = 1;
        player.sample_network(snapshot, start + Duration::from_millis(610));
        assert_eq!(player.position, [90.0, 100.0]);
        assert!(!player.moving());
    }
    fn straight_route(running: bool) -> Player {
        Player {
            position: [0.0, 0.0],
            facing: 0.0,
            running,
            height: 0.0,
            action: Action::Idle,
            action_instance: 0,
            right_foot: false,
            step_durations: [
                Duration::from_millis(525),
                Duration::from_millis(525),
                Duration::from_millis(200),
                Duration::from_millis(200),
            ],
            route: (1..=100).map(|x| [x, 0]).collect(),
            segment: None,
            social: None,
            pending_social: None,
        }
    }
    #[test]
    fn equal_elapsed_time_moves_the_same_distance_at_different_frame_rates() {
        for running in [false, true] {
            for fps in [30, 60, 144, 240] {
                let mut player = straight_route(running);
                for _ in 0..fps * 4 {
                    player.tick(1.0 / fps as f32);
                }
                let expected = if running { 20.0 } else { 4.0 / 0.525 };
                assert!(
                    (player.position[0] - expected).abs() < 0.001,
                    "running={running}, fps={fps}, x={}",
                    player.position[0]
                );
            }
        }
    }
    #[test]
    fn stalled_frames_and_invalid_time_do_not_distort_movement() {
        let mut player = straight_route(true);
        player.tick(0.25);
        assert!((player.position[0] - 1.25).abs() < 0.0001);
        for dt in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
            player.tick(dt);
        }
        assert!((player.position[0] - 1.25).abs() < 0.0001);
    }
    #[test]
    fn paired_foot_actions_use_their_own_authored_durations() {
        let mut player = straight_route(true);
        player.step_durations[2] = Duration::from_millis(150);
        player.step_durations[3] = Duration::from_millis(250);
        player.tick(0.15);
        assert!((player.position[0] - 1.0).abs() < 0.0001);
        assert_eq!(player.action, Action::RunRight);
        player.tick(0.25);
        assert!((player.position[0] - 2.0).abs() < 0.0001);
        assert_eq!(player.action, Action::RunLeft);
        assert_eq!(player.action_instance, 3);
    }
    #[test]
    fn mixed_actions_and_held_restarts_are_independent_of_render_batches() {
        use crate::simulation_clock::{STEP, SimulationClock};
        let mut reference = None;
        for fps in [5u64, 30, 60, 144, 240] {
            let mut player = straight_route(false);
            player.route.clear();
            let mut clock = SimulationClock::default();
            let mut previous = Duration::ZERO;
            let mut ticks = 0;
            let mut events = Vec::new();
            let mut last_action = (player.action, player.action_instance);
            for frame in 1..=fps * 6 {
                let now = Duration::from_nanos(frame * 1_000_000_000 / fps);
                for _ in 0..clock.advance(now - previous) {
                    player.running = (100..200).contains(&ticks);
                    if !player.moving() {
                        if !(200..450).contains(&ticks) {
                            if ticks >= 450 {
                                player.face([player.cell()[0], 1]);
                            }
                            player.route.push_back([player.cell()[0] + 1, 0]);
                        } else if ticks < 400 {
                            player.action = Action::Jump;
                            player.action_instance += 1;
                            player.segment = Some(Segment {
                                start: player.position,
                                target: [player.position[0] + 4.0, 0.0],
                                elapsed: Duration::ZERO,
                                duration: Duration::from_millis(500),
                                peak: 60.0,
                                jump: true,
                            });
                        }
                    }
                    player.tick(STEP.as_secs_f32());
                    let action = (player.action, player.action_instance);
                    if action != last_action {
                        events.push((
                            ticks,
                            action,
                            player.position[0].to_bits(),
                            player.height.to_bits(),
                        ));
                        last_action = action;
                    }
                    ticks += 1;
                }
                previous = now;
            }
            assert_eq!(ticks, 600);
            assert!(events.iter().any(|e| e.1.0 == Action::WalkLeft));
            assert!(events.iter().any(|e| e.1.0 == Action::RunLeft));
            assert!(events.iter().any(|e| e.1.0 == Action::Jump));
            assert!(events.iter().any(|e| e.1.0 == Action::Idle));
            let result = (
                events,
                player.position[0].to_bits(),
                player.facing.to_bits(),
            );
            if let Some(reference) = &reference {
                assert_eq!(&result, reference, "fps={fps}");
            } else {
                reference = Some(result);
            }
        }
    }
    #[test]
    fn presentation_interpolates_position_without_blending_different_actions() {
        let mut player = straight_route(false);
        player.tick(0.01);
        let before = player.pose();
        player.tick(0.01);
        let after = player.pose();
        let middle = Pose::interpolate(before, after, 0.5);
        assert!(
            (middle.position[0] - (before.position[0] + after.position[0]) * 0.5).abs() < 0.00001
        );
        assert!(middle.progress.unwrap() > before.progress.unwrap());
        let next = Pose {
            progress: Some(0.0),
            instance: after.instance + 1,
            action: Action::Jump,
            ..after
        };
        assert_eq!(Pose::interpolate(after, next, 0.5).progress, Some(0.0));
        assert_eq!(Pose::interpolate(after, next, 0.5).action, Action::Jump);
    }
    #[test]
    fn routes_around_wall() {
        let open = |p: [i32; 2]| {
            p[0] >= 0 && p[1] >= 0 && p[0] < 6 && p[1] < 6 && !(p[0] == 2 && p[1] < 4)
        };
        let path = route([0, 0], [4, 0], open).unwrap();
        assert!(path.iter().all(|p| open(*p)));
        assert!(path.iter().any(|p| p[1] >= 4));
    }
    #[test]
    fn rejects_corner_cut_and_blocked_target() {
        assert!(route([0, 0], [1, 1], |p| p == [0, 0] || p == [1, 1]).is_none());
        assert!(route([0, 0], [2, 2], |p| p == [0, 0]).is_none());
    }
}
