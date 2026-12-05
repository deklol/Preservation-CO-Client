//! Native package requests and bounded storage lists. No optimistic transfers.
use crate::{Result, packet};
#[derive(Clone, Debug)]
pub struct Item {
    pub identity: u32,
    pub kind: u32,
    pub raw: Vec<u8>,
}
impl Item {
    // Native 0x4e293a passes wire byte 39 (row byte 23) to the color setter.
    pub fn color(&self) -> u16 {
        u16::from(self.raw.get(23).copied().unwrap_or(3))
    }
}
#[derive(Clone, Debug, Default)]
pub struct Warehouse {
    pub npc: u32,
    pub items: Vec<Item>,
    pub balance: Option<u32>,
    pub ready: bool,
    pub raw: Vec<u8>,
}
pub fn request(npc: u32, action: u8, item: u32) -> Result<Vec<u8>> {
    if npc == 0 || action > 2 || (action == 0 && item != 0) || (action != 0 && item == 0) {
        return Err("Invalid warehouse request".into());
    }
    // Original client 0x4e28e0 always allocates 40 bytes, including query/remove.
    let mut bytes = vec![0; 40];
    bytes[..2].copy_from_slice(&40_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1102_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&npc.to_le_bytes());
    bytes[8] = action;
    bytes[9] = 10;
    bytes[12..16].copy_from_slice(&item.to_le_bytes());
    Ok(bytes)
}
impl Warehouse {
    pub fn receive(&mut self, bytes: &[u8]) -> Result<bool> {
        packet::sized(bytes, 1102, 16)?;
        if packet::dword(bytes, 4)? != self.npc {
            return Ok(false);
        }
        let action = bytes[8];
        let mut next = self.clone();
        if action == 2 {
            if ![16, 40].contains(&bytes.len()) {
                return Err("Invalid warehouse removal size".into());
            }
            let id = packet::dword(bytes, 12)?;
            next.items.retain(|i| i.identity != id);
        } else if action <= 1 {
            let count = usize::from(packet::word(bytes, 12)?);
            // Constructor 0x484f0b stores a payload length. The base writer
            // adds the four-byte wire header: 16 + 24 bytes per row.
            if count > 42 || bytes.len() != 16 + 24 * count {
                return Err("Invalid native warehouse list length".into());
            }
            if action == 0 {
                next.items.clear();
            }
            if action == 1 && count != 1 {
                return Err("Invalid warehouse insertion count".into());
            }
            for index in 0..count {
                let offset = 16 + 24 * index;
                let row = bytes
                    .get(offset..offset + 24)
                    .ok_or("Truncated storage row")?;
                let id = packet::dword(row, 0)?;
                let kind = packet::dword(row, 4)?;
                if id == 0 || kind == 0 || next.items.iter().any(|i| i.identity == id) {
                    return Err("Invalid or duplicate storage item".into());
                }
                next.items.push(Item {
                    identity: id,
                    kind,
                    raw: row.to_vec(),
                });
            }
            if next.items.len() > 80 {
                return Err("Warehouse item limit exceeded".into());
            }
            next.ready = true;
        } else {
            return Ok(false);
        }
        next.raw = bytes.to_vec();
        *self = next;
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_withdrawal_can_echo_the_original_forty_byte_request() {
        let mut w = Warehouse {
            npc: 8,
            items: vec![Item {
                identity: 42,
                kind: 500005,
                raw: vec![0; 24],
            }],
            ..Default::default()
        };
        let bytes = request(8, 2, 42).unwrap();
        assert!(w.receive(&bytes).unwrap());
        assert!(w.items.is_empty());
        assert_eq!(w.raw.len(), 40);
        let mut short = bytes[..16].to_vec();
        short[0] = 16;
        assert!(w.receive(&short).unwrap());
        let mut bad = bytes[..20].to_vec();
        bad[0] = 20;
        assert!(w.receive(&bad).is_err());
    }
    #[test]
    fn request_uses_native_allocation_and_storage_type() {
        let b = request(8, 1, 42).unwrap();
        assert_eq!(b.len(), 40);
        assert_eq!(&b[8..16], &[1, 10, 0, 0, 42, 0, 0, 0]);
        assert!(request(0, 0, 0).is_err());
        assert!(request(8, 0, 42).is_err());
        assert!(request(8, 3, 42).is_err());
    }
    #[test]
    fn lists_are_atomic_and_include_the_wire_header() {
        let mut b = vec![0; 40];
        b[..2].copy_from_slice(&40_u16.to_le_bytes());
        b[2..4].copy_from_slice(&1102_u16.to_le_bytes());
        b[4..8].copy_from_slice(&8_u32.to_le_bytes());
        b[12] = 1;
        b[16] = 42;
        b[20..24].copy_from_slice(&420239_u32.to_le_bytes());
        b[39] = 2;
        let mut w = Warehouse {
            npc: 8,
            ..Default::default()
        };
        assert!(w.receive(&b).unwrap());
        assert_eq!(w.items[0].raw.len(), 24);
        assert_eq!(w.items[0].color(), 2);
        let saved = w.raw.clone();
        b[12] = 2;
        assert!(w.receive(&b).is_err());
        assert_eq!(w.raw, saved);
        for end in 0..b.len() {
            assert!(w.receive(&b[..end]).is_err());
        }
    }
}
