//! Native 20-byte MsgMapItem (1101), verified at client 0x4dce50 / 0x4dcfac.
use crate::{Result, packet};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub identity: u32,
    pub kind: u32,
    pub x: u16,
    pub y: u16,
    pub color: u16,
    pub action: u8,
    pub raw: [u8; 20],
}
impl Item {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1101, 20)?;
        if bytes.len() != 20 {
            return Err("Unexpected native ground-item size".into());
        }
        let item = Self {
            identity: packet::dword(bytes, 4)?,
            kind: packet::dword(bytes, 8)?,
            x: packet::word(bytes, 12)?,
            y: packet::word(bytes, 14)?,
            color: packet::word(bytes, 16)?,
            action: bytes[18],
            raw: bytes.try_into()?,
        };
        if item.identity == 0 || item.action == 1 && item.kind == 0 {
            return Err("Invalid ground-item identity/type".into());
        }
        Ok(item)
    }
    pub fn pickup(&self) -> Vec<u8> {
        let mut bytes = vec![0; 20];
        bytes[0] = 20;
        bytes[2..4].copy_from_slice(&1101_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.identity.to_le_bytes());
        bytes[12..14].copy_from_slice(&self.x.to_le_bytes());
        bytes[14..16].copy_from_slice(&self.y.to_le_bytes());
        bytes[18] = 3;
        bytes
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floor_packet_has_native_byte_action_and_complete_bounds() {
        let mut b = vec![0; 20];
        b[0] = 20;
        b[2..4].copy_from_slice(&1101_u16.to_le_bytes());
        b[4] = 42;
        b[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
        b[12] = 20;
        b[14] = 30;
        b[18] = 1;
        b[19] = 0xab;
        let i = Item::decode(&b).unwrap();
        assert_eq!(i.raw[19], 0xab);
        let pickup = i.pickup();
        assert_eq!(pickup[18], 3);
        assert_eq!(packet::dword(&pickup, 8).unwrap(), 0);
        for end in 0..b.len() {
            assert!(Item::decode(&b[..end]).is_err());
        }
        b[0] = 21;
        b.push(0);
        assert!(Item::decode(&b).is_err());
    }
}
