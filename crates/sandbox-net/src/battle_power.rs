//! Original client 0x4aac39 components and 0x4b8028 peerage inputs.
use crate::{Result, packet, state::Snapshot};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nobility {
    pub identity: u32,
    pub donation: u64,
    pub bonus: u32,
    pub ranking: i32,
    pub raw: Vec<u8>,
}
impl Nobility {
    pub fn decode(bytes: &[u8]) -> Result<Option<Self>> {
        if bytes.len() < 24
            || bytes.len() > 512
            || packet::word(bytes, 2)? != 2064
            || usize::from(packet::word(bytes, 0)?) != bytes.len()
        {
            return Err("Invalid native nobility packet".into());
        }
        if packet::word(bytes, 4)? != 3 {
            return Ok(None);
        }
        // CMsgPeerage 0x4e2f20 registers its packed table at wire 16.
        if bytes[16] != 1 {
            return Err("Invalid native nobility string count".into());
        }
        let length = usize::from(bytes[17]);
        let end = 18 + length;
        if end > bytes.len() || ![0, 3, 7].contains(&(bytes.len() - end)) {
            return Err("Invalid native nobility string bounds".into());
        }
        let fields: Vec<_> = std::str::from_utf8(&bytes[18..end])?
            .split_ascii_whitespace()
            .collect();
        if fields.len() != 4 {
            return Err("Invalid native nobility fields".into());
        }
        let identity = fields[0].parse()?;
        let bonus = fields[2].parse()?;
        if identity != packet::dword(bytes, 8)? || ![0, 1, 3, 5, 7, 9, 12].contains(&bonus) {
            return Err("Invalid native nobility identity or bonus".into());
        }
        Ok(Some(Self {
            identity,
            donation: fields[1].parse()?,
            bonus,
            ranking: fields[3].parse()?,
            raw: bytes.to_vec(),
        }))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Components {
    pub level: u32,
    pub rebirth: u32,
    pub quality: u32,
    pub sockets: u32,
    pub gems: u32,
    pub upgrades: u32,
    pub other: u32,
}
impl Components {
    pub fn total(self) -> u32 {
        self.level
            + self.rebirth
            + self.quality
            + self.sockets
            + self.gems
            + self.upgrades
            + self.other
    }
}
pub fn calculate(state: &Snapshot) -> Components {
    let mut value = Components {
        level: u32::from(state.character.level),
        rebirth: state.attributes.get(&23).copied().unwrap_or(0).min(2) as u32 * 5,
        quality: 0,
        sockets: 0,
        gems: 0,
        upgrades: 0,
        other: state.nobility.as_ref().map_or(0, |n| n.bonus),
    };
    // 0x4152cd: backsword (421xxx); sort 5: two-handed weapons/bows.
    let double = state
        .items
        .iter()
        .any(|i| i.slot == 4 && (i.kind / 1000 == 421 || i.kind / 100000 == 5));
    for item in state
        .items
        .iter()
        .filter(|i| (1..=8).contains(&i.slot) && i.slot != 7)
    {
        if item.slot == 5 && double
            || item.kind / 10000 == 105
            || u16::from_le_bytes([item.raw[12], item.raw[13]]) == 0
        {
            continue;
        }
        let multiplier = if item.slot == 4 && double { 2 } else { 1 };
        value.quality += match item.kind % 10 {
            6 => 1,
            7 => 2,
            8 => 3,
            9 => 4,
            _ => 0,
        } * multiplier;
        for gem in [item.raw[24], item.raw[25]] {
            value.sockets += u32::from(gem != 0) * multiplier;
            value.gems += u32::from(gem % 10 == 3) * multiplier;
        }
        value.upgrades += u32::from(item.raw[28]) * multiplier;
    }
    value
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Snapshot {
        Snapshot {
            xp_started: None,
            xp_active_started: None,
            proficiencies: Vec::new(),
            skills: Vec::new(),
            guild: None,
            ground: Vec::new(),
            messages: Vec::new(),
            warehouse: None,
            revision: 1,
            appearance_revision: 1,
            character: packet::UserInfo {
                identity: 1234567,
                name: "Fixture".into(),
                mate: String::new(),
                lookface: 1003,
                level: 130,
                profession: 15,
                hair: 0,
                health: 1,
                raw: vec![0; 71],
            },
            attributes: std::collections::BTreeMap::from([(23, 0)]),
            items: Vec::new(),
            attribute_trailer: Vec::new(),
            nobility: None,
        }
    }
    fn gear(slot: u8, kind: u32) -> packet::ItemInfo {
        let mut b = [0; 44];
        b[..2].copy_from_slice(&44_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        b[4..8].copy_from_slice(&u32::from(slot).to_le_bytes());
        b[8..12].copy_from_slice(&kind.to_le_bytes());
        b[12] = 1;
        b[16] = 1;
        b[18] = slot;
        b[24] = 13;
        b[25] = 13;
        b[28] = 12;
        packet::ItemInfo::decode(&b).unwrap()
    }
    #[test]
    fn native_components_count_equipment_and_doubling_without_bottle_or_arrows() {
        let mut s = fixture();
        s.items = vec![
            gear(1, 118109),
            gear(2, 120249),
            gear(3, 130109),
            gear(4, 480339),
            gear(5, 420339),
            gear(6, 150249),
            gear(8, 160249),
            gear(7, 2100025),
            gear(9, 181309),
        ];
        s.nobility = Some(Nobility {
            identity: 1234567,
            donation: 500000000,
            bonus: 12,
            ranking: 0,
            raw: Vec::new(),
        });
        assert_eq!(
            calculate(&s),
            Components {
                level: 130,
                rebirth: 0,
                quality: 28,
                sockets: 14,
                gems: 14,
                upgrades: 84,
                other: 12
            }
        );
        assert_eq!(calculate(&s).total(), 282);
        s.items[3] = gear(4, 421339); // Native backsword doubles; left slot excluded.
        assert_eq!(calculate(&s).total(), 282);
        s.items[3] = gear(4, 500329);
        s.items[4] = gear(5, 1050000);
        assert_eq!(calculate(&s).total(), 282);
        s.items.clear();
        s.nobility = None;
        s.attributes.insert(23, 2);
        assert_eq!(calculate(&s).total(), 140);
    }
    #[test]
    fn peerage_is_bounded_and_preserves_the_native_allocation_tail() {
        let text = b"1234567 500000000 12 0";
        let mut b = vec![0; 25 + text.len()];
        let length = b.len() as u16;
        b[..2].copy_from_slice(&length.to_le_bytes());
        b[2..4].copy_from_slice(&2064_u16.to_le_bytes());
        b[4] = 3;
        b[8..12].copy_from_slice(&1234567_u32.to_le_bytes());
        b[16] = 1;
        b[17] = text.len() as u8;
        b[18..18 + text.len()].copy_from_slice(text);
        let n = Nobility::decode(&b).unwrap().unwrap();
        assert_eq!(n.bonus, 12);
        assert_eq!(n.ranking, 0);
        assert_eq!(n.raw, b);
        let mut state = crate::state::State::default();
        state.initialize(fixture().character).unwrap();
        state.nobility(&b).unwrap();
        let revision = state.snapshot().unwrap().revision;
        state.nobility(&b).unwrap();
        assert_eq!(state.snapshot().unwrap().revision, revision);
        let mut foreign = b.clone();
        foreign[8..12].copy_from_slice(&2234567_u32.to_le_bytes());
        foreign[18] = b'2';
        state.nobility(&foreign).unwrap();
        assert_eq!(
            state.snapshot().unwrap().nobility.unwrap().identity,
            1234567
        );
        b[8] = 0;
        assert!(Nobility::decode(&b).is_err());
        assert!(state.nobility(&b).is_err());
        assert_eq!(state.snapshot().unwrap().revision, revision);
        for size in 0..24 {
            assert!(Nobility::decode(&b[..size]).is_err());
        }
    }
}
