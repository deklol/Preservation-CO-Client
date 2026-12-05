//! Bounded server-owned NPC state, coalesced independently of UI event delivery.
use crate::{Result, packet::NpcInfo};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Entities {
    attack_duration: std::time::Duration,
    local_flags: u64,
    attack_until: Option<std::time::Instant>,
    local_identity: u32,
    revision: u64,
    npcs: BTreeMap<u32, NpcInfo>,
    actors: BTreeMap<u32, crate::actors::Actor>,
    events: std::collections::VecDeque<(u64, std::time::Instant, crate::combat::Event)>,
    event_sequence: u64,
}

pub struct Snapshot {
    pub revision: u64,
    pub npcs: Vec<NpcInfo>,
    pub actors: Vec<crate::actors::Actor>,
    pub events: Vec<(u64, std::time::Instant, crate::combat::Event)>,
}
impl Entities {
    pub fn set_local_flags(&mut self, flags: u64) {
        self.local_flags = flags;
    }
    pub fn set_attack_duration(&mut self, duration: std::time::Duration) {
        self.attack_duration = duration;
    }
    pub fn attack_active(&self, now: std::time::Instant) -> bool {
        self.attack_until.is_some_and(|until| now < until)
    }
    pub fn set_local_identity(&mut self, identity: u32) {
        self.local_identity = identity;
    }
    pub fn clear(&mut self) {
        self.attack_until = None;
        self.npcs.clear();
        self.actors.clear();
        self.events.clear();
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn upsert(&mut self, npc: NpcInfo) -> Result<()> {
        if npc.identity == 0 {
            return Err("Invalid NPC identity".into());
        }
        if self.npcs.get(&npc.identity) == Some(&npc) {
            return Ok(());
        }
        if self.npcs.len() >= 512 && !self.npcs.contains_key(&npc.identity) {
            return Err("NPC visibility set exceeds capacity".into());
        }
        self.npcs.insert(npc.identity, npc);
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn remove(&mut self, identity: u32) {
        if self.actors.remove(&identity).is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        if self.npcs.remove(&identity).is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn snapshot(&self, previous: Option<u64>) -> Option<Snapshot> {
        (previous != Some(self.revision)).then(|| Snapshot {
            revision: self.revision,
            npcs: self.npcs.values().cloned().collect(),
            actors: self.actors.values().cloned().collect(),
            events: self.events.iter().cloned().collect(),
        })
    }
    pub fn actor(&self, identity: u32) -> Option<&crate::actors::Actor> {
        self.actors.get(&identity)
    }
    pub fn combat(&mut self, event: crate::combat::Event) {
        let now = std::time::Instant::now();
        if let crate::combat::Event::Pickup { actor, position } = &event
            && let Some(a) = self.actors.get_mut(actor)
            && a.motion != crate::actors::Motion::Dead
        {
            a.position = *position;
            a.from = *position;
            a.motion = crate::actors::Motion::Pickup;
            a.changed = now;
            a.sequence = a.sequence.wrapping_add(1);
        }
        if let crate::combat::Event::AttackStarted(p) = &event
            && p.actor == self.local_identity
        {
            self.attack_until =
                Some(now + crate::combat::attack_duration(self.attack_duration, self.local_flags));
        }
        if let crate::combat::Event::Interaction(p) = &event {
            if [2, 14, 25].contains(&p.kind)
                && let Some(a) = self.actors.get_mut(&p.actor)
            {
                a.motion = crate::actors::Motion::Attack(p.kind);
                a.changed = now;
                a.sequence = a.sequence.wrapping_add(1);
            }
            if p.kind == 14
                && let Some(a) = self.actors.get_mut(&p.target)
            {
                a.motion = crate::actors::Motion::Dead;
                a.spawn.health = 0;
                a.attributes.insert(0, 0);
                a.changed = now;
                a.sequence = a.sequence.wrapping_add(1);
            } else if [2, 25].contains(&p.kind)
                && let Some(a) = self.actors.get_mut(&p.target)
            {
                let health = a
                    .attributes
                    .get(&0)
                    .copied()
                    .unwrap_or(u64::from(a.spawn.health));
                a.attributes
                    .insert(0, health.saturating_sub(u64::from(p.value)));
            }
        }
        if self.events.len() >= 64 {
            let own = |event: &crate::combat::Event| match event {
                crate::combat::Event::Pickup { actor, .. }
                | crate::combat::Event::PickupStarted { actor, .. } => {
                    *actor == self.local_identity
                }
                crate::combat::Event::Interaction(p) | crate::combat::Event::AttackStarted(p) => {
                    p.actor == self.local_identity || p.target == self.local_identity
                }
                crate::combat::Event::Spell(p) => {
                    p.actor == self.local_identity
                        || p.targets.iter().any(|t| t.0 == self.local_identity)
                }
                crate::combat::Event::RoleEffect(p) => p.actor == self.local_identity,
            };
            // Nearby creature fights must not erase every local result between
            // UI polls. Reserve at most half the bounded history for either side.
            let local_count = self.events.iter().filter(|(_, _, e)| own(e)).count();
            let evict_local = local_count > 32 || (local_count == 32 && own(&event));
            let index = self
                .events
                .iter()
                .position(|(_, _, e)| own(e) == evict_local)
                .unwrap_or(0);
            self.events.remove(index);
        }
        self.event_sequence = self.event_sequence.wrapping_add(1);
        self.events.push_back((self.event_sequence, now, event));
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn spawn(&mut self, spawn: crate::actors::Spawn) -> Result<()> {
        if self.actors.len() >= 512 && !self.actors.contains_key(&spawn.identity) {
            return Err("Actor visibility exceeds capacity".into());
        }
        if self
            .actors
            .get(&spawn.identity)
            .is_some_and(|a| a.spawn == spawn)
        {
            return Ok(());
        }
        self.actors.insert(
            spawn.identity,
            crate::actors::Actor::new(spawn, std::time::Instant::now()),
        );
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn walk(&mut self, bytes: &[u8]) -> Result<()> {
        crate::packet::sized(bytes, 1005, 12)?;
        if let Some(a) = self.actors.get_mut(&crate::packet::dword(bytes, 4)?) {
            a.walk(bytes, std::time::Instant::now())?;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn action(&mut self, action: crate::packet::Action) {
        if let Some(a) = self.actors.get_mut(&action.identity) {
            a.action(action, std::time::Instant::now());
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn attributes(&mut self, bytes: &[u8]) -> Result<()> {
        let batch = crate::state::decode(bytes)?;
        if let Some(a) = self.actors.get_mut(&batch.identity) {
            let flags = batch
                .updates
                .iter()
                .find(|(kind, _)| *kind == 26)
                .map(|(_, value)| *value);
            let mut attributes = a.attributes.clone();
            for (kind, value) in batch.updates {
                attributes.insert(kind, value);
            }
            if attributes.len() > 128 {
                return Err("Excessive actor attributes".into());
            }
            let lookface = attributes
                .get(&12)
                .map(|value| u32::try_from(*value))
                .transpose()
                .map_err(|_| "Invalid actor lookface")?;
            let hair = attributes
                .get(&27)
                .map(|value| u16::try_from(*value))
                .transpose()
                .map_err(|_| "Invalid actor hair")?;
            a.attributes = attributes;
            a.attribute_trailer = batch.trailer;
            if let Some(flags) = flags {
                a.status_flags(flags, std::time::Instant::now());
            }
            if let Some(value) = lookface {
                a.spawn.lookface = value;
            }
            if let Some(value) = hair {
                a.spawn.hair = value;
            }
            if a.motion == crate::actors::Motion::Dead
                && a.spawn.flags & 0x20 == 0
                && a.attributes.get(&0).is_some_and(|hp| *hp > 0)
            {
                a.motion = crate::actors::Motion::Idle;
                a.fade_started = None;
                a.changed = std::time::Instant::now();
            }
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_status_starts_fade_and_fresh_spawn_clears_it() {
        let mut entities = Entities::default();
        let raw = crate::actors::tests::spawn_packet(400001);
        entities
            .spawn(crate::actors::Spawn::decode(&raw).unwrap())
            .unwrap();
        let mut bytes = vec![0; 36];
        bytes[..2].copy_from_slice(&36u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1017u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&400001u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&1u32.to_le_bytes());
        bytes[12..16].copy_from_slice(&26u32.to_le_bytes());
        bytes[16..24].copy_from_slice(&0x820u64.to_le_bytes());
        entities.attributes(&bytes).unwrap();
        let actor = entities.actor(400001).unwrap();
        let end = actor.fade_started.unwrap() + std::time::Duration::from_millis(3750);
        assert_eq!(actor.motion, crate::actors::Motion::Dead);
        assert_eq!(actor.opacity(end), 0.);
        // Presentation expiry never fabricates a server despawn.
        assert_eq!(entities.snapshot(None).unwrap().actors.len(), 1);
        entities
            .spawn(crate::actors::Spawn::decode(&raw).unwrap())
            .unwrap();
        assert_eq!(
            entities.actor(400001).unwrap().motion,
            crate::actors::Motion::Idle
        );
        assert!(entities.actor(400001).unwrap().fade_started.is_none());
        entities.remove(400001);
        assert!(entities.snapshot(None).unwrap().actors.is_empty());
    }
    #[test]
    fn sent_attack_gates_locomotion_without_inventing_damage() {
        let mut entities = Entities::default();
        entities.set_local_identity(1_000_001);
        entities.set_attack_duration(std::time::Duration::from_millis(600));
        let mut raw = crate::actors::tests::spawn_packet(400001);
        raw[48..50].copy_from_slice(&33u16.to_le_bytes());
        entities
            .spawn(crate::actors::Spawn::decode(&raw).unwrap())
            .unwrap();
        let request = crate::combat::Interaction::decode(
            &crate::combat::attack(1_000_001, 400001, [20, 30]).unwrap(),
        )
        .unwrap();
        let start = std::time::Instant::now();
        entities.combat(crate::combat::Event::AttackStarted(request));
        assert!(entities.attack_active(start + std::time::Duration::from_millis(500)));
        assert!(!entities.attack_active(start + std::time::Duration::from_secs(1)));
        assert_eq!(entities.actor(400001).unwrap().spawn.health, 33);
        assert!(!entities.actor(400001).unwrap().attributes.contains_key(&0));
        entities.clear();
        assert!(!entities.attack_active(start));
    }
    #[test]
    fn busy_creature_fights_preserve_local_results_between_polls() {
        let mut entities = Entities::default();
        entities.set_local_identity(1_000_001);
        let result = |actor, target| {
            crate::combat::Event::Interaction(
                crate::combat::Interaction::decode(
                    &crate::combat::attack(actor, target, [20, 30]).unwrap(),
                )
                .unwrap(),
            )
        };
        entities.combat(result(1_000_001, 400001));
        for _ in 0..512 {
            entities.combat(result(400002, 400003));
        }
        let events = entities.snapshot(None).unwrap().events;
        assert_eq!(events.len(), 64);
        assert!(events.iter().any(|(_,_,event)|matches!(event,crate::combat::Event::Interaction(p) if p.actor==1_000_001)));
    }
    #[test]
    fn pickup_acknowledgement_animates_picker_without_deleting_actor() {
        let mut entities = Entities::default();
        entities
            .spawn(
                crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(400001)).unwrap(),
            )
            .unwrap();
        entities.combat(crate::combat::Event::Pickup {
            actor: 400001,
            position: [22, 33],
        });
        let actor = entities.actor(400001).unwrap();
        assert_eq!(actor.position, [22, 33]);
        assert_eq!(actor.from, [22, 33]);
        assert_eq!(actor.motion, crate::actors::Motion::Pickup);
        assert_eq!(entities.snapshot(None).unwrap().actors.len(), 1);
    }
    #[test]
    fn actors_and_events_are_bounded_and_map_clear_discards_both() {
        let mut entities = Entities::default();
        for id in 1..=512 {
            entities
                .spawn(
                    crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(id)).unwrap(),
                )
                .unwrap();
        }
        assert!(
            entities
                .spawn(
                    crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(513)).unwrap()
                )
                .is_err()
        );
        for _ in 0..80 {
            entities.combat(crate::combat::Event::Interaction(
                crate::combat::Interaction::decode(
                    &crate::combat::attack(1, 2, [200, 200]).unwrap(),
                )
                .unwrap(),
            ));
        }
        assert_eq!(entities.snapshot(None).unwrap().events.len(), 64);
        entities.remove(1);
        assert_eq!(entities.snapshot(None).unwrap().actors.len(), 511);
        entities.clear();
        let snapshot = entities.snapshot(None).unwrap();
        assert!(snapshot.actors.is_empty() && snapshot.events.is_empty());
    }
    #[test]
    fn malformed_actor_attribute_batch_does_not_partially_mutate_appearance() {
        let mut entities = Entities::default();
        entities
            .spawn(crate::actors::Spawn::decode(&crate::actors::tests::spawn_packet(1)).unwrap())
            .unwrap();
        let mut bytes = vec![0; 36];
        bytes[..2].copy_from_slice(&36_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1017_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&1_u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&1_u32.to_le_bytes());
        bytes[12..16].copy_from_slice(&12_u32.to_le_bytes());
        bytes[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(entities.attributes(&bytes).is_err());
        let actor = entities.actor(1).unwrap();
        assert_eq!(actor.spawn.lookface, 1003);
        assert!(actor.attributes.is_empty());
    }
    fn npc(identity: u32) -> NpcInfo {
        let mut raw = vec![0; 20];
        raw[..2].copy_from_slice(&20_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&identity.to_le_bytes());
        NpcInfo::decode(&raw).unwrap()
    }
    #[test]
    fn visibility_updates_are_coalesced_bounded_and_removed_by_identity() {
        let mut entities = Entities::default();
        assert!(entities.snapshot(None).unwrap().npcs.is_empty());
        assert!(entities.snapshot(Some(0)).is_none());
        for id in 1..=512 {
            entities.upsert(npc(id)).unwrap();
        }
        let snapshot = entities.snapshot(None).unwrap();
        assert_eq!(snapshot.npcs.len(), 512);
        entities.upsert(npc(1)).unwrap();
        assert!(entities.snapshot(Some(snapshot.revision)).is_none());
        assert!(entities.upsert(npc(513)).is_err());
        let mut moved = npc(1);
        moved.x = 123;
        entities.upsert(moved).unwrap();
        assert_eq!(entities.snapshot(None).unwrap().npcs[0].x, 123);
        entities.remove(1);
        entities.upsert(npc(513)).unwrap();
        let snapshot = entities.snapshot(None).unwrap();
        entities.remove(999);
        assert!(entities.snapshot(Some(snapshot.revision)).is_none());
        assert_eq!(snapshot.npcs.first().unwrap().identity, 2);
        assert_eq!(snapshot.npcs.last().unwrap().identity, 513);
    }
}
