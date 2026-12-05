//! Frozen 5065 MagicType.dat: indexed 1584-byte records, not classic XOR DAT.
use std::{collections::BTreeMap, error::Error};
#[derive(Clone, Debug)]
pub struct Definition {
    pub identity: u32,
    pub level: u32,
    pub name: String,
    pub raw: Vec<u8>,
}
impl Definition {
    pub fn playback(&self) -> u32 {
        self.number(140)
    }
    pub fn asset(&self, offset: usize) -> Option<String> {
        let bytes = self.raw.get(offset..offset + 64)?;
        let bytes = bytes.split(|b| *b == 0).next()?;
        let text = std::str::from_utf8(bytes).ok()?.trim();
        (!text.is_empty()
            && !text.eq_ignore_ascii_case("NULL")
            && text.len() <= 63
            && !text.chars().any(char::is_control))
        .then(|| text.replace('\\', "/"))
    }
    pub fn category(&self) -> u32 {
        self.number(88)
    }
    pub fn visible(&self) -> bool {
        self.number(1576) != 3
    }
    pub fn number(&self, offset: usize) -> u32 {
        u32::from_le_bytes(
            self.raw[offset..offset + 4]
                .try_into()
                .expect("validated magic record"),
        )
    }
    pub fn description(&self) -> String {
        let text = &self.raw[148..212];
        let text = text.split(|b| *b == 0).next().unwrap_or_default();
        encoding_rs::WINDOWS_1252.decode(text).0.replace('~', " ")
    }
    /// Native magic object has a twelve-byte prefix before this record.
    /// Conquer.exe 0x4c4423 reads object+0x30 (record+36).
    pub fn target_flags(&self) -> u32 {
        u32::from_le_bytes(self.raw[36..40].try_into().expect("validated magic record"))
    }
    pub fn sort(&self) -> u32 {
        u32::from_le_bytes(self.raw[4..8].try_into().expect("validated magic record"))
    }
}
pub struct Catalog {
    pub records: BTreeMap<(u32, u32), Definition>,
}
impl Catalog {
    pub fn parse(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        let word = |o: usize| -> Result<u32, Box<dyn Error>> {
            Ok(u32::from_le_bytes(
                bytes
                    .get(o..o + 4)
                    .ok_or("Truncated magic field")?
                    .try_into()?,
            ))
        };
        let count = word(0)? as usize;
        if count > 4096 || bytes.len() != 4 + count * (4 + 1584) {
            return Err("Unsupported MagicType record layout".into());
        }
        let mut records = BTreeMap::new();
        for i in 0..count {
            let offset = 4 + count * 4 + i * 1584;
            let identity = word(offset)?;
            let level = word(offset + 40)?;
            if identity.checked_mul(10).and_then(|n| n.checked_add(level)) != Some(word(4 + i * 4)?)
            {
                return Err("MagicType index mismatch".into());
            }
            let text = &bytes[offset + 8..offset + 24];
            let text = text.split(|b| *b == 0).next().unwrap_or_default();
            let (name, _, failed) = encoding_rs::WINDOWS_1252.decode(text);
            if failed || name.chars().any(char::is_control) {
                return Err("Invalid native magic name".into());
            }
            records
                .entry((identity, level))
                .or_insert_with(|| Definition {
                    identity,
                    level,
                    name: name.into_owned(),
                    raw: bytes[offset..offset + 1584].to_vec(),
                });
        }
        Ok(Self { records })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_records_preserve_unknown_fields_and_reject_truncation() {
        let mut bytes = vec![0; 1592];
        bytes[..4].copy_from_slice(&1_u32.to_le_bytes());
        bytes[4..8].copy_from_slice(&10450_u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&1045_u32.to_le_bytes());
        bytes[16..25].copy_from_slice(b"FastBlade");
        let c = Catalog::parse(&bytes).unwrap();
        let d = &c.records[&(1045, 0)];
        assert_eq!(d.name, "FastBlade");
        assert_eq!(d.raw.len(), 1584);
        assert!(Catalog::parse(&bytes[..bytes.len() - 1]).is_err());
        bytes[4] = 0;
        assert!(Catalog::parse(&bytes).is_err());
    }
}
