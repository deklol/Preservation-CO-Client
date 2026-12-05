// Source: @digitalm1nd on x.com / _dek on Discord - Preservation Conquer project - https://discord.gg/CvKPXEHYRY
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponSlot {
    Main,
    Off,
}

/// Inventory slots select action families; visual sockets can differ. A bow
/// occupies the main slot but is held in the anatomical left hand.
#[must_use]
pub const fn weapon_socket(item: u32, slot: WeaponSlot) -> &'static str {
    match (item / 10000, (item / 1000) % 1000, slot) {
        (105, _, WeaponSlot::Off) => "v_r_weapon",
        (_, 500, WeaponSlot::Main) | (_, _, WeaponSlot::Off) => "v_l_weapon",
        _ => "v_r_weapon",
    }
}
#[must_use]
pub const fn resolve_weapon_action(right: Option<u32>, left: Option<u32>) -> u32 {
    match (
        match right {
            Some(value) if value != 0 => Some(value),
            _ => None,
        },
        match left {
            Some(value) if value != 0 => Some(value),
            _ => None,
        },
    ) {
        (Some(right), None) => right / 1_000,
        (None, Some(_)) => 741,
        (Some(right), Some(left)) if left / 100_000 == 9 => 700 + right / 10_000,
        (Some(right), Some(left)) if left / 100_000 == 4 => {
            600 + right % 100_000 / 10_000 * 10 + left % 100_000 / 10_000
        }
        (Some(right), Some(_)) if right / 1_000 == 500 => 500,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{WeaponSlot, resolve_weapon_action, weapon_socket};
    #[test]
    fn bow_keeps_main_slot_actions_while_using_the_left_visual_hand() {
        assert_eq!(resolve_weapon_action(Some(500_329), None), 500);
        assert_eq!(weapon_socket(500_329, WeaponSlot::Main), "v_l_weapon");
        assert_eq!(weapon_socket(421_339, WeaponSlot::Main), "v_r_weapon");
        assert_eq!(weapon_socket(410_339, WeaponSlot::Main), "v_r_weapon");
        assert_eq!(weapon_socket(410_339, WeaponSlot::Off), "v_l_weapon");
        assert_eq!(weapon_socket(900_109, WeaponSlot::Off), "v_l_weapon");
        assert_eq!(weapon_socket(1_050_000, WeaponSlot::Off), "v_r_weapon");
        assert_eq!(resolve_weapon_action(Some(500_329), Some(1_050_000)), 500);
    }

    #[test]
    fn exact_dual_weapon_families_are_stable() {
        assert_eq!(resolve_weapon_action(Some(410_339), None), 410);
        assert_eq!(resolve_weapon_action(Some(410_339), Some(900_000)), 741);
        assert_eq!(resolve_weapon_action(Some(410_339), Some(420_339)), 612);
        assert_eq!(resolve_weapon_action(Some(500_329), None), 500);
    }
}
