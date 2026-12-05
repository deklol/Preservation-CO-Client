//! Coalesced, server-owned local character values. Unknown native attributes survive.
use crate::{Result, packet};
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Snapshot {
    /// Presentation clock only; expiry never changes received status flags.
    pub xp_active_started: Option<std::time::Instant>,
    pub xp_started: Option<std::time::Instant>,
    pub proficiencies: Vec<crate::combat::Proficiency>,
    pub skills: Vec<crate::combat::Skill>,
    pub guild: Option<crate::guild::Guild>,
    pub ground: Vec<crate::ground::Item>,
    pub messages: Vec<(u64, String)>,
    pub warehouse: Option<crate::warehouse::Warehouse>,
    pub nobility: Option<crate::battle_power::Nobility>,
    pub revision: u64,
    pub appearance_revision: u64,
    pub character: packet::UserInfo,
    pub attributes: BTreeMap<u32, u64>,
    pub items: Vec<packet::ItemInfo>,
    pub attribute_trailer: Vec<u8>,
}
impl Snapshot {
    pub fn xp_ready(&self) -> bool {
        self.attributes
            .get(&26)
            .is_some_and(|flags| flags & 16 != 0)
            && self
                .xp_started
                .is_some_and(|start| start.elapsed() < std::time::Duration::from_secs(20))
    }
}
#[derive(Default)]
pub struct State {
    xp_active_started: Option<std::time::Instant>,
    xp_started: Option<std::time::Instant>,
    xp_clear_sent: bool,
    proficiencies: BTreeMap<u32, crate::combat::Proficiency>,
    skills: BTreeMap<u16, crate::combat::Skill>,
    guild: Option<crate::guild::Guild>,
    ground: BTreeMap<u32, crate::ground::Item>,
    messages: Vec<(u64, String)>,
    message_sequence: u64,
    warehouse: Option<crate::warehouse::Warehouse>,
    nobility: Option<crate::battle_power::Nobility>,
    revision: u64,
    appearance_revision: u64,
    character: Option<packet::UserInfo>,
    attributes: BTreeMap<u32, u64>,
    items: BTreeMap<u32, packet::ItemInfo>,
    attribute_trailer: Vec<u8>,
}
impl State {
    pub fn status_flags(&self) -> u64 {
        self.attributes.get(&26).copied().unwrap_or(0)
    }
    pub fn expire_xp(&mut self, now: std::time::Instant) -> Option<packet::Action> {
        if self.xp_clear_sent
            || now.saturating_duration_since(self.xp_started?) < std::time::Duration::from_secs(20)
        {
            return None;
        }
        let identity = self.character.as_ref()?.identity;
        self.xp_clear_sent = true;
        self.xp_started = None;
        self.revision = self.revision.wrapping_add(1);
        Some(packet::Action {
            timestamp: 0,
            identity,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 93,
        })
    }
    pub fn guild(&mut self, mut guild: crate::guild::Guild) {
        if let Some(previous) = &self.guild
            && previous.identity == guild.identity
        {
            guild.name = previous.name.clone();
        }
        if self.guild.as_ref() != Some(&guild) {
            self.guild = Some(guild);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn ground(&mut self, item: crate::ground::Item) -> Result<()> {
        match item.action {
            1 => {
                if self.ground.get(&item.identity) == Some(&item) {
                    return Ok(());
                }
                if self.ground.len() >= 1024 && !self.ground.contains_key(&item.identity) {
                    return Err("Excessive visible ground items".into());
                }
                self.ground.insert(item.identity, item);
                self.revision = self.revision.wrapping_add(1);
            }
            2 if self.ground.remove(&item.identity).is_some() => {
                self.revision = self.revision.wrapping_add(1)
            }
            _ => {}
        }
        Ok(())
    }
    pub fn message(&mut self, text: String) -> Result<()> {
        if text.len() > 2048 {
            return Err("Excessive server message".into());
        }
        self.message_sequence = self.message_sequence.wrapping_add(1);
        if self.messages.len() >= 32 {
            self.messages.remove(0);
        }
        self.messages.push((self.message_sequence, text));
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn storage_begin(&mut self, npc: u32) {
        self.warehouse = Some(crate::warehouse::Warehouse {
            npc,
            ..Default::default()
        });
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn storage_clear(&mut self) {
        if !self.ground.is_empty() {
            self.ground.clear();
            self.revision = self.revision.wrapping_add(1);
        }
        if self.warehouse.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn storage(&mut self, bytes: &[u8]) -> Result<()> {
        if let Some(w) = &mut self.warehouse
            && w.receive(bytes)?
        {
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    /// Only server acknowledgements change ownership or equipment positions.
    pub fn item_action(&mut self, action: crate::items::Action) -> Result<()> {
        match action.kind {
            9 => {
                if let Some(w) = &mut self.warehouse
                    && w.npc == action.identity
                {
                    w.balance = Some(action.parameter);
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            3 => {
                if let Some(item) = self.items.remove(&action.identity) {
                    self.revision = self.revision.wrapping_add(1);
                    if [1, 3, 4, 5, 9].contains(&item.slot) {
                        self.appearance_revision = self.appearance_revision.wrapping_add(1);
                    }
                }
            }
            5 | 6 => {
                let slot = if action.kind == 6 {
                    0
                } else {
                    let slot = u8::try_from(action.parameter)?;
                    if !(1..=9).contains(&slot) {
                        return Err("Invalid acknowledged equipment slot".into());
                    }
                    slot
                };
                let item = if action.kind == 6 {
                    self.items
                        .values()
                        .find(|i| u32::from(i.slot) == action.parameter)
                        .cloned()
                } else {
                    self.items.get(&action.identity).cloned()
                };
                if let Some(mut item) = item {
                    item.slot = slot;
                    item.raw[18] = slot;
                    item.mode = 3;
                    item.raw[16] = 3;
                    self.item(item)?;
                }
            }
            17 | 25 => {
                if action.parameter > u16::MAX as u32 {
                    return Err("Invalid durability update".into());
                }
                let item = if action.kind == 17 {
                    self.items
                        .values_mut()
                        .find(|i| u32::from(i.slot) == action.identity && i.slot != 0)
                } else {
                    self.items.get_mut(&action.identity)
                };
                if let Some(item) = item
                    && packet::word(&item.raw, 12)? != action.parameter as u16
                {
                    item.raw[12..14].copy_from_slice(&(action.parameter as u16).to_le_bytes());
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            18 => {
                if let Some(id) = self
                    .items
                    .values()
                    .find(|i| u32::from(i.slot) == action.parameter && i.slot != 0)
                    .map(|i| i.identity)
                {
                    self.items.remove(&id);
                    self.revision = self.revision.wrapping_add(1);
                    self.appearance_revision = self.appearance_revision.wrapping_add(1);
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn initialize(&mut self, character: packet::UserInfo) -> Result<()> {
        self.xp_started = None;
        self.xp_active_started = None;
        self.xp_clear_sent = false;
        self.proficiencies.clear();
        self.skills.clear();
        self.guild = None;
        self.ground.clear();
        self.messages.clear();
        self.message_sequence = 0;
        self.warehouse = None;
        self.nobility = None;
        let raw = &character.raw;
        if raw.len() < 71 {
            return Err("Truncated initial character fields".into());
        }
        self.attributes.clear();
        for (key, offset) in [
            (0, 60),
            (2, 62),
            (6, 64),
            (11, 58),
            (14, 56),
            (15, 54),
            (16, 50),
            (17, 52),
            (27, 12),
        ] {
            self.attributes
                .insert(key, u64::from(packet::word(raw, offset)?));
        }
        for (key, offset) in [(4, 14), (12, 8), (30, 18)] {
            self.attributes
                .insert(key, u64::from(packet::dword(raw, offset)?));
        }
        self.attributes
            .insert(5, u64::from_le_bytes(raw[22..30].try_into()?));
        for (key, offset) in [(7, 67), (13, 66), (23, 69)] {
            self.attributes.insert(key, u64::from(raw[offset]));
        }
        self.character = Some(character);
        self.revision = self.revision.wrapping_add(1);
        self.appearance_revision = self.appearance_revision.wrapping_add(1);
        Ok(())
    }
    pub fn snapshot(&self) -> Option<Snapshot> {
        Some(Snapshot {
            xp_started: self.xp_started,
            xp_active_started: self.xp_active_started,
            proficiencies: self.proficiencies.values().cloned().collect(),
            skills: self.skills.values().cloned().collect(),
            guild: self.guild.clone(),
            ground: self.ground.values().cloned().collect(),
            messages: self.messages.clone(),
            warehouse: self.warehouse.clone(),
            nobility: self.nobility.clone(),
            revision: self.revision,
            appearance_revision: self.appearance_revision,
            character: self.character.clone()?,
            attributes: self.attributes.clone(),
            items: self.items.values().cloned().collect(),
            attribute_trailer: self.attribute_trailer.clone(),
        })
    }
    pub fn snapshot_since(&self, revision: Option<u64>) -> Option<Snapshot> {
        if revision == Some(self.revision) {
            None
        } else {
            self.snapshot()
        }
    }
    pub fn skill(&mut self, skill: crate::combat::Skill) -> Result<()> {
        if self.skills.len() >= 256 && !self.skills.contains_key(&skill.identity) {
            return Err("Too many learned skills".into());
        }
        if self.skills.get(&skill.identity) != Some(&skill) {
            self.skills.insert(skill.identity, skill);
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn proficiency(&mut self, p: crate::combat::Proficiency) -> Result<()> {
        if self.proficiencies.len() >= 128 && !self.proficiencies.contains_key(&p.identity) {
            return Err("Too many proficiencies".into());
        }
        if self.proficiencies.get(&p.identity) != Some(&p) {
            self.proficiencies.insert(p.identity, p);
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn forget(&mut self, action: packet::Action) {
        if self
            .character
            .as_ref()
            .is_none_or(|c| c.identity != action.identity)
        {
            return;
        }
        let changed = match action.subtype {
            109 => u16::try_from(action.data)
                .ok()
                .is_some_and(|id| self.skills.remove(&id).is_some()),
            110 => self.proficiencies.remove(&action.data).is_some(),
            _ => false,
        };
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn combat(&mut self, p: &crate::combat::Interaction) {
        if p.kind == 14
            && self
                .character
                .as_ref()
                .is_some_and(|c| c.identity == p.target)
        {
            self.attributes.insert(0, 0);
            if let Some(character) = &mut self.character {
                character.health = 0;
                character.raw[60..62].fill(0);
            }
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn nobility(&mut self, bytes: &[u8]) -> Result<()> {
        if let Some(n) = crate::battle_power::Nobility::decode(bytes)?
            && self
                .character
                .as_ref()
                .is_some_and(|c| c.identity == n.identity)
            && self.nobility.as_ref() != Some(&n)
        {
            self.nobility = Some(n);
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn item(&mut self, item: packet::ItemInfo) -> Result<()> {
        if ![1, 3].contains(&item.mode) {
            return Ok(());
        }
        if item.identity == 0
            || item.kind == 0
            || self.items.len() >= 512 && !self.items.contains_key(&item.identity)
        {
            return Err("Invalid or excessive local inventory".into());
        }
        if self
            .items
            .get(&item.identity)
            .is_some_and(|old| old.raw == item.raw)
        {
            return Ok(());
        }
        let visible = |slot: u8| [1, 3, 4, 5, 9].contains(&slot);
        let appearance = self
            .items
            .get(&item.identity)
            .map_or(visible(item.slot), |old| {
                (visible(old.slot) || visible(item.slot))
                    && (old.kind, old.slot, old.color) != (item.kind, item.slot, item.color)
            });
        if item.slot != 0 {
            for old in self
                .items
                .values_mut()
                .filter(|old| old.identity != item.identity && old.slot == item.slot)
            {
                old.slot = 0;
                old.raw[18] = 0;
            }
        }
        self.items.insert(item.identity, item);
        self.revision = self.revision.wrapping_add(1);
        if appearance {
            self.appearance_revision = self.appearance_revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn receive(&mut self, bytes: &[u8]) -> Result<()> {
        let Batch {
            identity,
            updates,
            trailer,
        } = decode(bytes)?;
        if self
            .character
            .as_ref()
            .is_none_or(|c| c.identity != identity)
        {
            return Ok(());
        }
        // Validate a complete batch before changing any state.
        for (kind, value) in &updates {
            let limit = match kind {
                7 | 13 | 23 => u8::MAX as u64,
                27 => u16::MAX as u64,
                12 => u32::MAX as u64,
                _ => u64::MAX,
            };
            if *value > limit {
                return Err("Native appearance attribute outside field width".into());
            }
        }
        let additions = updates
            .iter()
            .filter(|(kind, _)| !self.attributes.contains_key(kind))
            .map(|(k, _)| *k)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        if self.attributes.len() + additions > 128 {
            return Err("Excessive distinct character attributes".into());
        }
        self.attribute_trailer = trailer;
        for (kind, value) in updates {
            if self.attributes.get(&kind) == Some(&value) {
                continue;
            }
            if kind == 26 {
                let mask = 0x840000;
                let previous = self.status_flags() & mask;
                let current = value & mask;
                if current == 0 {
                    self.xp_active_started = None;
                } else if previous != current {
                    self.xp_active_started = Some(std::time::Instant::now());
                }
                let ready = value & 16 != 0;
                if !ready || self.attributes.get(&26).is_none_or(|old| old & 16 == 0) {
                    self.xp_started = ready.then(std::time::Instant::now);
                    self.xp_clear_sent = false;
                }
            }
            self.attributes.insert(kind, value);
            self.revision = self.revision.wrapping_add(1);
            if [7, 12, 27].contains(&kind) {
                self.appearance_revision = self.appearance_revision.wrapping_add(1);
            }
            let c = self.character.as_mut().expect("checked local character");
            match kind {
                0 => c.health = value.min(u16::MAX as u64) as u16,
                7 => c.profession = value as u8,
                12 => c.lookface = value as u32,
                13 => c.level = value as u8,
                27 => c.hair = value as u16,
                _ => {}
            }
        }
        Ok(())
    }
}
pub struct Batch {
    pub identity: u32,
    pub updates: Vec<(u32, u64)>,
    pub trailer: Vec<u8>,
}
pub fn decode(bytes: &[u8]) -> Result<Batch> {
    packet::sized(bytes, 1017, 24)?;
    let count = packet::dword(bytes, 8)? as usize;
    if !(1..=84).contains(&count) || ![12 + 12 * count, 24 + 12 * count].contains(&bytes.len()) {
        return Err(format!(
            "Invalid native attribute batch length ({} bytes, {count} entries)",
            bytes.len()
        )
        .into());
    }
    let mut updates = Vec::with_capacity(count);
    for index in 0..count {
        let offset = 12 + 12 * index;
        updates.push((
            packet::dword(bytes, offset)?,
            u64::from_le_bytes(bytes[offset + 4..offset + 12].try_into()?),
        ));
    }
    Ok(Batch {
        identity: packet::dword(bytes, 4)?,
        updates,
        trailer: bytes[12 + 12 * count..].to_vec(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xp_timeout_sends_one_native_clear_and_preserves_received_flags() {
        let mut state = State::default();
        state
            .initialize(packet::UserInfo {
                identity: 42,
                name: "Fixture".into(),
                mate: String::new(),
                lookface: 1003,
                level: 130,
                profession: 15,
                hair: 0,
                health: 100,
                raw: vec![0; 75],
            })
            .unwrap();
        let mut bytes = vec![0; 36];
        bytes[..2].copy_from_slice(&36u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1017u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&42u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&1u32.to_le_bytes());
        bytes[12..16].copy_from_slice(&26u32.to_le_bytes());
        bytes[16..24].copy_from_slice(&16u64.to_le_bytes());
        state.receive(&bytes).unwrap();
        let start = state.xp_started.unwrap();
        assert!(state.snapshot().unwrap().xp_ready());
        state.receive(&bytes).unwrap();
        assert_eq!(state.xp_started, Some(start));
        assert!(
            state
                .expire_xp(start + std::time::Duration::from_millis(19999))
                .is_none()
        );
        let clear = state
            .expire_xp(start + std::time::Duration::from_secs(20))
            .unwrap();
        assert_eq!(
            (clear.identity, clear.subtype, clear.data, clear.x, clear.y),
            (42, 93, 0, 0, 0)
        );
        assert_eq!(state.attributes[&26], 16);
        assert!(!state.snapshot().unwrap().xp_ready());
        assert!(
            state
                .expire_xp(start + std::time::Duration::from_secs(40))
                .is_none()
        );
        bytes[16..24].fill(0);
        state.receive(&bytes).unwrap();
        bytes[16..24].copy_from_slice(&16u64.to_le_bytes());
        state.receive(&bytes).unwrap();
        assert!(state.snapshot().unwrap().xp_ready());
        assert!(!state.xp_clear_sent);
        // A ready window can overlap a received active buff. Expiring the
        // ready prompt must leave the separate active presentation clock alone.
        bytes[16..24].copy_from_slice(&0x800010u64.to_le_bytes());
        state.receive(&bytes).unwrap();
        let active = state.snapshot().unwrap().xp_active_started.unwrap();
        let ready = state.xp_started.unwrap();
        assert!(
            state
                .expire_xp(ready + std::time::Duration::from_secs(20))
                .is_some()
        );
        assert_eq!(state.snapshot().unwrap().xp_active_started, Some(active));
        assert_eq!(state.status_flags(), 0x800010);
        bytes[16..24].copy_from_slice(&0x800000u64.to_le_bytes());
        state.receive(&bytes).unwrap();
        let active = state.snapshot().unwrap().xp_active_started.unwrap();
        state.receive(&bytes).unwrap();
        assert_eq!(state.snapshot().unwrap().xp_active_started, Some(active));
        // The ready-window timeout must never clear an active server buff.
        assert!(
            state
                .expire_xp(active + std::time::Duration::from_secs(60))
                .is_none()
        );
        assert_eq!(state.status_flags(), 0x800000);
        bytes[16..24].fill(0);
        state.receive(&bytes).unwrap();
        assert!(state.snapshot().unwrap().xp_active_started.is_none());
        bytes[16..24].copy_from_slice(&0x800000u64.to_le_bytes());
        state.receive(&bytes).unwrap();
        assert!(state.snapshot().unwrap().xp_active_started.is_some());
        let character = state.snapshot().unwrap().character;
        state.initialize(character).unwrap();
        assert!(state.snapshot().unwrap().xp_active_started.is_none());
    }
    #[test]
    fn removal_actions_cannot_remove_another_characters_skills() {
        let mut state = State::default();
        state
            .initialize(packet::UserInfo {
                identity: 42,
                name: "Fixture".into(),
                mate: String::new(),
                lookface: 1003,
                level: 1,
                profession: 10,
                hair: 0,
                health: 100,
                raw: vec![0; 75],
            })
            .unwrap();
        state
            .skill(crate::combat::Skill {
                identity: 1115,
                level: 0,
                experience: 0,
                raw: [0; 12],
            })
            .unwrap();
        let mut action = packet::Action {
            timestamp: 0,
            identity: 43,
            data: 1115,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 109,
        };
        state.forget(action);
        assert_eq!(state.snapshot().unwrap().skills.len(), 1);
        action.identity = 42;
        state.forget(action);
        assert!(state.snapshot().unwrap().skills.is_empty());
        let revision = state.revision;
        state.forget(action);
        assert_eq!(state.revision, revision);
    }
    #[test]
    fn ground_lifecycle_and_server_messages_are_bounded_and_coalesced() {
        let mut s = State::default();
        let mut raw = [0; 20];
        raw[0] = 20;
        raw[2..4].copy_from_slice(&1101_u16.to_le_bytes());
        raw[4] = 42;
        raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
        raw[18] = 1;
        let item = crate::ground::Item::decode(&raw).unwrap();
        s.ground(item.clone()).unwrap();
        let revision = s.revision;
        s.ground(item).unwrap();
        assert_eq!(s.revision, revision);
        raw[18] = 3;
        s.ground(crate::ground::Item::decode(&raw).unwrap())
            .unwrap();
        assert_eq!(s.ground.len(), 1);
        raw[18] = 2;
        s.ground(crate::ground::Item::decode(&raw).unwrap())
            .unwrap();
        assert!(s.ground.is_empty());
        for n in 0..40 {
            s.message(n.to_string()).unwrap();
        }
        assert_eq!(s.messages.len(), 32);
        assert_eq!(s.messages[0], (9, "8".into()));
        let revision = s.revision;
        assert!(s.message("x".repeat(2049)).is_err());
        assert_eq!(s.revision, revision);
    }
    fn item(id: u32, kind: u32, slot: u8) -> packet::ItemInfo {
        let mut raw = [0; 44];
        raw[0] = 44;
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&id.to_le_bytes());
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        raw[16] = 1;
        raw[18] = slot;
        raw[12..14].copy_from_slice(&1000_u16.to_le_bytes());
        packet::ItemInfo::decode(&raw).unwrap()
    }
    #[test]
    fn item_acknowledgements_use_native_slots_and_durability_contexts() {
        let mut s = State::default();
        s.item(item(100, 420239, 4)).unwrap();
        s.item(item(101, 480239, 0)).unwrap();
        let action = |identity, parameter, kind| crate::items::Action {
            identity,
            parameter,
            kind,
            timestamp: 0,
        };
        s.item_action(action(101, 4, 5)).unwrap();
        assert_eq!(s.items[&100].slot, 0);
        assert_eq!(s.items[&101].slot, 4);
        // Native unequip resolves the parameter slot even if the identity field is zero.
        s.item_action(action(0, 4, 6)).unwrap();
        assert_eq!(s.items[&101].slot, 0);
        s.item_action(action(100, 4, 5)).unwrap();
        s.item_action(action(4, 900, 17)).unwrap();
        assert_eq!(packet::word(&s.items[&100].raw, 12).unwrap(), 900);
        s.item_action(action(101, 800, 25)).unwrap();
        assert_eq!(packet::word(&s.items[&101].raw, 12).unwrap(), 800);
        let revision = s.revision;
        assert!(s.item_action(action(101, 99, 5)).is_err());
        assert_eq!(s.revision, revision);
        s.item_action(action(100, 4, 18)).unwrap();
        assert!(!s.items.contains_key(&100));
        s.item_action(action(101, 0, 3)).unwrap();
        assert!(s.items.is_empty());
        let revision = s.revision;
        s.item_action(action(101, 0, 3)).unwrap();
        assert_eq!(s.revision, revision);
    }
    fn update(id: u32, entries: &[(u32, u64)]) -> Vec<u8> {
        let mut b = vec![0; 12];
        b[2..4].copy_from_slice(&1017_u16.to_le_bytes());
        b[4..8].copy_from_slice(&id.to_le_bytes());
        b[8..12].copy_from_slice(&(entries.len() as u32).to_le_bytes());
        for (k, v) in entries {
            b.extend_from_slice(&k.to_le_bytes());
            b.extend_from_slice(&v.to_le_bytes());
        }
        let length = b.len() as u16;
        b[..2].copy_from_slice(&length.to_le_bytes());
        b
    }
    #[test]
    fn unknown_64_bit_values_survive_and_bad_batches_never_partially_apply() {
        let mut s = State::default();
        let c = packet::UserInfo {
            identity: 42,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 1,
            profession: 10,
            hair: 0,
            health: 100,
            raw: vec![0; 75],
        };
        s.initialize(c).unwrap();
        assert!(!s.snapshot().unwrap().attributes.contains_key(&1));
        s.receive(&update(77, &[(1, 999)])).unwrap();
        assert!(!s.attributes.contains_key(&1));
        s.receive(&update(
            42,
            &[(0, 90), (1, 100), (26, 1_u64 << 60), (999, 123)],
        ))
        .unwrap();
        assert_eq!(s.attributes[&26], 1_u64 << 60);
        assert_eq!(s.attributes[&999], 123);
        let rev = s.revision;
        s.receive(&update(42, &[(0, 90)])).unwrap();
        assert_eq!(s.revision, rev);
        assert!(s.receive(&update(42, &[(0, 50), (13, 999)])).is_err());
        assert_eq!(s.attributes[&0], 90);
        let mut malformed = update(42, &[(0, 1)]);
        malformed.pop();
        assert!(decode(&malformed).is_err());
        let mut padded = update(42, &[(0, 88), (3, 100)]);
        padded.extend_from_slice(&[0xa5; 12]);
        let len = padded.len() as u16;
        padded[..2].copy_from_slice(&len.to_le_bytes());
        s.receive(&padded).unwrap();
        assert_eq!(s.attributes[&0], 88);
        assert_eq!(s.snapshot().unwrap().attribute_trailer, vec![0xa5; 12]);
        padded.push(0);
        let len = padded.len() as u16;
        padded[..2].copy_from_slice(&len.to_le_bytes());
        assert!(s.receive(&padded).is_err());
        assert_eq!(s.attributes[&0], 88);
    }
}
