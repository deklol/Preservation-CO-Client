//! Bounded server-owned NPC state, coalesced independently of UI event delivery.
use crate::{Result, packet::NpcInfo};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Entities {
    revision: u64,
    npcs: BTreeMap<u32, NpcInfo>,
}

pub struct Snapshot {
    pub revision: u64,
    pub npcs: Vec<NpcInfo>,
}
impl Entities {
    pub fn clear(&mut self) {
        self.npcs.clear();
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
        if self.npcs.remove(&identity).is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn snapshot(&self, previous: Option<u64>) -> Option<Snapshot> {
        (previous != Some(self.revision)).then(|| Snapshot {
            revision: self.revision,
            npcs: self.npcs.values().cloned().collect(),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
