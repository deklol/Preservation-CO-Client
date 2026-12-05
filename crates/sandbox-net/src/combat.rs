//! Native combat messages. Requests never choose damage or grant learned skills.
use crate::{Result, packet};
/// Native Conquer 0x4a3891: Cyclone shortens locomotion frames;
/// the listed attack states use two thirds of the authored attack interval.
pub fn locomotion_duration(base: std::time::Duration, flags: u64) -> std::time::Duration {
    if flags & 0x800000 != 0 {
        base / 2
    } else {
        base
    }
}
pub fn attack_duration(base: std::time::Duration, flags: u64) -> std::time::Duration {
    if flags & (0x200000 | 0x40000 | 0x800000) != 0 {
        base.mul_f64(2. / 3.)
    } else {
        base
    }
}

#[cfg(test)]
#[test]
fn received_status_controls_native_intervals_without_stacking_modifiers() {
    use std::time::Duration;
    let base = Duration::from_millis(600);
    assert_eq!(
        locomotion_duration(base, 0x800000),
        Duration::from_millis(300)
    );
    assert_eq!(locomotion_duration(base, 0x40000), base);
    assert_eq!(attack_duration(base, 0x40000), Duration::from_millis(400));
    assert_eq!(attack_duration(base, 0xa40000), Duration::from_millis(400));
    assert_eq!(attack_duration(base, 0), base);
}
/// Worker-owned repeat clock. A late poll sends one request, never a catch-up burst.
#[derive(Clone, PartialEq, Eq)]
pub struct Repeat {
    pub target: u32,
    pub epoch: u64,
    pub map: u32,
    pub interval: std::time::Duration,
    pub next: std::time::Instant,
}
impl Repeat {
    pub fn due(&mut self, now: std::time::Instant) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now + self.interval;
        true
    }
}
pub fn validate_equipment(skill: u16, items: &[packet::ItemInfo]) -> Result<()> {
    if [1115, 2000].contains(&skill) {
        let weapon = |slot| {
            items
                .iter()
                .find(|i| i.slot == slot)
                .map(|i| i.kind % 1_000_000)
                .filter(|kind| (400_000..700_000).contains(kind))
                .map(|kind| kind / 1000)
        };
        if weapon(4).is_none() || weapon(4) != weapon(5) {
            return Err("This skill requires two weapons of the same type.".into());
        }
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proficiency {
    pub identity: u32,
    pub level: u16,
    pub experience: u32,
    pub raw: [u8; 16],
}
impl Proficiency {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1025, 16)?;
        let raw = bytes
            .try_into()
            .map_err(|_| "Unexpected native proficiency length")?;
        let identity = packet::dword(bytes, 4)?;
        let level = packet::word(bytes, 8)?;
        if identity > 999 || level > 20 {
            return Err("Unsupported weapon proficiency".into());
        }
        Ok(Self {
            identity,
            level,
            experience: packet::dword(bytes, 12)?,
            raw,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    pub identity: u16,
    pub level: u16,
    pub experience: u32,
    pub raw: [u8; 12],
}
impl Skill {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1103, 12)?;
        let raw = bytes
            .try_into()
            .map_err(|_| "Unexpected native skill size")?;
        let identity = packet::word(bytes, 8)?;
        if identity == 0 {
            return Err("Invalid learned skill".into());
        }
        Ok(Self {
            identity,
            level: packet::word(bytes, 10)?,
            experience: packet::dword(bytes, 4)?,
            raw,
        })
    }
}
#[derive(Clone, Debug)]
pub enum Event {
    /// Local action 280 begins after writing the request, without awaiting an echo.
    /// This cue changes presentation only, never inventory or floor ownership.
    PickupStarted {
        actor: u32,
        position: [u16; 2],
    },
    /// Native 1101/action 3 uses the picker identity, not the floor identity.
    Pickup {
        actor: u32,
        position: [u16; 2],
    },
    /// Presentation cue after a request was written; never a damage result.
    AttackStarted(Interaction),
    Interaction(Interaction),
    Spell(SpellEffect),
    RoleEffect(RoleEffect),
}
impl Event {
    pub(crate) fn sent(bytes: &[u8], local_identity: Option<u32>) -> Result<Option<Self>> {
        match packet::word(bytes, 2)? {
            1022 if matches!(packet::word(bytes, 20)?, 2 | 25) => {
                Ok(Some(Self::AttackStarted(Interaction::decode(bytes)?)))
            }
            1101 => {
                let request = crate::ground::Item::decode(bytes)?;
                Ok(local_identity
                    .filter(|id| *id != 0)
                    .filter(|_| request.action == 3)
                    .map(|actor| Self::PickupStarted {
                        actor,
                        position: [request.x, request.y],
                    }))
            }
            _ => Ok(None),
        }
    }
}
#[derive(Clone, Debug)]
pub struct RoleEffect {
    pub actor: u32,
    pub command: u8,
    pub names: Vec<String>,
    pub raw: Vec<u8>,
}
impl RoleEffect {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1015, 12)?;
        let count = usize::from(bytes[9]);
        if count > 8 {
            return Err("Excessive effect strings".into());
        }
        let mut offset = 10;
        let mut names = Vec::new();
        for _ in 0..count {
            let length = usize::from(*bytes.get(offset).ok_or("Missing effect string length")?);
            offset += 1;
            let text = bytes
                .get(offset..offset + length)
                .ok_or("Truncated effect string")?;
            if text.contains(&0) {
                return Err("NUL in effect name".into());
            }
            names.push(packet::text(text)?);
            offset += length;
        }
        if offset + 2 != bytes.len() {
            return Err("Invalid native string allocation tail".into());
        }
        Ok(Self {
            actor: packet::dword(bytes, 4)?,
            command: bytes[8],
            names,
            raw: bytes.to_vec(),
        })
    }
}
#[derive(Clone, Debug)]
pub struct Interaction {
    pub timestamp: u32,
    pub actor: u32,
    pub target: u32,
    pub position: [u16; 2],
    pub kind: u16,
    pub value: u32,
    pub extra: u32,
    pub raw: Vec<u8>,
}
impl Interaction {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1022, 32)?;
        if bytes.len() != 32 {
            return Err("Unexpected native interaction size".into());
        }
        Ok(Self {
            timestamp: packet::dword(bytes, 4)?,
            actor: packet::dword(bytes, 8)?,
            target: packet::dword(bytes, 12)?,
            position: [packet::word(bytes, 16)?, packet::word(bytes, 18)?],
            kind: packet::word(bytes, 20)?,
            value: packet::dword(bytes, 24)?,
            extra: packet::dword(bytes, 28)?,
            raw: bytes.to_vec(),
        })
    }
}
pub fn attack(actor: u32, target: u32, position: [u16; 2]) -> Result<Vec<u8>> {
    if actor == 0 || target == 0 || actor == target {
        return Err("Invalid attack target".into());
    }
    let mut bytes = vec![0; 32];
    bytes[..2].copy_from_slice(&32_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1022_u16.to_le_bytes());
    bytes[8..12].copy_from_slice(&actor.to_le_bytes());
    bytes[12..16].copy_from_slice(&target.to_le_bytes());
    bytes[16..18].copy_from_slice(&position[0].to_le_bytes());
    bytes[18..20].copy_from_slice(&position[1].to_le_bytes());
    bytes[20..22].copy_from_slice(&2_u16.to_le_bytes());
    Ok(bytes)
}
pub fn shoot(actor: u32, target: u32, position: [u16; 2]) -> Result<Vec<u8>> {
    let mut bytes = attack(actor, target, position)?;
    bytes[20..22].copy_from_slice(&25_u16.to_le_bytes());
    Ok(bytes)
}
/// Prepare plaintext magic fields; the network worker stamps/obfuscates at send.
pub fn cast(
    actor: u32,
    target: u32,
    position: [u16; 2],
    skill: u16,
    level: u16,
) -> Result<Vec<u8>> {
    if actor == 0 || skill == 0 || level > 255 {
        return Err("Invalid native spell request".into());
    }
    let mut bytes = attack(
        actor,
        if target == 0 || target == actor {
            u32::MAX
        } else {
            target
        },
        position,
    )?;
    bytes[12..16].copy_from_slice(&target.to_le_bytes());
    bytes[20..22].copy_from_slice(&21_u16.to_le_bytes());
    bytes[24..26].copy_from_slice(&skill.to_le_bytes());
    bytes[26..28].copy_from_slice(&level.to_le_bytes());
    Ok(bytes)
}
pub fn stamp_request(bytes: &mut [u8], timestamp: u32) -> Result<()> {
    let request = Interaction::decode(bytes)?;
    bytes[4..8].copy_from_slice(&timestamp.to_le_bytes());
    if request.kind == 21 {
        let actor = request.actor;
        let magic =
            (request.value as u16).wrapping_sub(0x14be).rotate_right(3) ^ actor as u16 ^ 0x915d;
        let target = (request.target.wrapping_sub(0x8b90b51a) ^ actor ^ 0x5f2d2463).rotate_left(13);
        let x = request.position[0].wrapping_sub(0xdd12).rotate_right(1) ^ actor as u16 ^ 0x2ed6;
        let y = request.position[1].wrapping_sub(0x76de).rotate_right(5) ^ actor as u16 ^ 0xb99b;
        let mut level =
            ((request.value >> 16) as u16).wrapping_add((timestamp as u16 & 255) << 8) ^ 0x3721;
        if matches!(magic, 1000..=1002 | 1030 | 1125 | 1150 | 1160 | 1165) {
            level ^= 0x6279;
        }
        bytes[12..16].copy_from_slice(&target.to_le_bytes());
        bytes[16..18].copy_from_slice(&x.to_le_bytes());
        bytes[18..20].copy_from_slice(&y.to_le_bytes());
        bytes[24..26].copy_from_slice(&magic.to_le_bytes());
        bytes[26..28].copy_from_slice(&level.to_le_bytes());
    }
    Ok(())
}
#[derive(Clone, Debug)]
pub struct SpellEffect {
    /// Worker-captured caster location; not an extra wire field.
    pub source_position: Option<[u16; 2]>,
    pub actor: u32,
    pub position: [u16; 2],
    pub skill: u16,
    pub level: u16,
    pub targets: Vec<(u32, u32, u32)>,
    pub raw: Vec<u8>,
}
impl SpellEffect {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1105, 32)?;
        let count = usize::from(bytes[16]);
        if count > 82 || bytes.len() != 32 + 12 * count {
            return Err("Invalid native spell target count/tail".into());
        }
        let mut targets = Vec::with_capacity(count);
        for i in 0..count {
            let o = 20 + i * 12;
            targets.push((
                packet::dword(bytes, o)?,
                packet::dword(bytes, o + 4)?,
                packet::dword(bytes, o + 8)?,
            ));
        }
        Ok(Self {
            actor: packet::dword(bytes, 4)?,
            position: [packet::word(bytes, 8)?, packet::word(bytes, 10)?],
            source_position: None,
            skill: packet::word(bytes, 12)?,
            level: packet::word(bytes, 14)?,
            targets,
            raw: bytes.to_vec(),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sent_pickup_uses_local_actor_not_floor_identity_and_needs_no_echo() {
        let mut floor = [0; 20];
        floor[0] = 20;
        floor[2..4].copy_from_slice(&1101u16.to_le_bytes());
        floor[4..8].copy_from_slice(&987u32.to_le_bytes());
        floor[8..12].copy_from_slice(&1000000u32.to_le_bytes());
        floor[12..14].copy_from_slice(&444u16.to_le_bytes());
        floor[14..16].copy_from_slice(&453u16.to_le_bytes());
        floor[18] = 1;
        let item = crate::ground::Item::decode(&floor).unwrap();
        let request = item.pickup();
        assert!(matches!(
            Event::sent(&request, Some(42)).unwrap(),
            Some(Event::PickupStarted {
                actor: 42,
                position: [444, 453]
            })
        ));
        assert!(Event::sent(&request, None).unwrap().is_none());
        assert!(Event::sent(&floor, Some(42)).unwrap().is_none());
        assert_eq!(crate::ground::Item::decode(&floor).unwrap(), item);
        assert_eq!(packet::dword(&request, 4).unwrap(), 987);
        let attack = attack(1_000_001, 123, [444, 453]).unwrap();
        assert!(matches!(
            Event::sent(&attack, None).unwrap(),
            Some(Event::AttackStarted(_))
        ));
        assert!(Event::sent(&request[..19], Some(42)).is_err());
    }
    #[test]
    fn native_proficiency_keeps_reserved_bytes_and_requires_the_complete_packet() {
        let b = [
            16, 0, 1, 4, 224, 1, 0, 0, 12, 0, 0xab, 0xcd, 0x78, 0x56, 0x34, 0x12,
        ];
        let p = Proficiency::decode(&b).unwrap();
        assert_eq!((p.identity, p.level, p.experience), (480, 12, 0x12345678));
        assert_eq!(p.raw, b);
        for n in 0..b.len() {
            assert!(Proficiency::decode(&b[..n]).is_err());
        }
    }
    #[test]
    fn repeated_attack_deadline_never_bursts_after_a_stall() {
        let start = std::time::Instant::now();
        let interval = std::time::Duration::from_millis(600);
        let mut repeat = Repeat {
            target: 400001,
            map: 1002,
            epoch: 7,
            interval,
            next: start + interval,
        };
        assert!(!repeat.due(start + std::time::Duration::from_millis(599)));
        assert!(repeat.due(start + std::time::Duration::from_secs(10)));
        assert!(!repeat.due(start + std::time::Duration::from_secs(10)));
        assert!(repeat.due(start + std::time::Duration::from_millis(10600)));
    }
    #[test]
    fn hercules_requires_matching_weapon_types_in_both_hands() {
        let item = |kind, slot| packet::ItemInfo {
            identity: u32::from(slot),
            kind,
            slot,
            mode: 1,
            color: 0,
            raw: [0; 44],
        };
        assert!(validate_equipment(1115, &[item(480339, 4), item(420339, 5)]).is_err());
        assert!(validate_equipment(1115, &[item(480339, 4)]).is_err());
        assert!(validate_equipment(1115, &[item(480339, 4), item(480239, 5)]).is_ok());
        assert!(validate_equipment(1015, &[]).is_ok());
    }
    #[test]
    fn encoded_skill_collision_keeps_native_extra_level_xor() {
        let skill = 1115_u16;
        let actor =
            u32::from(1000_u16 ^ skill.wrapping_sub(0x14be).rotate_right(3) ^ 0x915d) + 0x10_0000;
        let mut bytes = cast(actor, 0, [20, 30], skill, 4).unwrap();
        stamp_request(&mut bytes, 0xab).unwrap();
        assert_eq!(packet::word(&bytes, 24).unwrap(), 1000);
        let restored = packet::word(&bytes, 26).unwrap() ^ 0x6279 ^ 0x3721;
        assert_eq!(restored, 0xab04);
    }
    #[test]
    fn native_role_effect_strings_retain_two_trailing_allocation_bytes() {
        let mut bytes = vec![0; 19];
        bytes[..2].copy_from_slice(&19_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1015_u16.to_le_bytes());
        bytes[8] = 10;
        bytes[9] = 1;
        bytes[10] = 6;
        bytes[11..17].copy_from_slice(b"Aegis4");
        bytes[18] = 0x7f;
        let effect = RoleEffect::decode(&bytes).unwrap();
        assert_eq!(effect.names, ["Aegis4"]);
        assert_eq!(effect.raw[18], 0x7f);
        bytes[10] = 7;
        assert!(RoleEffect::decode(&bytes).is_err());
    }
    #[test]
    fn request_has_native_size_and_no_fabricated_damage() {
        let b = attack(1_000_001, 100, [444, 453]).unwrap();
        let p = Interaction::decode(&b).unwrap();
        assert_eq!((p.kind, p.value, p.extra), (2, 0, 0));
        for i in 0..b.len() {
            assert!(Interaction::decode(&b[..i]).is_err());
        }
        assert!(attack(1, 1, [0, 0]).is_err());
    }
    #[test]
    fn magic_encoding_inverts_native_server_rotations_and_stamp_guard() {
        let actor = 1_000_001;
        let mut b = cast(actor, 12345, [444, 453], 1045, 3).unwrap();
        stamp_request(&mut b, 0xab).unwrap();
        let p = Interaction::decode(&b).unwrap();
        assert_eq!(
            (p.target.rotate_right(13) ^ actor ^ 0x5f2d2463).wrapping_add(0x8b90b51a),
            12345
        );
        assert_eq!(
            ((p.value as u16) ^ actor as u16 ^ 0x915d)
                .rotate_left(3)
                .wrapping_add(0x14be),
            1045
        );
        assert_eq!(
            (p.position[0] ^ actor as u16 ^ 0x2ed6)
                .rotate_left(1)
                .wrapping_add(0xdd12),
            444
        );
        assert_eq!(
            (p.position[1] ^ actor as u16 ^ 0xb99b)
                .rotate_left(5)
                .wrapping_add(0x76de),
            453
        );
        assert_eq!(((p.value >> 24) as u8) ^ 0x37, 0xab);
        assert_eq!(((p.value >> 16) as u8) ^ 0x21, 3);
    }
    #[test]
    fn spell_effect_keeps_native_twelve_byte_allocation_tail() {
        let mut b = vec![0; 44];
        b[..2].copy_from_slice(&44_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1105_u16.to_le_bytes());
        b[16] = 1;
        b[20..24].copy_from_slice(&100_u32.to_le_bytes());
        let p = SpellEffect::decode(&b).unwrap();
        assert_eq!(p.targets, [(100, 0, 0)]);
        assert_eq!(p.raw.len(), 44);
        b[16] = 2;
        assert!(SpellEffect::decode(&b).is_err());
    }
}
