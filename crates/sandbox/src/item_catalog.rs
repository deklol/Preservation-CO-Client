//! Local display metadata; never decides whether a server transaction succeeds.
use crate::assets::{Assets, Result};
use image::RgbaImage;
use sandbox_data::ini::SectionCatalog;
use std::collections::HashMap;
pub struct TooltipLine {
    pub text: String,
    pub color: [u8; 3],
}

pub struct Item {
    pub name: String,
    pub level: u32,
    pub price: u32,
    pub cp_price: u32,
    amount: [u16; 2],
    sockets: [u8; 2],
    plus: u8,
    pub description: String,
    requirements: [u32; 4],
    handling: [u32; 2],
    recovery: [u32; 2],
    flags: u32,
    combat: [u64; 5],
}
pub struct Shop {
    pub currency: u32,
    pub items: Vec<u32>,
}
pub struct Catalog {
    professions: HashMap<u32, String>,
    floor_paths: HashMap<u32, String>,
    additions: HashMap<(u32, u8), [u64; 4]>,
    pub items: HashMap<u32, Item>,
    pub shops: HashMap<u32, Shop>,
    paths: HashMap<u32, String>,
    pub icons: HashMap<u32, RgbaImage>,
}
impl Catalog {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let profession_bytes = assets.read("ini/ProfessionalName.ini")?;
        if profession_bytes.len() > 64 * 1024 {
            return Err("Profession names exceed limit".into());
        }
        let professions = std::str::from_utf8(&profession_bytes)?
            .lines()
            .filter_map(|line| {
                let (id, name) = line.trim().split_once(',')?;
                Some((id.parse().ok()?, name.trim().to_owned()))
            })
            .collect();
        let mut bytes = assets.read("ini/itemtype.dat")?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("Item display table exceeds limit".into());
        }
        sandbox_data::dat::decrypt(&mut bytes, 0);
        if !bytes.starts_with(b"Amount=") {
            return Err("Unrecognized item display table".into());
        }
        let mut items = HashMap::new();
        for line in bytes.split(|b| *b == b'\n').skip(1) {
            let f: Vec<_> = line
                .split(u8::is_ascii_whitespace)
                .filter(|f| !f.is_empty())
                .collect();
            if f.is_empty() {
                continue;
            }
            if f.len() < 38 {
                return Err("Truncated item display metadata".into());
            }
            let number = |i: usize| -> Result<u32> { Ok(std::str::from_utf8(f[i])?.parse()?) };
            items.insert(
                number(0)?,
                Item {
                    name: sandbox_net::packet::text(f[1])?,
                    level: number(4)?,
                    price: number(12)?,
                    cp_price: number(36)?,
                    amount: [number(21)?.try_into()?, number(22)?.try_into()?],
                    sockets: [number(24)?.try_into()?, number(25)?.try_into()?],
                    plus: number(28)?.try_into()?,
                    requirements: [number(2)?, number(3)?, number(6)?, number(7)?],
                    handling: [number(32)?, number(17)?],
                    recovery: [number(19)?, number(20)?],
                    flags: number(10)?,
                    combat: [
                        u64::from(number(15)?),
                        u64::from(number(14)?),
                        u64::from(number(16)?),
                        u64::from(number(29)?),
                        u64::from(number(30)?),
                    ],
                    description: sandbox_net::packet::text(f[f.len() - 1])?.replace('~', " "),
                },
            );
        }
        let ini = SectionCatalog::parse(&assets.read("ani/ItemMinIcon.Ani")?);
        let mut paths: HashMap<u32, String> = ini
            .sections()
            .iter()
            .filter_map(|s| {
                Some((
                    s.name.strip_prefix("Item")?.parse().ok()?,
                    s.first("Frame0")?.to_owned(),
                ))
            })
            .collect();
        let floor = SectionCatalog::parse(&assets.read("ani/MapItemIcon.Ani")?);
        let mut floor_paths: HashMap<u32, String> = floor
            .sections()
            .iter()
            .filter_map(|s| Some((s.name.parse().ok()?, s.first("Frame0")?.to_owned())))
            .collect();
        // The supplied native server has this scroll, absent from the English
        // installation's table. Its original server ANI binds it to 1060100.
        // Use the English corpus's registered 1060100 art, not Default.dds.
        // These are display-only compatibility records; no item is granted.
        items.entry(1060039).or_insert_with(|| Item {
            name: "VoidTeleportScroll".into(),
            level: 0,
            price: 0,
            cp_price: 0,
            amount: [0; 2],
            sockets: [0; 2],
            plus: 0,
            description: "Teleports to the Serpent hunting area bridge (535,558).".into(),
            requirements: [0; 4],
            handling: [0; 2],
            recovery: [0; 2],
            flags: 0,
            combat: [0; 5],
        });
        for map in [&mut paths, &mut floor_paths] {
            if let Some(path) = map.get(&1060100).cloned() {
                map.entry(1060039).or_insert(path);
            }
        }
        // Two broken stock floor registrations. Keep corrections outside the
        // frozen source files; the inventory art for BlueCrane is intact.
        if assets.image("data/MapItemIcon/410285.dds").is_ok() {
            floor_paths.insert(410318, "data/MapItemIcon/410285.dds".into());
        }
        if let Some(path) = paths.get(&723466)
            && assets.image(path).is_ok()
        {
            floor_paths.insert(723466, path.clone());
        }
        // Server-only CP cards: verified native SQL names/requirements. Their
        // art is absent from both supplied ANI catalogs and client archives;
        // never substitute an unrelated item while claiming native parity.
        for (id, name) in [(2100096, "LargeCPCard"), (2100097, "SmallCPCard")] {
            items.entry(id).or_insert_with(|| Item {
                name: name.into(),
                level: 0,
                price: 0,
                cp_price: 0,
                amount: [1, 1],
                sockets: [0; 2],
                plus: 0,
                description: "CP card supplied by the server.".into(),
                requirements: [0; 4],
                handling: [0; 2],
                recovery: [0; 2],
                flags: 0,
                combat: [0; 5],
            });
        }
        let ini = SectionCatalog::parse(&assets.read("ini/Shop.dat")?);
        let count: usize = ini
            .section("Header")
            .and_then(|s| s.first("Amount"))
            .ok_or("Missing shop count")?
            .parse()?;
        if count > 1024 {
            return Err("Excessive shops".into());
        }
        let mut shops = HashMap::new();
        for i in 0..count {
            let s = ini.section(&format!("Shop{i}")).ok_or("Missing shop")?;
            let n: usize = s
                .first("ItemAmount")
                .ok_or("Missing shop item count")?
                .parse()?;
            if n > 512 {
                return Err("Excessive shop offers".into());
            }
            let ids = (0..n)
                .map(|j| -> Result<u32> {
                    Ok(s.first(&format!("Item{j}"))
                        .ok_or("Missing shop offer")?
                        .parse()?)
                })
                .collect::<Result<Vec<_>>>()?;
            shops.insert(
                s.first("ID").ok_or("Missing shop ID")?.parse()?,
                Shop {
                    currency: s.first("MoneyType").unwrap_or("0").parse()?,
                    items: ids,
                },
            );
        }
        let mut additions = HashMap::new();
        let addition_bytes = assets.read("ini/ItemAdd.ini")?;
        if addition_bytes.len() > 4 * 1024 * 1024 {
            return Err("Item upgrade stats exceed limit".into());
        }
        for line in std::str::from_utf8(&addition_bytes)?
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() != 10 {
                return Err("Invalid item upgrade stats".into());
            }
            additions.insert(
                (fields[0].parse()?, fields[1].parse()?),
                [
                    fields[3].parse()?,
                    fields[5].parse()?,
                    fields[6].parse()?,
                    fields[7].parse()?,
                ],
            );
        }
        if additions.values().flatten().any(|v| *v > u32::MAX as u64) {
            return Err("Item upgrade stat exceeds native field domain".into());
        }
        Ok(Self {
            professions,
            floor_paths,
            additions,
            items,
            shops,
            paths,
            icons: HashMap::new(),
        })
    }
    pub fn floor_path(&self, kind: u32, color: u16) -> String {
        let colored = if (1..=9).contains(&color) && matches!(kind/1000,111..=119|130..=139) {
            u32::from(color) * 1_000_000 + kind
        } else {
            kind
        };
        self.floor_paths
            .get(&colored)
            .or_else(|| {
                matches!(kind/1000,111..=119|130..=139)
                    .then_some(kind)
                    .and_then(|kind| kind.checked_add(3_000_000))
                    .and_then(|key| self.floor_paths.get(&key))
            })
            .or_else(|| self.floor_paths.get(&kind))
            .cloned()
            .unwrap_or_else(|| "data/MapItemIcon/Default.dds".into())
    }
    pub fn combat(&self, status: &sandbox_net::state::Snapshot) -> Option<[String; 4]> {
        // Native 0x44e0b2 and 0x4a7f7f/0x4a7fcf/0x4a801f.
        // These are display estimates. Damage remains the server's decision.
        let strength = *status.attributes.get(&16)?;
        if strength > u16::MAX as u64 {
            return None;
        }
        let mut stats = [strength, strength, 0, 0, 0];
        let mut dragon = 0;
        let mut phoenix = 0;
        for item in status.items.iter().filter(|i| (1..=9).contains(&i.slot)) {
            if u16::from_le_bytes([item.raw[12], item.raw[13]]) == 0 {
                continue;
            }
            let base = &self.items.get(&item.kind)?.combat;
            for i in 0..5 {
                stats[i] += if item.slot == 5 && i < 2 {
                    base[i] / 2
                } else {
                    base[i]
                };
            }
            if item.slot == 9 || item.slot == 7 {
                continue;
            }
            let plus = item.raw[28];
            if plus > 12 {
                return None;
            }
            if plus > 0 {
                let key = upgrade_key(item.kind);
                let addition = self.additions.get(&(key, plus))?;
                stats[0] += addition[0];
                stats[1] += addition[0];
                stats[2] += addition[1];
                stats[3] += addition[2];
                stats[4] += addition[3];
            }
            for gem in [item.raw[24], item.raw[25]] {
                match gem {
                    1..=3 => phoenix += u64::from(gem) * 5,
                    11..=13 => dragon += u64::from(gem - 10) * 5,
                    _ => {}
                }
            }
        }
        Some([
            format!(
                "{}-{}",
                stats[0] * (100 + dragon) / 100,
                stats[1] * (100 + dragon) / 100
            ),
            stats[2].to_string(),
            (stats[3] * (100 + phoenix) / 100).to_string(),
            stats[4].to_string(),
        ])
    }
    pub fn icon_key(&self, kind: u32, color: u16) -> u32 {
        if matches!(kind/1000,111..=119|130..=139) {
            let colored =
                u32::from(if (1..=9).contains(&color) { color } else { 3 }) * 1_000_000 + kind;
            if self.paths.contains_key(&colored) {
                return colored;
            }
            let normal = 3_000_000 + kind;
            if self.paths.contains_key(&normal) {
                return normal;
            }
        }
        kind
    }
    pub fn prepare(&mut self, assets: &mut Assets, ids: impl IntoIterator<Item = u32>) {
        self.prepare_colored(assets, ids.into_iter().map(|id| (id, 3)));
    }
    pub fn prepare_colored(
        &mut self,
        assets: &mut Assets,
        ids: impl IntoIterator<Item = (u32, u16)>,
    ) {
        for (kind, color) in ids {
            let id = self.icon_key(kind, color);
            if self.icons.contains_key(&id) {
                continue;
            }
            let path = self
                .paths
                .get(&id)
                .map(String::as_str)
                .unwrap_or("data/ItemMinIcon/Default.dds");
            if let Ok(image) = assets.image(path) {
                self.icons.insert(id, image);
            }
        }
    }
    pub fn offer_tooltip(&self, kind: u32, currency: u32) -> Vec<TooltipLine> {
        let Some(meta) = self.items.get(&kind) else {
            return vec![TooltipLine {
                text: self.name(kind),
                color: [255, 210, 60],
            }];
        };
        // Display metadata only. This record never enters inventory or transport.
        let mut raw = [0_u8; 44];
        raw[..2].copy_from_slice(&44_u16.to_le_bytes());
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[8..12].copy_from_slice(&kind.to_le_bytes());
        raw[12..14].copy_from_slice(&meta.amount[0].to_le_bytes());
        raw[14..16].copy_from_slice(&meta.amount[1].to_le_bytes());
        raw[24..26].copy_from_slice(&meta.sockets);
        raw[28] = meta.plus;
        let Ok(item) = sandbox_net::packet::ItemInfo::decode(&raw) else {
            return Vec::new();
        };
        let mut lines = self.tooltip(&item);
        if slot(kind) == 0 {
            lines.insert(
                1,
                TooltipLine {
                    text: format!("Dura.: {}/{}", meta.amount[0] / 100, meta.amount[1] / 100),
                    color: [240, 240, 240],
                },
            );
        }
        let at = lines
            .iter()
            .position(|l| l.text == meta.description)
            .unwrap_or(lines.len());
        lines.insert(
            at,
            TooltipLine {
                text: format!(
                    "Price: {} {}",
                    crate::currency::text(if currency == 1 {
                        meta.cp_price
                    } else {
                        meta.price
                    }),
                    if currency == 1 { "CPs" } else { "silver" }
                ),
                color: [255, 255, 0],
            },
        );
        lines
    }
    pub fn sell_price(&self, item: &sandbox_net::packet::ItemInfo) -> Option<u64> {
        let price = self.items.get(&item.kind)?.price;
        let current = u64::from(u16::from_le_bytes([item.raw[12], item.raw[13]]));
        let maximum = u64::from(u16::from_le_bytes([item.raw[14], item.raw[15]]));
        // Native 0x4b2948: price scaled by current/maximum durability, then /3.
        Some(
            (u64::from(price) * current)
                .checked_div(maximum)
                .unwrap_or(0)
                / 3,
        )
    }
    pub fn name(&self, id: u32) -> String {
        self.items
            .get(&id)
            .map(|i| i.name.clone())
            .unwrap_or_else(|| format!("Item {id}"))
    }
    pub fn display_report(&self, items: &[sandbox_net::packet::ItemInfo]) -> serde_json::Value {
        serde_json::json!(
            items
                .iter()
                .map(|item| {
                    let icon = self.icon_key(item.kind, item.color);
                    serde_json::json!({"kind":item.kind,"name":self.name(item.kind),
                "knownMetadata":self.items.contains_key(&item.kind),
                "iconPath":self.paths.get(&icon),"iconDecoded":self.icons.contains_key(&icon),
                "defaultInventoryIcon":!self.paths.contains_key(&icon),
                "defaultFloorIcon":self.floor_path(item.kind,item.color).ends_with("Default.dds"),
                "floorPath":self.floor_path(item.kind,item.color),
                "requiredClass":self.items.get(&item.kind).and_then(|meta|self.professions.get(&meta.requirements[0]))})
                })
                .collect::<Vec<_>>()
        )
    }
    pub fn recovery(&self, kind: u32) -> [u32; 2] {
        self.items.get(&kind).map_or([0; 2], |m| m.recovery)
    }
    pub fn confirm_drop(&self, item: &sandbox_net::packet::ItemInfo) -> bool {
        let Some(meta) = self.items.get(&item.kind) else {
            return true;
        };
        // Native ordinary drops are immediate; rare/special items are confirmed.
        // Keep unclassified metadata/status profiles conservative.
        if meta.flags != 0 || item.raw[24..=30].iter().any(|v| *v != 0) {
            return true;
        }
        if item.kind < 700_000 && item.kind % 10 < 7 {
            return false;
        }
        if (1_000_000..1_001_000).contains(&item.kind) && meta.recovery.iter().any(|v| *v > 0) {
            return false;
        }
        true
    }
    pub fn tooltip(&self, item: &sandbox_net::packet::ItemInfo) -> Vec<TooltipLine> {
        let mut lines = Vec::new();
        let white = [240, 240, 240];
        let green = [80, 255, 120];
        let purple = [210, 30, 255];
        let gold = [255, 210, 60];
        let mut push = |text: String, color| lines.push(TooltipLine { text, color });
        let equipment = slot(item.kind) > 0;
        let quality = if equipment {
            match item.kind % 10 {
                9 => "Super ",
                8 => "Elite ",
                7 => "Unique ",
                6 => "Refined ",
                _ => "",
            }
        } else {
            ""
        };
        let plus = item.raw[28];
        let upgrade = if plus > 0 {
            format!("(+{plus})")
        } else {
            String::new()
        };
        push(format!("{quality}{}{upgrade}", self.name(item.kind)), gold);
        if let Some(meta) = self.items.get(&item.kind) {
            if meta.requirements[0] > 0 {
                let class = self
                    .professions
                    .get(&meta.requirements[0])
                    .map_or("Unknown", String::as_str);
                push(format!("Class: {class}"), white);
            }
            if meta.requirements[1] > 0 && equipment {
                push(
                    format!("Weapon Skill: Level {}", meta.requirements[1]),
                    white,
                );
            }
            if meta.level > 0 {
                push(format!("Level: {}", meta.level), white);
            }
            for (label, value) in [
                ("Strength", meta.requirements[2]),
                ("Agility", meta.requirements[3]),
            ] {
                if value > 0 {
                    push(format!("{label}: {value}"), white);
                }
            }
            if equipment {
                if meta.combat[1] > 0 {
                    push(
                        format!("Attack: {}-{}", meta.combat[0], meta.combat[1]),
                        white,
                    );
                }
                if meta.combat[2] > 0 {
                    push(format!("Defense: +{}", meta.combat[2]), white);
                }
                if meta.combat[3] > 0 {
                    push(format!("Magic Attack: +{}", meta.combat[3]), white);
                }
                if meta.combat[4] > 0 {
                    push(format!("Magic Defense: +{}%", meta.combat[4]), white);
                }
                if meta.handling[1] > 0 {
                    push(format!("Agility: +{}", meta.handling[1]), white);
                }
            }
        }
        let sockets = [item.raw[24], item.raw[25]];
        let count = sockets.iter().filter(|g| **g != 0).count();
        if count > 0 {
            push(format!("Socket {count} gem(s)"), white);
        }
        for (i, gem) in sockets.into_iter().enumerate().filter(|(_, g)| *g != 0) {
            push(format!("Socket Gem {}: {}", i + 1, gem_name(gem)), green);
            let strength = match gem % 10 {
                1 => 5,
                2 => 10,
                3 => 15,
                _ => 0,
            };
            if strength > 0 {
                if gem / 10 == 0 {
                    push(format!("Magic Atk +{strength}%"), green);
                } else if gem / 10 == 1 {
                    push(format!("Attack +{strength}%"), green);
                }
            }
        }
        if equipment {
            if let Some(meta) = self.items.get(&item.kind)
                && meta.handling[0] > 0
            {
                // Native 0x471ae4..0x471aea divides 100000 by the interval.
                push(
                    format!("Attack Rate: {}", 100_000 / meta.handling[0]),
                    white,
                );
            }
            push(
                format!(
                    "Dura.: {}/{}",
                    u16::from_le_bytes([item.raw[12], item.raw[13]]) / 100,
                    u16::from_le_bytes([item.raw[14], item.raw[15]]) / 100
                ),
                white,
            );
            if plus > 0
                && let Some(add) = self.additions.get(&(upgrade_key(item.kind), plus))
            {
                for (label, value) in [
                    ("Attack", add[0]),
                    ("Defense", add[1]),
                    ("Magic Attack", add[2]),
                    ("Magic Defense", add[3]),
                ] {
                    if value > 0 {
                        push(format!("{label}: +{value}"), purple);
                    }
                }
            }
            if item.raw[29] > 0 {
                push(format!("Damage: -{}%", item.raw[29]), [255, 150, 40]);
            }
            if item.raw[30] > 0 {
                push(format!("Enchanted HP: {}", item.raw[30]), gold);
            }
        } else if let Some(meta) = self.items.get(&item.kind) {
            for (label, value) in [("Life", meta.recovery[0]), ("Mana", meta.recovery[1])] {
                if value > 0 {
                    push(format!("{label}: +{value}"), white);
                }
            }
        }
        if let Some(meta) = self.items.get(&item.kind)
            && !meta.description.trim().is_empty()
            && !meta.description.eq_ignore_ascii_case("none")
        {
            push(meta.description.clone(), white);
        }
        lines
    }
}
fn gem_name(gem: u8) -> String {
    if gem == 0 {
        return "None".into();
    }
    if gem == 255 {
        return "Empty".into();
    }
    let family = match gem / 10 {
        0 => "Phoenix",
        1 => "Dragon",
        2 => "Fury",
        3 => "Rainbow",
        4 => "Kylin",
        5 => "Violet",
        6 => "Moon",
        7 => "Tortoise",
        _ => return format!("Gem {gem}"),
    };
    let quality = match gem % 10 {
        1 => "Normal",
        2 => "Refined",
        3 => "Super",
        _ => return format!("Gem {gem}"),
    };
    format!("{quality} {family}")
}
fn upgrade_key(kind: u32) -> u32 {
    let key = match kind / 1000 {
        421 | 500 => kind,
        _ => match kind / 100000 {
            4 => 444000 + kind % 1000,
            5 => 555000 + kind % 1000,
            _ => kind,
        },
    };
    key / 10 * 10
}

/// Slot inference is an offered UI action; the server still validates all requirements.
pub fn slot(kind: u32) -> u32 {
    match kind / 1000 {
        111..=119 | 123 | 141..=149 => 1,
        120 | 121 => 2,
        130..=139 => 3,
        150..=152 => 6,
        160 => 8,
        181..=199 => 9,
        900 => 5,
        400..=699 => 4,
        2100 => 7,
        _ if kind / 10000 == 105 => 5,
        _ => 0,
    }
}
pub fn offhand_visible(profession: u8, items: &[sandbox_net::packet::ItemInfo]) -> bool {
    if items.iter().any(|i| i.slot == 5) {
        return true;
    }
    matches!(profession,11..=15|21..=25|40..=45)
}
pub fn equip_slot(
    kind: u32,
    profession: u8,
    items: &[sandbox_net::packet::ItemInfo],
    requested: Option<u8>,
) -> Result<u32> {
    let normal = slot(kind);
    let can_offhand = match profession {
        11..=15 => (400..=499).contains(&(kind / 1000)) && kind / 1000 != 421,
        21..=25 => kind / 1000 == 900,
        40..=45 => kind / 10000 == 105,
        _ => false,
    };
    if let Some(target) = requested {
        if u32::from(target) == normal || (target == 5 && can_offhand) {
            return Ok(u32::from(target));
        }
        return Err("This item does not fit that equipment slot".into());
    }
    let _ = items;
    Ok(normal)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_drops_are_immediate_but_upgraded_unknown_and_special_profiles_confirm() {
        let meta = Item {
            name: "Synthetic".into(),
            level: 1,
            price: 100000,
            cp_price: 0,
            amount: [0; 2],
            sockets: [0; 2],
            plus: 0,
            description: String::new(),
            requirements: [0; 4],
            handling: [0; 2],
            recovery: [100, 0],
            flags: 0,
            combat: [0; 5],
        };
        let c = Catalog {
            professions: HashMap::new(),
            floor_paths: HashMap::new(),
            additions: HashMap::new(),
            items: HashMap::from([(1000000, meta)]),
            shops: HashMap::new(),
            paths: HashMap::new(),
            icons: HashMap::new(),
        };
        let mut raw = [0_u8; 44];
        raw[0] = 44;
        raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
        raw[4] = 1;
        raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
        raw[16] = 1;
        let ordinary = sandbox_net::packet::ItemInfo::decode(&raw).unwrap();
        assert!(!c.confirm_drop(&ordinary));
        assert_eq!(c.sell_price(&ordinary), Some(0));
        raw[12..14].copy_from_slice(&70_u16.to_le_bytes());
        raw[14..16].copy_from_slice(&70_u16.to_le_bytes());
        assert_eq!(
            c.sell_price(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap()),
            Some(33333)
        );
        raw[12..14].copy_from_slice(&35_u16.to_le_bytes());
        assert_eq!(
            c.sell_price(&sandbox_net::packet::ItemInfo::decode(&raw).unwrap()),
            Some(16666)
        );
        raw[28] = 1;
        let upgraded = sandbox_net::packet::ItemInfo::decode(&raw).unwrap();
        assert!(c.confirm_drop(&upgraded));
        raw[8..12].copy_from_slice(&721080_u32.to_le_bytes());
        let unknown = sandbox_net::packet::ItemInfo::decode(&raw).unwrap();
        assert!(c.confirm_drop(&unknown));
    }
    #[test]
    fn native_offhand_professions_and_explicit_drop_slots_do_not_change_default_use() {
        for prof in [11, 15, 21, 25, 40, 45] {
            assert!(offhand_visible(prof, &[]));
        }
        for prof in [10, 20, 100, 135] {
            assert!(!offhand_visible(prof, &[]));
        }
        assert_eq!(equip_slot(420339, 15, &[], None).unwrap(), 4);
        assert_eq!(equip_slot(1000000, 15, &[], None).unwrap(), 0);
        assert_eq!(equip_slot(1050000, 40, &[], None).unwrap(), 5);
        assert_eq!(equip_slot(480339, 15, &[], Some(5)).unwrap(), 5);
        assert!(equip_slot(130109, 15, &[], Some(4)).is_err());
        assert!(equip_slot(480339, 100, &[], Some(5)).is_err());
    }
    #[test]
    fn dyed_armor_icons_use_native_color_prefixes_and_normal_hat_fallback() {
        let c = Catalog {
            professions: HashMap::new(),
            floor_paths: HashMap::new(),
            additions: HashMap::new(),
            items: HashMap::new(),
            shops: HashMap::new(),
            icons: HashMap::new(),
            paths: HashMap::from([
                (2130109, "black".into()),
                (3130109, "normal".into()),
                (3118109, "hat".into()),
                (480339, "club".into()),
            ]),
        };
        assert_eq!(c.icon_key(130109, 2), 2130109);
        assert_eq!(c.icon_key(130109, 3), 3130109);
        assert_eq!(c.icon_key(130109, 255), 3130109);
        assert_eq!(c.icon_key(118109, 2), 3118109);
        assert_eq!(c.icon_key(480339, 2), 480339);
        assert_eq!(c.icon_key(u32::MAX, 2), u32::MAX);
        assert!(c.floor_path(u32::MAX, 3).ends_with("Default.dds"));
    }
    #[test]
    fn upgrade_families_keep_bows_backswords_and_authored_level_digits() {
        assert_eq!(upgrade_key(480239), 444230);
        assert_eq!(upgrade_key(420239), 444230);
        assert_eq!(upgrade_key(500339), 500330);
        assert_eq!(upgrade_key(421239), 421230);
        assert_eq!(upgrade_key(510339), 555330);
        assert_eq!(upgrade_key(130109), 130100);
    }
    #[test]
    fn combat_display_halves_base_offhand_before_full_upgrade_and_gem_bonuses() {
        let meta = |combat| Item {
            name: "Synthetic".into(),
            level: 1,
            price: 0,
            description: String::new(),
            cp_price: 0,
            amount: [0; 2],
            sockets: [0; 2],
            plus: 0,
            requirements: [0; 4],
            handling: [0; 2],
            recovery: [0; 2],
            flags: 0,
            combat,
        };
        let catalog = Catalog {
            professions: HashMap::new(),
            floor_paths: HashMap::new(),
            items: HashMap::from([
                (111003, meta([0, 0, 10, 20, 30])),
                (410005, meta([100, 200, 0, 0, 0])),
                (480005, meta([80, 160, 0, 0, 0])),
            ]),
            additions: HashMap::from([((444000, 3), [10, 20, 30, 40])]),
            shops: HashMap::new(),
            paths: HashMap::new(),
            icons: HashMap::new(),
        };
        let mut state = sandbox_net::state::State::default();
        let mut raw = vec![0; 75];
        raw[50..52].copy_from_slice(&10_u16.to_le_bytes());
        state
            .initialize(sandbox_net::packet::UserInfo {
                identity: 1,
                name: "Synthetic".into(),
                mate: String::new(),
                lookface: 1003,
                level: 130,
                profession: 15,
                hair: 0,
                health: 100,
                raw,
            })
            .unwrap();
        for (id, kind, slot, plus, gems) in [
            (1, 111003_u32, 1, 0, [0, 0]),
            (2, 410005, 4, 3, [13, 3]),
            (3, 480005, 5, 0, [0, 0]),
        ] {
            let mut b = [0; 44];
            b[0] = 44;
            b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
            b[4] = id;
            b[8..12].copy_from_slice(&kind.to_le_bytes());
            b[12] = 1;
            b[16] = 1;
            b[18] = slot;
            b[28] = plus;
            b[24] = gems[0];
            b[25] = gems[1];
            state
                .item(sandbox_net::packet::ItemInfo::decode(&b).unwrap())
                .unwrap();
        }
        assert_eq!(
            catalog.combat(&state.snapshot().unwrap()),
            Some(["184-345".into(), "30".into(), "57".into(), "70".into()])
        );
    }
}
