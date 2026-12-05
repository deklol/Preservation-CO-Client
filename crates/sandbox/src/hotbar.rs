//! Local presentation bindings; item identities and ownership stay server-owned.
use crate::assets::Result;
use sandbox_net::social::Social;
use std::path::{Path, PathBuf};
/// Native HUD 0x436338 advances ItemUse once per 50 ms, without looping.
pub fn use_frame(elapsed: std::time::Duration) -> Option<usize> {
    let frame = elapsed.as_millis() / 50;
    (frame < 9).then_some(frame as usize)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Social(Social),
    Consumable(u32),
}
#[derive(Clone, Default)]
pub struct Bar {
    pub slots: [Option<Binding>; 10],
    profile: Option<(String, u32, PathBuf)>,
}
impl Bar {
    pub fn select_profile(&mut self, settings: &Path, realm: &str, identity: u32) -> Result<bool> {
        if self
            .profile
            .as_ref()
            .is_some_and(|(r, id, _)| r == realm && *id == identity)
        {
            return Ok(false);
        }
        let key = realm
            .as_bytes()
            .iter()
            .take(64)
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let path = settings.with_file_name(format!("hotbar-{key}-{identity}.json"));
        self.slots = [None; 10];
        self.profile = Some((realm.to_owned(), identity, path.clone()));
        if path.exists() {
            if std::fs::metadata(&path)?.len() > 4096 {
                return Err("Shortcut cache exceeds limit".into());
            }
            self.slots = decode(&std::fs::read(path)?)?;
        }
        Ok(true)
    }
    pub fn save(&self) -> Result<()> {
        if let Some((_, _, path)) = &self.profile {
            let slots = self.slots.map(|slot| match slot {
                Some(Binding::Social(a)) => serde_json::json!({"action":a.id()}),
                Some(Binding::Consumable(kind)) => serde_json::json!({"item":kind}),
                None => serde_json::Value::Null,
            });
            std::fs::write(
                path,
                serde_json::to_vec(&serde_json::json!({"schema":1,"slots":slots}))?,
            )?;
        }
        Ok(())
    }
    pub fn drop_binding(
        &mut self,
        source: Option<usize>,
        binding: Binding,
        target: Option<usize>,
    ) -> Result<()> {
        if source.is_some_and(|s| s >= 10 || self.slots[s] != Some(binding))
            || target.is_some_and(|t| t >= 10)
        {
            return Err("Shortcut changed during dragging".into());
        }
        match (source, target) {
            (Some(a), Some(b)) => self.slots.swap(a, b),
            (None, Some(b)) => self.slots[b] = Some(binding),
            (Some(a), None) => self.slots[a] = None,
            (None, None) => return Ok(()),
        }
        self.save()
    }
    pub fn item_types(&self) -> Vec<u32> {
        self.slots
            .iter()
            .filter_map(|b| match b {
                Some(Binding::Consumable(kind)) => Some(*kind),
                _ => None,
            })
            .collect()
    }
}
fn decode(bytes: &[u8]) -> Result<[Option<Binding>; 10]> {
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    if value["schema"] != 1 {
        return Err("Unknown shortcut cache schema".into());
    }
    let slots = value["slots"]
        .as_array()
        .filter(|s| s.len() == 10)
        .ok_or("Shortcut cache needs ten cells")?;
    let mut result = [None; 10];
    for (i, slot) in slots.iter().enumerate() {
        result[i] = if slot.is_null() {
            None
        } else if let Some(id) = slot["action"].as_u64() {
            Some(Binding::Social(
                Social::from_id(id.try_into()?).ok_or("Unknown shortcut action")?,
            ))
        } else if let Some(id) = slot["item"].as_u64().filter(|id| *id > 0) {
            Some(Binding::Consumable(id.try_into()?))
        } else {
            return Err("Invalid shortcut binding".into());
        };
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_item_use_has_nine_fifty_millisecond_frames_and_then_stops() {
        for (ms, want) in [
            (0, Some(0)),
            (49, Some(0)),
            (50, Some(1)),
            (400, Some(8)),
            (449, Some(8)),
            (450, None),
            (1000, None),
        ] {
            assert_eq!(use_frame(std::time::Duration::from_millis(ms)), want);
        }
    }
    #[test]
    fn copying_moving_swapping_and_unbinding_never_changes_inventory() {
        let mut b = Bar::default();
        let sit = Binding::Social(Social::Sit);
        let potion = Binding::Consumable(1000000);
        b.drop_binding(None, sit, Some(0)).unwrap();
        b.drop_binding(None, potion, Some(1)).unwrap();
        b.drop_binding(Some(0), sit, Some(1)).unwrap();
        assert_eq!(&b.slots[..2], &[Some(potion), Some(sit)]);
        assert!(b.drop_binding(Some(0), sit, None).is_err());
        b.drop_binding(Some(1), sit, None).unwrap();
        assert_eq!(b.slots[1], None);
        assert!(b.drop_binding(None, potion, Some(10)).is_err());
    }
    #[test]
    fn cached_actions_and_slot_counts_are_validated() {
        assert!(decode(br#"{"schema":1,"slots":[{"action":220},null,null,null,null,null,null,null,null,null]}"#).is_err());
        assert!(decode(br#"{"schema":1,"slots":[]}"#).is_err());
        let b=decode(br#"{"schema":1,"slots":[{"action":250},{"item":1000000},null,null,null,null,null,null,null,null]}"#).unwrap();
        assert_eq!(b[0], Some(Binding::Social(Social::Sit)));
    }
}
