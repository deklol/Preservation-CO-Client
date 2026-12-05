//! Native MsgPlayer (1014), shared by players and creatures. No renderer state.
use crate::{Result, packet};
use std::{collections::BTreeMap, time::Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spawn {
    pub identity: u32,
    pub lookface: u32,
    pub flags: u64,
    pub guild: u32,
    pub rank: u8,
    pub equipment: [u32; 5], // garment, head, armor, main, off
    pub colors: [u16; 3],    // head, armor, off
    pub position: [u16; 2],
    pub hair: u16,
    pub facing: u8,
    pub action: u8,
    pub health: u32,
    pub level: u16,
    pub names: Vec<String>,
    pub raw: Vec<u8>,
}
impl Spawn {
    pub fn human(&self) -> bool {
        self.identity >= 1_000_000 || (100_000 < self.identity && self.identity < 200_000)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1014, 92)?;
        let count = usize::from(bytes[90]);
        if count > 4 {
            return Err("Excessive actor names".into());
        }
        let mut offset = 91;
        let mut names = Vec::new();
        for _ in 0..count {
            let length = usize::from(*bytes.get(offset).ok_or("Missing actor name length")?);
            offset += 1;
            let name = bytes
                .get(offset..offset + length)
                .ok_or("Truncated actor name")?;
            if name.contains(&0) {
                return Err("Invalid actor name".into());
            }
            names.push(packet::text(name)?);
            offset += length;
        }
        // Native constructor allocates one byte beyond the packed-name table.
        if offset + 1 != bytes.len() {
            return Err("Unexpected actor spawn trailer".into());
        }
        let identity = packet::dword(bytes, 4)?;
        if identity == 0 {
            return Err("Invalid actor identity".into());
        }
        let guild = packet::dword(bytes, 20)?;
        Ok(Self {
            identity,
            lookface: packet::dword(bytes, 8)?,
            flags: u64::from_le_bytes(bytes[12..20].try_into()?),
            guild: guild & 0x00ff_ffff,
            rank: (guild >> 24) as u8,
            equipment: [24, 28, 32, 36, 40]
                .map(|o| packet::dword(bytes, o).expect("checked spawn prefix")),
            colors: [84, 86, 88].map(|o| packet::word(bytes, o).expect("checked spawn prefix")),
            position: [packet::word(bytes, 52)?, packet::word(bytes, 54)?],
            hair: packet::word(bytes, 56)?,
            facing: bytes[58] % 8,
            action: bytes[59],
            health: if identity < 1_000_000 {
                u32::from(packet::word(bytes, 48)?)
            } else {
                packet::dword(bytes, 48)?
            },
            level: packet::word(bytes, if identity < 1_000_000 { 50 } else { 62 })?,
            names,
            raw: bytes.to_vec(),
        })
    }
    pub fn name(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Idle,
    Walk(bool),
    Jump,
    Social(u32),
    Attack(u16),
    Dead,
    Pickup,
}
#[derive(Clone, Debug)]
pub struct Actor {
    pub spawn: Spawn,
    pub position: [u16; 2],
    pub from: [u16; 2],
    pub facing: u16,
    pub motion: Motion,
    pub changed: Instant,
    pub fade_started: Option<Instant>,
    pub sequence: u64,
    pub attributes: BTreeMap<u32, u64>,
    pub attribute_trailer: Vec<u8>,
}
impl Actor {
    pub fn new(spawn: Spawn, now: Instant) -> Self {
        Self {
            position: spawn.position,
            from: spawn.position,
            facing: u16::from(spawn.facing),
            motion: if spawn.flags & 0x20 != 0 {
                Motion::Dead
            } else if spawn.action == 100 {
                Motion::Idle
            } else {
                Motion::Social(u32::from(spawn.action))
            },
            changed: now,
            fade_started: (spawn.flags & 0x800 != 0).then_some(now),
            sequence: 0,
            attributes: BTreeMap::new(),
            attribute_trailer: Vec::new(),
            spawn,
        }
    }
    /// Conquer 0x4b7305 starts the visual fade on status mask 0x800;
    /// 0x4a42e3 reduces mesh alpha by 0.00026666667 per millisecond.
    pub fn opacity(&self, now: Instant) -> f32 {
        self.fade_started.map_or(1., |start| {
            (1. - now.saturating_duration_since(start).as_secs_f32() / 3.75).clamp(0., 1.)
        })
    }
    pub fn status_flags(&mut self, flags: u64, now: Instant) {
        self.spawn.flags = flags;
        if flags & 0x800 != 0 {
            self.fade_started = Some(now);
        }
        if flags & 0x20 != 0 && self.motion != Motion::Dead {
            self.motion = Motion::Dead;
            self.changed = now;
            self.sequence = self.sequence.wrapping_add(1);
        }
    }
    pub fn walk(&mut self, bytes: &[u8], now: Instant) -> Result<()> {
        packet::sized(bytes, 1005, 12)?;
        if bytes.len() != 12 {
            return Err("Unexpected native walk size".into());
        }
        if self.motion == Motion::Dead {
            return Ok(());
        }
        let facing = bytes[8] % 8;
        let delta = crate::movement::DIRECTIONS[usize::from(facing)];
        let next = [
            i32::from(self.position[0]) + delta[0],
            i32::from(self.position[1]) + delta[1],
        ];
        let position = [u16::try_from(next[0])?, u16::try_from(next[1])?];
        self.from = self.position;
        self.position = position;
        self.facing = u16::from(facing);
        self.motion = Motion::Walk(bytes[9] != 0);
        self.changed = now;
        self.sequence = self.sequence.wrapping_add(1);
        Ok(())
    }
    pub fn action(&mut self, action: packet::Action, now: Instant) {
        if self.motion == Motion::Dead && !matches!(action.subtype, 74 | 108) {
            return;
        }
        match action.subtype {
            79 => self.facing = action.facing % 8,
            81 => self.motion = Motion::Social(action.data),
            133 => {
                self.from = self.position;
                self.position = [action.data as u16, (action.data >> 16) as u16];
                self.facing = action.facing % 8;
                self.motion = Motion::Jump;
            }
            74 | 108 => {
                self.position = [action.x, action.y];
                self.from = self.position;
                self.motion = Motion::Idle;
            }
            _ => return,
        }
        self.changed = now;
        self.sequence = self.sequence.wrapping_add(1);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    #[test]
    fn fade_requires_native_status_and_uses_monotonic_time() {
        let now = Instant::now();
        let mut a = Actor::new(Spawn::decode(&spawn_packet(400001)).unwrap(), now);
        a.motion = Motion::Dead;
        assert_eq!(a.opacity(now + std::time::Duration::from_secs(60)), 1.);
        a.status_flags(0x820, now);
        assert_eq!(a.motion, Motion::Dead);
        assert_eq!(a.spawn.flags, 0x820);
        assert!((a.opacity(now + std::time::Duration::from_millis(1875)) - 0.5).abs() < 0.001);
        assert_eq!(a.opacity(now + std::time::Duration::from_millis(3750)), 0.);
        let mut raw = spawn_packet(400001);
        raw[12..20].copy_from_slice(&0x820u64.to_le_bytes());
        let dead = Actor::new(Spawn::decode(&raw).unwrap(), now);
        assert_eq!(dead.motion, Motion::Dead);
        assert_eq!(dead.fade_started, Some(now));
        let fresh = Actor::new(Spawn::decode(&spawn_packet(400001)).unwrap(), now);
        assert_eq!(fresh.motion, Motion::Idle);
        assert_eq!(fresh.fade_started, None);
    }
    pub fn spawn_packet(identity: u32) -> Vec<u8> {
        let mut b = vec![0; 98];
        b[..2].copy_from_slice(&98_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1014_u16.to_le_bytes());
        b[4..8].copy_from_slice(&identity.to_le_bytes());
        b[8..12].copy_from_slice(&1003_u32.to_le_bytes());
        b[52..54].copy_from_slice(&200_u16.to_le_bytes());
        b[54..56].copy_from_slice(&200_u16.to_le_bytes());
        b[59] = 100;
        b[90] = 1;
        b[91] = 5;
        b[92..97].copy_from_slice(b"Actor");
        b
    }
    #[test]
    fn native_spawn_fields_names_and_truncation() {
        let mut b = spawn_packet(1_000_001);
        b[20..24].copy_from_slice(&0x64ff_fffe_u32.to_le_bytes());
        b[86..88].copy_from_slice(&2_u16.to_le_bytes());
        let s = Spawn::decode(&b).unwrap();
        assert_eq!(
            (s.guild, s.rank, s.colors[1], s.name()),
            (0xff_fffe, 100, 2, "Actor")
        );
        for n in 0..b.len() {
            assert!(Spawn::decode(&b[..n]).is_err());
        }
        b.push(0);
        b[..2].copy_from_slice(&99_u16.to_le_bytes());
        assert!(Spawn::decode(&b).is_err());
    }
    #[test]
    fn walks_accumulate_authoritative_tiles_and_preserve_unknown_modes() {
        let now = Instant::now();
        let mut a = Actor::new(Spawn::decode(&spawn_packet(100)).unwrap(), now);
        let mut b = vec![0; 12];
        b[..2].copy_from_slice(&12_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1005_u16.to_le_bytes());
        b[8] = 245;
        b[9] = 1;
        a.walk(&b, now).unwrap();
        assert_eq!(a.position, [201, 199]);
        assert_eq!(a.from, [200, 200]);
        assert_eq!(a.facing, 5);
    }
    #[test]
    fn late_walk_cannot_restart_a_killed_creature() {
        let now = Instant::now();
        let mut a = Actor::new(Spawn::decode(&spawn_packet(400001)).unwrap(), now);
        a.motion = Motion::Dead;
        let mut b = vec![0; 12];
        b[..2].copy_from_slice(&12_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1005_u16.to_le_bytes());
        b[9] = 1;
        a.walk(&b, now).unwrap();
        assert_eq!(a.motion, Motion::Dead);
        assert_eq!(a.position, [200, 200]);
    }
}
