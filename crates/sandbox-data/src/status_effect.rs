//! Original statuseffect.ini: hexadecimal mask, role C3 effect, optional sprite.
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Catalog {
    pub effects: BTreeMap<u64, String>,
}
impl Catalog {
    pub fn parse(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        if bytes.len() > 64 * 1024 {
            return Err("Status effect catalog exceeds limit".into());
        }
        let mut effects = BTreeMap::new();
        for line in std::str::from_utf8(bytes)?
            .lines()
            .filter(|line| !line.trim().is_empty())
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() != 3 {
                return Err("Invalid native status effect row".into());
            }
            let mask = u64::from_str_radix(fields[0], 16)?;
            if mask != 0 && !fields[1].eq_ignore_ascii_case("NULL") {
                if !mask.is_power_of_two() || fields[1].len() > 63 || effects.len() >= 64 {
                    return Err("Invalid native status effect mapping".into());
                }
                if effects.insert(mask, fields[1].to_owned()).is_some() {
                    return Err("Duplicate native status effect mask".into());
                }
            }
        }
        Ok(Self { effects })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_masks_select_role_effects_without_inventing_sprite_art() {
        let c = Catalog::parse(
            b"00000040 NULL TeamLeader\n00800000 Tornado NULL\n00040000 SuperSoldier NULL",
        )
        .unwrap();
        assert_eq!(c.effects[&0x800000], "Tornado");
        assert_eq!(c.effects[&0x40000], "SuperSoldier");
        assert!(!c.effects.contains_key(&0x40));
        assert!(Catalog::parse(b"3 invalid NULL").is_err());
    }
}
