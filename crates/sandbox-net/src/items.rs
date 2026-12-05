//! Native 5065 item transactions (1009). These requests never mutate local items.
use crate::{Result, packet};
/// Native Shopping Mall catalog, opened without contacting a world NPC.
pub const MALL_ID: u32 = 2888;
/// Original 0x4bbf7d writes the purchase count at wire offset 20.
pub fn buy(shop: u32, item: u32, quantity: u32) -> Result<Vec<u8>> {
    if !(1..=40).contains(&quantity) {
        return Err("Invalid purchase quantity".into());
    }
    let mut bytes = Action {
        identity: shop,
        parameter: item,
        kind: 1,
        timestamp: 0,
    }
    .encode();
    bytes[20..24].copy_from_slice(&quantity.to_le_bytes());
    Ok(bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub identity: u32,
    pub parameter: u32,
    pub kind: u16,
    pub timestamp: u32,
}
/// MsgItem's coordinate overload writes Y at 8 and X at 10 (client 0x4bbff1).
/// MsgAction jump/portal coordinate packing is a different wire context.
pub fn drop_position(x: u16, y: u16) -> u32 {
    u32::from(y) | (u32::from(x) << 16)
}
pub fn repair(item: &packet::ItemInfo) -> Result<Vec<u8>> {
    let current = packet::word(&item.raw, 12)?;
    let maximum = packet::word(&item.raw, 14)?;
    if item.slot != 0
        || maximum == 0
        || current >= maximum
        || !(100_000..1_000_000).contains(&item.kind)
    {
        return Err("Select damaged equipment in your inventory".into());
    }
    Ok(Action {
        identity: item.identity,
        parameter: 0,
        kind: 14,
        timestamp: 0,
    }
    .encode())
}
pub fn check_unequip(item: &packet::ItemInfo, owned: &[packet::ItemInfo]) -> Result<()> {
    if owned.iter().filter(|i| i.slot == 0).count() >= 40 {
        return Err("Your inventory is full".into());
    }
    if item.slot == 4 && owned.iter().any(|i| i.slot == 5) {
        return Err("Unequip the off-hand weapon or arrows first".into());
    }
    Ok(())
}
/// Original 0x4b0c40 searches the surrounding nine cells, checking walkability,
/// existing floor items and actors. The caller supplies those world predicates.
pub fn drop_tile(origin: [u16; 2], mut legal: impl FnMut([u16; 2]) -> bool) -> Option<[u16; 2]> {
    for [dx, dy] in [
        [0, 0],
        [1, 1],
        [-1, -1],
        [0, 1],
        [1, 0],
        [1, -1],
        [-1, 1],
        [-1, 0],
        [0, -1],
    ] {
        let x = i32::from(origin[0]) + dx;
        let y = i32::from(origin[1]) + dy;
        if let Ok(x) = u16::try_from(x)
            && let Ok(y) = u16::try_from(y)
            && legal([x, y])
        {
            return Some([x, y]);
        }
    }
    None
}
/// Choose among legal cells in the owner's requested 3x3 drop neighborhood.
/// The caller supplies a fresh presentation seed; the server validates the request.
pub fn drop_tile_random(
    origin: [u16; 2],
    seed: u64,
    mut legal: impl FnMut([u16; 2]) -> bool,
) -> Option<[u16; 2]> {
    let mut cells = Vec::with_capacity(9);
    for dx in -1..=1 {
        for dy in -1..=1 {
            if let (Ok(x), Ok(y)) = (
                u16::try_from(i32::from(origin[0]) + dx),
                u16::try_from(i32::from(origin[1]) + dy),
            ) && legal([x, y])
            {
                cells.push([x, y]);
            }
        }
    }
    if cells.is_empty() {
        None
    } else {
        Some(cells[(seed % cells.len() as u64) as usize])
    }
}
impl Action {
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = vec![0; 24];
        bytes[..2].copy_from_slice(&24_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1009_u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.identity.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.parameter.to_le_bytes());
        bytes[12..14].copy_from_slice(&self.kind.to_le_bytes());
        bytes[16..20].copy_from_slice(&self.timestamp.to_le_bytes());
        bytes
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        packet::sized(bytes, 1009, 24)?;
        if bytes.len() != 24 {
            return Err("Non-native item action size".into());
        }
        Ok(Self {
            identity: packet::dword(bytes, 4)?,
            parameter: packet::dword(bytes, 8)?,
            kind: packet::word(bytes, 12)?,
            timestamp: packet::dword(bytes, 16)?,
        })
    }
}

/// Native client 0x4de33b: Strength, Agility, Vitality, Spirit at wire 4..8.
pub fn allocate(points: [u8; 4], available: u64) -> Result<Vec<u8>> {
    let total: u64 = points.iter().map(|p| u64::from(*p)).sum();
    if total == 0 || total > available {
        return Err("Not enough unallocated attribute points".into());
    }
    let mut bytes = vec![8, 0, 0, 4];
    bytes.extend_from_slice(&points);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bulk_buy_uses_one_native_packet_with_a_bounded_quantity() {
        let b = buy(MALL_ID, 181345, 14).unwrap();
        assert_eq!(b.len(), 24);
        assert_eq!(&b[20..24], &14_u32.to_le_bytes());
        let a = Action::decode(&b).unwrap();
        assert_eq!((a.identity, a.parameter, a.kind), (MALL_ID, 181345, 1));
        assert!(buy(MALL_ID, 181345, 0).is_err());
        assert!(buy(MALL_ID, 181345, 41).is_err());
    }
    #[test]
    fn repair_uses_owned_damaged_bag_equipment_without_a_client_price() {
        let mut raw = [0; 44];
        raw[0] = 44;
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[4..8].copy_from_slice(&1234_u32.to_le_bytes());
        raw[8..12].copy_from_slice(&420239_u32.to_le_bytes());
        raw[12..14].copy_from_slice(&50_u16.to_le_bytes());
        raw[14..16].copy_from_slice(&100_u16.to_le_bytes());
        let mut item = packet::ItemInfo::decode(&raw).unwrap();
        let action = Action::decode(&repair(&item).unwrap()).unwrap();
        assert_eq!(
            (action.identity, action.kind, action.parameter),
            (1234, 14, 0)
        );
        item.slot = 4;
        assert!(repair(&item).is_err());
        item.slot = 0;
        item.raw[12..14].copy_from_slice(&100_u16.to_le_bytes());
        assert!(repair(&item).is_err());
    }
    #[test]
    fn native_unequip_rejects_main_before_offhand_and_full_inventory() {
        let make = |id: u32, slot: u8| {
            let mut b = [0_u8; 44];
            b[0] = 44;
            b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
            b[4..8].copy_from_slice(&id.to_le_bytes());
            b[8..12].copy_from_slice(&420339_u32.to_le_bytes());
            b[16] = 1;
            b[18] = slot;
            packet::ItemInfo::decode(&b).unwrap()
        };
        let main = make(1, 4);
        let off = make(2, 5);
        assert!(check_unequip(&main, &[main.clone(), off.clone()]).is_err());
        assert!(check_unequip(&off, &[main.clone(), off.clone()]).is_ok());
        assert!(check_unequip(&main, std::slice::from_ref(&main)).is_ok());
        let full: Vec<_> = (10..50).map(|id| make(id, 0)).collect();
        assert!(check_unequip(&main, &full).is_err());
    }
    #[test]
    fn drop_coordinate_overload_is_y_then_x_on_the_wire() {
        let packet = Action {
            identity: 42,
            parameter: drop_position(465, 327),
            kind: 3,
            timestamp: 0,
        }
        .encode();
        assert_eq!(&packet[8..14], &[0x47, 0x01, 0xd1, 0x01, 3, 0]);
    }
    #[test]
    fn native_drop_search_never_wraps_map_edges_or_selects_blocked_cells() {
        assert_eq!(drop_tile([0, 0], |p| p == [0, 1]), Some([0, 1]));
        assert_eq!(drop_tile([465, 327], |p| p == [465, 328]), Some([465, 328]));
        assert_eq!(drop_tile([u16::MAX; 2], |_| false), None);
    }
    #[test]
    fn randomized_drop_covers_only_free_cells_of_the_nine_cell_neighborhood() {
        let mut selected = std::collections::BTreeSet::new();
        for seed in 0..9 {
            selected.insert(drop_tile_random([10, 10], seed, |_| true).unwrap());
        }
        assert_eq!(selected.len(), 9);
        assert!(selected.contains(&[10, 10]));
        assert!(
            selected
                .iter()
                .all(|p| p[0].abs_diff(10) <= 1 && p[1].abs_diff(10) <= 1)
        );
        assert_eq!(
            drop_tile_random([10, 10], 99, |p| p == [10, 10]),
            Some([10, 10])
        );
        assert_eq!(drop_tile_random([0, 0], 0, |p| p == [u16::MAX; 2]), None);
        assert_eq!(drop_tile_random([u16::MAX; 2], 0, |p| p == [0, 0]), None);
        assert_eq!(drop_tile_random([10, 10], 0, |_| false), None);
    }
    #[test]
    fn native_layout_includes_wire_header_and_rejects_truncation() {
        let action = Action {
            identity: 0x12345678,
            parameter: 5,
            kind: 4,
            timestamp: 99,
        };
        let bytes = action.encode();
        assert_eq!(&bytes[4..14], &[0x78, 0x56, 0x34, 0x12, 5, 0, 0, 0, 4, 0]);
        assert_eq!(Action::decode(&bytes).unwrap(), action);
        for end in 0..bytes.len() {
            assert!(Action::decode(&bytes[..end]).is_err());
        }
        let mut extended = bytes;
        extended.extend_from_slice(&[0; 4]);
        extended[0] = 28;
        assert!(Action::decode(&extended).is_err());
    }
    #[test]
    fn allocations_are_bounded_before_queueing_and_do_not_wrap() {
        assert_eq!(
            allocate([1, 2, 3, 4], 10).unwrap(),
            vec![8, 0, 0, 4, 1, 2, 3, 4]
        );
        assert!(allocate([0; 4], 30).is_err());
        assert!(allocate([255; 4], 30).is_err());
        assert!(allocate([1, 0, 0, 0], 0).is_err());
    }
}
