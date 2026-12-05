//! Native HUD, status and settings art. Shares one transform with pointer picking.
use crate::{
    assets::{Assets, Result},
    character::Character,
};
use image::RgbaImage;
use sandbox_data::ini::SectionCatalog;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Status,
    Settings,
    Equipment,
    Skills,
    Proficiencies,

    Shop(u32),
    Warehouse(u32),
    Shortcuts,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    SkillTray,
    TraySkill(u16),
    TrayPage(u8),
    SkillCategory(u8),
    Skills,
    Proficiencies,
    Proficiency(u32),
    SelectSkill(u16),
    SkillPage(bool),
    PurchaseAmount,
    PurchaseMore(u32),
    PurchaseConfirm,
    PurchaseCancel,
    Entry(Entry),
    ShopRepair,
    ShopHelp,
    Actions,
    CloseActions,
    Social(sandbox_net::social::Social),
    Hotbar(u8),
    Health,
    Mana,
    Experience,
    Xp,
    Stamina,
    CloseBattlePower,
    BattleHelp,
    BattlePower,
    Status,
    Settings,
    Close,
    CloseTop,
    RoleTab,
    Details,
    Base,
    Exit,
    Name,
    Counter,
    Music,
    Sound,
    Window800,
    Window1024,
    Fullscreen,
    FullscreenAlt,
    FullShadow,
    SimpleShadow,
    Help,
    Inventory,
    Equipment,
    Item(u32),
    Allocate(u8),
    Offer(u32),
    ShopPrevious,
    ShopNext,
    ConfirmDrop,
    CancelDrop,
    Stored(u32),
    BankAmount,
    DepositMoney,
    WithdrawMoney,
    ClearChat,
    Shortcuts,
    Binding(u8),
    ResetBindings,
    Unavailable(&'static str),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Help,
    Mall,
    Mentor,
    ItemLock,
}
impl Entry {
    const ALL: [Self; 4] = [Self::Help, Self::Mall, Self::Mentor, Self::ItemLock];
    fn artwork(self) -> &'static str {
        match self {
            Self::Help => "Button490",
            Self::Mall => "EmoneyShopON",
            Self::Mentor => "btn-dssy",
            Self::ItemLock => "EquipTie_TieLockBtn",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Help => "Help",
            Self::Mall => "Shopping Mall",
            Self::Mentor => "Mentor Reward",
            Self::ItemLock => "Item Lock",
        }
    }
    fn bounds(self) -> [f32; 4] {
        match self {
            Self::Help => [110., 663., 15., 32.],
            Self::Mall => [132., 653., 40., 40.],
            Self::Mentor => [165., 639., 53., 53.],
            Self::ItemLock => [223., 654., 53., 40.],
        }
    }
}
pub enum Command {
    CastSelf(u16),
    Purchase {
        revision: u64,
        npc: u32,
        item: u32,
        quantity: u32,
    },
    OpenMall,
    Repair {
        revision: u64,
        npc: u32,
        item: u32,
    },
    Social(sandbox_net::social::Social),
    None,
    Exit,
    Resize([u32; 2]),
    Fullscreen,
    Notice(String),
    Allocate {
        revision: u64,
        points: [u8; 4],
    },
    Item {
        revision: u64,
        identity: u32,
        kind: u16,
        parameter: u32,
    },
    Shop {
        revision: u64,
        npc: u32,
        item: u32,
        sell: bool,
    },
    Drop {
        revision: u64,
        identity: u32,
    },
    Warehouse {
        revision: u64,
        npc: u32,
        action: u8,
        item: u32,
    },
    Bank {
        npc: u32,
        amount: u32,
        withdraw: bool,
    },
    WalkRun,
}
pub struct Preferences {
    pub bindings: [u8; 5],
    pub music: f32,
    pub sound: f32,
    pub show_names: bool,
    pub counter: bool,
}
struct Allocation {
    expected: [u64; 5],
}
impl Allocation {
    fn acknowledged(&self, remaining: Option<u64>) -> bool {
        remaining.is_some_and(|points| points <= self.expected[4])
    }
    fn reserve(&mut self, points: [u8; 4]) {
        for (value, points) in self.expected[..4].iter_mut().zip(points) {
            *value = value.saturating_add(u64::from(points));
        }
        self.expected[4] =
            self.expected[4].saturating_sub(points.iter().map(|p| u64::from(*p)).sum());
    }
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            bindings: *b"ICEOR",
            music: 1.0,
            sound: 1.0,
            show_names: true,
            counter: true,
        }
    }
}
impl Preferences {
    fn validate(&mut self) {
        if self.bindings.iter().any(|b| !b.is_ascii_uppercase())
            || self
                .bindings
                .iter()
                .enumerate()
                .any(|(i, b)| self.bindings[..i].contains(b))
        {
            self.bindings = *b"ICEOR";
        }
        self.music = if self.music.is_finite() {
            self.music.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.sound = if self.sound.is_finite() {
            self.sound.clamp(0.0, 1.0)
        } else {
            1.0
        };
    }
}
pub struct View {
    xp_dismissed: bool,
    skills_open: bool,
    skill_category: u8,
    tray_pages: [usize; 3],
    pub selected_skill: Option<u16>,
    skill_page: usize,
    pub(crate) magic: Arc<sandbox_data::magic::Catalog>,
    pub(crate) status_effects: Arc<sandbox_data::status_effect::Catalog>,
    proficiency_names: HashMap<u32, String>,
    proficiency_exp: HashMap<u16, u32>,
    pub hotbar: crate::hotbar::Bar,
    activation: Option<(usize, std::time::Instant)>,
    actions_open: bool,
    bag: crate::inventory_slots::Slots,
    drag: Option<Drag>,
    cursor: [f32; 2],
    slot_key: String,
    slot_revision: u64,
    slot_frames: Vec<SlotFrames>,
    last_item_click: Option<(u32, std::time::Instant)>,
    experience: sandbox_data::experience::Table,
    portrait_key: String,
    portrait: Option<RgbaImage>,
    battle_power: bool,
    binding_edit: Option<usize>,
    allocation: Option<Allocation>,
    pub catalog: crate::item_catalog::Catalog,
    inventory: bool,
    selected_item: Option<(u32, u64)>,
    selected_offer: Option<u32>,
    selected_stored: Option<u32>,
    bank_amount: String,
    bank_focus: bool,
    chat_after: u64,
    shop_page: usize,
    repair: bool,
    drop_confirmation: Option<(u32, u64)>,
    purchase: Option<crate::purchase::Purchase>,

    vitals: crate::vitals::Catalog,
    width: u32,
    height: u32,
    art: HashMap<String, Vec<RgbaImage>>,
    cp_shop_width: u32,
    gui: SectionCatalog,
    font: Arc<fontdue::Font>,
    number_font: Arc<fontdue::Font>,
    professions: HashMap<u8, String>,
    pub panel: Option<Panel>,
    pub preferences: Preferences,
    prefs_path: PathBuf,
    pub status: Option<sandbox_net::state::Snapshot>,
    pub pressed: Option<Action>,
    hover: Option<Action>,
    details: bool,
    revision: u64,
    cache: Option<(u64, RgbaImage)>,
    underlay: Option<RgbaImage>,
    foreground: Option<RgbaImage>,
}
struct Drag {
    source: DragSource,
    origin: [f32; 2],
    active: bool,
    latched: bool,
}
#[derive(Clone)]
enum DragSource {
    Shortcut {
        from: Option<usize>,
        binding: crate::hotbar::Binding,
    },
    Owned(sandbox_net::packet::ItemInfo),
    Offer {
        npc: u32,
        kind: u32,
    },
    Stored {
        npc: u32,
        item: sandbox_net::warehouse::Item,
    },
}
impl DragSource {
    fn icon(&self) -> (u32, u16) {
        match self {
            Self::Shortcut { binding, .. } => match binding {
                crate::hotbar::Binding::Social(_) => (0, 0),
                crate::hotbar::Binding::Consumable(kind) => (*kind, 3),
            },
            Self::Owned(i) => (i.kind, i.color),
            Self::Offer { kind, .. } => (*kind, 3),
            Self::Stored { item, .. } => (item.kind, item.color()),
        }
    }
}
pub struct SlotFrames {
    pub rect: [f32; 4],
    pub frames: Vec<RgbaImage>,
}
pub struct GpuLayers<'a> {
    pub xp_bar: Option<([f32; 4], usize)>,
    pub image: &'a RgbaImage,
    pub foreground: Option<&'a RgbaImage>,
    pub revision: u64,
    pub equipment: Option<(&'a [SlotFrames], u64)>,
    pub item_use: (&'a [RgbaImage], Option<(usize, [f32; 4])>),
}
fn quality_effect(kind: u32, slot: u8) -> Option<&'static str> {
    // Native equipment binding 0x43efc6; slots 7/9 bypass the family filter.
    if !matches!(slot, 7 | 9) && (kind / 100_000 >= 10 || (700_000..=800_000).contains(&kind)) {
        return None;
    }
    match kind % 10 {
        9 => Some("FireLight"),
        8 => Some("RedLight"),
        7 => Some("BlueLight"),
        6 => Some("RoyalBlueLight"),
        _ => None,
    }
}
fn proficiency_marks(level: u16) -> Vec<(&'static str, [i64; 2])> {
    // Native setters/drawing 0x46636e / 0x4663bd. The stock profile ends at 20.
    if level == 20 {
        return vec![("Weaponlevel20", [38, 4])];
    }
    if level > 20 {
        return Vec::new();
    }
    let fives = i64::from(level / 5);
    let mut marks: Vec<_> = (0..fives).map(|i| ("Weaponlevel5", [i * 26, 4])).collect();
    for i in 0..i64::from(level % 5) {
        marks.push(("Weaponlevel1", [fives * 24 + i % 2 * 14, i / 2 * 16]));
    }
    marks
}
fn reference_rect(viewport: [f32; 2]) -> [f32; 4] {
    let scale = (viewport[0] / 1024.0)
        .min(viewport[1] / 768.0)
        .clamp(0.0, 1.0);
    [
        (viewport[0] - 1024.0 * scale) * 0.5,
        viewport[1] - logical_height(viewport) as f32 * scale,
        1024.0 * scale,
        logical_height(viewport) as f32 * scale,
    ]
}
fn placed_rect(
    panel: Option<Panel>,
    inventory: bool,
    width: u32,
    action: Action,
    mut r: [f32; 4],
) -> [f32; 4] {
    let gutter = (width.saturating_sub(1024) / 2) as f32;
    if matches!(action, Action::CloseBattlePower | Action::BattleHelp) {
        return r;
    }
    if matches!(action, Action::TraySkill(_) | Action::TrayPage(_)) {
        r[0] += width.saturating_sub(1024) as f32;
        return r;
    }
    let left = matches!(
        panel,
        Some(
            Panel::Status
                | Panel::Equipment
                | Panel::Skills
                | Panel::Proficiencies
                | Panel::Shop(_)
                | Panel::Warehouse(_)
        )
    ) && r[0] < 272.0
        && r[1] < 503.0;
    r[0] += if left {
        0.0
    } else if inventory && r[0] >= 754.0 && r[1] < 503.0 {
        width.saturating_sub(1024) as f32
    } else {
        gutter
    };
    r
}
pub fn viewport_rect(viewport: [f32; 2]) -> [f32; 4] {
    let r = reference_rect(viewport);
    [0.0, r[1], viewport[0], r[3]]
}
fn logical_width(viewport: [f32; 2]) -> u32 {
    let r = reference_rect(viewport);
    if r[2] <= 0.0 {
        1024
    } else {
        (viewport[0] * 1024.0 / r[2]).ceil().clamp(1024.0, 8192.0) as u32
    }
}
fn spouse_label(name: &str) -> &str {
    if name.trim().is_empty() || matches!(name.trim(), "None" | "NONE" | "无" | "無") {
        "--"
    } else {
        name
    }
}
fn balance_text(value: String) -> String {
    crate::currency::text(value)
}
fn gauge_crop(src: &RgbaImage, current: u64, maximum: u64) -> Option<[u32; 4]> {
    if maximum == 0 {
        return None;
    }
    // Native SetImageSize uses 74 rows, including authored transparent padding.
    let bottom = src.height().min(74);
    let h = (bottom as f64 * (current as f64 / maximum as f64).clamp(0.0, 1.0)) as u32;
    (h > 0).then_some([0, bottom - h, src.width(), h])
}
fn logical_height(viewport: [f32; 2]) -> u32 {
    let scale = (viewport[0] / 1024.0)
        .min(viewport[1] / 768.0)
        .clamp(0.0, 1.0);
    if scale <= 0.0 {
        768
    } else {
        (viewport[1] / scale).ceil().clamp(768.0, 8192.0) as u32
    }
}
fn inside(p: [f32; 2], r: [f32; 4]) -> bool {
    p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3]
}
fn selection_border(image: &mut RgbaImage, r: [f32; 4]) {
    let [x, y, w, h] = r.map(|v| v.max(0.0) as u32);
    if w == 0 || h == 0 {
        return;
    }
    for px in x..x.saturating_add(w).min(image.width()) {
        for py in [y, y.saturating_add(h - 1)] {
            if py < image.height() {
                image.put_pixel(px, py, image::Rgba([255, 220, 70, 255]));
            }
        }
    }
    for py in y..y.saturating_add(h).min(image.height()) {
        for px in [x, x.saturating_add(w - 1)] {
            if px < image.width() {
                image.put_pixel(px, py, image::Rgba([255, 220, 70, 255]));
            }
        }
    }
}
fn footer_band(width: u32, height: u32) -> [f32; 4] {
    [
        -(width as f32 - 1024.0) * 0.5,
        (height - 73) as f32,
        width as f32,
        73.0,
    ]
}
fn footer_backing(reference: &RgbaImage, width: u32) -> RgbaImage {
    let height = reference.height();
    let mut image = RgbaImage::new(width, height);
    let left = i64::from((width - 1024) / 2);
    let top = height - 73;
    // Continue the actual, composed right edge, including its gold trim.
    // Preserve every row; reflecting at the repeat boundaries makes adjoining
    // pixels identical instead of introducing square crop seams. The clean
    // final 32 columns contain neither the logo lettering nor any controls.
    for y in top..height {
        for x in 0..width {
            let phase = (i64::from(x) - left - 992).rem_euclid(64) as u32;
            let sx = 992 + if phase < 32 { phase } else { 63 - phase };
            image.put_pixel(x, y, *reference.get_pixel(sx, y));
        }
    }
    image
}
fn exposed_gauge_rim(atlas: &RgbaImage) -> RgbaImage {
    // Only the six missing columns belong outside the original window edge.
    // The wider right strip also contains the rectangular panel/hotkey joint;
    // do not reflect that joint over the original left-side ornament.
    let source = image::imageops::crop_imm(atlas, 94, 156, 6, 100).to_image();
    let mut rim = image::imageops::flip_horizontal(&source);
    for (x, y, pixel) in rim.enumerate_pixels_mut() {
        let dx = (52.0 - x as f32) / 52.0;
        let dy = (668.0 + y as f32 - 724.0) / 49.0;
        let coverage = ((1.0 - (dx * dx + dy * dy).sqrt()) * 49.0 + 0.5).clamp(0.0, 1.0);
        pixel[3] = (pixel[3] as f32 * coverage) as u8;
    }
    rim
}
impl View {
    fn proficiency_group(&self) -> Vec<&sandbox_net::combat::Proficiency> {
        self.status
            .as_ref()
            .into_iter()
            .flat_map(|s| s.proficiencies.iter())
            .filter(|p| match self.skill_category {
                0 => p.identity / 100 == 4,
                1 => p.identity / 100 == 5,
                _ => ![4, 5].contains(&(p.identity / 100)),
            })
            .collect()
    }
    pub fn skill_enabled(&self, id: u16) -> bool {
        self.status
            .as_ref()
            .is_some_and(|status| self.skill_enabled_for(status, id))
    }
    pub fn skill_enabled_for(&self, status: &sandbox_net::state::Snapshot, id: u16) -> bool {
        let Some(skill) = status.skills.iter().find(|s| s.identity == id) else {
            return false;
        };
        let Some(definition) = self
            .magic
            .records
            .get(&(u32::from(id), u32::from(skill.level)))
        else {
            return false;
        };
        if !definition.visible()
            || definition.target_flags() & 8 != 0
            || status
                .attributes
                .get(&26)
                .is_some_and(|flags| flags & 0x20 != 0)
            || status
                .attributes
                .get(&0)
                .copied()
                .unwrap_or(u64::from(status.character.health))
                == 0
            || sandbox_net::combat::validate_equipment(id, &status.items).is_err()
            || status
                .attributes
                .get(&2)
                .is_some_and(|mp| *mp < u64::from(definition.number(44)))
            || status
                .attributes
                .get(&9)
                .is_some_and(|ep| *ep < u64::from(definition.number(120)))
            || definition.category() == 1 && !status.xp_ready()
        {
            return false;
        }
        let subtype = definition.number(92);
        subtype == 0
            || status.items.iter().any(|i| {
                let family = i.kind % 1_000_000 / 1000;
                (if subtype == 900 {
                    i.slot == 5
                } else {
                    [4, 5].contains(&i.slot)
                }) && (family == subtype || subtype == 420 && family == 421)
            })
    }
    pub fn export_skill_checks(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let status = self.status.clone();
        let panel = self.panel;
        self.inventory = false;
        self.panel = Some(Panel::Skills);
        self.skills_open = true;
        self.hover = None;
        self.selected_skill = self.skill_group(2).first().map(|s| s.identity);
        for width in [1024, 1366] {
            self.skills_open = true;
            self.xp_dismissed = false;
            self.set_viewport([width as f32, 768.]);
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("skills-{width}.png")))?;
            for (action, rect, _) in self.tray_buttons() {
                if !matches!(action, Action::TraySkill(_)) {
                    continue;
                }
                self.skills_open = true;
                self.xp_dismissed = false;
                let previous = self.selected_skill;
                let enabled = matches!(action,Action::TraySkill(id) if self.skill_enabled(id));
                let placed = placed_rect(self.panel, self.inventory, self.width, action, rect);
                let p = [placed[0] + 25., placed[1] + 25.];
                if !self.contains(p, [width as f32, 768.]) {
                    return Err("Skill tray leaks world input".into());
                }
                self.pointer(p, [width as f32, 768.]);
                if self.hover != Some(action) {
                    return Err("Skill tray drawing and picking disagree".into());
                }
                self.press(p, [width as f32, 768.]);
                let command = self.release_at(false);
                if let Action::TraySkill(id) = action
                    && enabled
                    && ((if matches!(command, Command::CastSelf(_)) {
                        self.selected_skill != previous
                    } else {
                        self.selected_skill != Some(id)
                    }) || self.skills_open
                        || !self.tray_buttons().is_empty())
                {
                    return Err(
                        "Selecting a skill must update the footer and hide the trays".into(),
                    );
                }
                if self.hovered() {
                    return Err("Skill trays must retain the normal cursor".into());
                }
                if !enabled
                    && (self.selected_skill != previous || matches!(command, Command::Notice(_)))
                {
                    return Err("Disabled skill must be a silent no-op".into());
                }
            }
        }
        if let Some(mut fixture) = status.clone() {
            self.skills_open = true;
            *fixture.attributes.entry(26).or_default() |= 16;
            fixture.xp_started = Some(std::time::Instant::now());
            self.update(fixture);
            self.hover = None;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("skills-xp-ready-synthetic.png"))?;
            // Explicit synthetic timing images; the live countdown is GPU-only.
            let base = self.render(character).0.clone();
            for millis in [0, 10_000, 19_500] {
                let mut image = base.clone();
                if let Some((r, index)) = crate::xp_timer::bar(
                    std::time::Duration::from_millis(millis),
                    [self.width, self.height],
                ) {
                    for y in r[1] as u32..(r[1] + r[3]) as u32 {
                        for x in r[0] as u32..(r[0] + r[2]) as u32 {
                            image.put_pixel(x, y, image::Rgba(crate::xp_timer::palette(index)));
                        }
                    }
                }
                image.save(directory.join(format!("synthetic-xp-countdown-{millis}.png")))?;
            }
            if !self.skill_group(1).is_empty()
                && !self
                    .tray_buttons()
                    .iter()
                    .any(|(_, rect, _)| rect[1] == 595.)
            {
                return Err("XP-ready tray missing".into());
            }
            self.skills_open = false;
            if !self.skill_group(1).is_empty()
                && !self
                    .tray_buttons()
                    .iter()
                    .any(|(_, rect, _)| rect[1] == 595.)
            {
                return Err("XP-ready tray should appear independently of ordinary trays".into());
            }
        }
        if let Some(mut fixture) = status.clone() {
            if let Some(skill) = fixture.skills.first().cloned() {
                self.selected_skill = Some(skill.identity);
                fixture.skills.retain(|s| s.identity != skill.identity);
                self.update(fixture.clone());
                if self.selected_skill.is_some() {
                    return Err("Removed skill remained selected".into());
                }
            }
            fixture.proficiencies = [
                (410_u32, 12_u16, 12345_u32),
                (480, 10, 9000),
                (510, 1, 100),
                (500, 15, 200),
            ]
            .into_iter()
            .map(|(id, level, exp)| {
                let mut raw = [0; 16];
                raw[..2].copy_from_slice(&16u16.to_le_bytes());
                raw[2..4].copy_from_slice(&1025u16.to_le_bytes());
                raw[4..8].copy_from_slice(&id.to_le_bytes());
                raw[8..10].copy_from_slice(&level.to_le_bytes());
                raw[12..16].copy_from_slice(&exp.to_le_bytes());
                sandbox_net::combat::Proficiency::decode(&raw)
            })
            .collect::<sandbox_net::Result<Vec<_>>>()?;
            self.update(fixture);
            self.panel = Some(Panel::Proficiencies);
            self.skill_page = 0;
            for category in 0..3 {
                self.skill_category = category;
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("synthetic-proficiencies-{category}.png")))?;
            }
        }
        self.status = status;
        self.panel = panel;
        self.skills_open = false;
        self.selected_skill = None;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    fn skill_icon(&self, image: &mut RgbaImage, id: u16, rect: [f32; 4]) {
        let key = format!("@skill/{id}");
        if let Some(frames) = self
            .art
            .get(&key)
            .or_else(|| self.art.get("@skill/default"))
        {
            let frame = usize::from(!self.skill_enabled(id));
            let Some(icon) = frames.get(frame).or_else(|| frames.first()) else {
                return;
            };
            let size = rect[2].min(rect[3]).max(1.) as u32;
            let icon =
                image::imageops::resize(icon, size, size, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(
                image,
                &icon,
                (rect[0] + (rect[2] - size as f32) * 0.5) as i64,
                (rect[1] + (rect[3] - size as f32) * 0.5) as i64,
            );
        }
    }
    fn skill_text(&self, id: u16) -> Vec<String> {
        let Some(skill) = self
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|s| s.identity == id))
        else {
            return Vec::new();
        };
        let Some(definition) = self
            .magic
            .records
            .get(&(u32::from(id), u32::from(skill.level)))
        else {
            return Vec::new();
        };
        let level = if skill.level == 0 {
            "Elementary".into()
        } else {
            format!("Level {}", skill.level)
        };
        let experience = definition.number(80);
        vec![
            format!("{}: {level}", definition.name),
            if experience > 0 {
                format!(
                    "EXP: {:.3}%",
                    100. * f64::from(skill.experience) / f64::from(experience)
                )
            } else {
                "EXP: --".into()
            },
            definition.description(),
        ]
    }
    fn draw_skill_controls(&self, image: &mut RgbaImage) {
        for (action, rect, _) in self.tray_buttons() {
            let rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
            match action {
                Action::TraySkill(id) => self.skill_icon(image, id, rect),
                Action::TrayPage(_) => {
                    self.art(image, "Button204", 0, rect[0] as i64, rect[1] as i64)
                }
                _ => {}
            }
        }
        if let Some(id) = self.selected_skill
            && let Some((action, rect, _)) = self
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == Action::SkillTray)
        {
            let mut rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
            rect[2] = 50.;
            rect[3] = 50.;
            self.skill_icon(image, id, rect);
        }
    }
    fn skill_group(&self, category: u8) -> Vec<&sandbox_net::combat::Skill> {
        self.status
            .as_ref()
            .into_iter()
            .flat_map(|s| s.skills.iter())
            .filter(|s| {
                self.magic
                    .records
                    .get(&(u32::from(s.identity), u32::from(s.level)))
                    .is_some_and(|d| d.visible() && d.category() == u32::from(category))
            })
            .collect()
    }
    fn tray_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let mut buttons = Vec::new();
        for (row, category) in [2_u8, 1, 0].into_iter().enumerate() {
            if category == 1 && self.xp_dismissed {
                continue;
            }
            if category != 1 && !self.skills_open {
                continue;
            }
            if category == 1 && self.status.as_ref().is_none_or(|s| !s.xp_ready()) {
                continue;
            }
            let skills = self.skill_group(category);
            let pages = skills.len().div_ceil(10).max(1);
            let page = self.tray_pages[usize::from(category)] % pages;
            let slice: Vec<_> = skills.into_iter().skip(page * 10).take(10).collect();
            let x = 1024. - slice.len() as f32 * 50.;
            let y = 545. + row as f32 * 50. + (self.height - 768) as f32;
            for (i, skill) in slice.into_iter().enumerate() {
                buttons.push((
                    Action::TraySkill(skill.identity),
                    [x + i as f32 * 50., y, 50., 50.],
                    "",
                ));
            }
            if pages > 1 {
                buttons.push((Action::TrayPage(category), [x - 18., y + 16., 18., 18.], ""));
            }
        }
        buttons
    }
    pub fn cast_target(
        &self,
        skill: u16,
        own: (u32, [u16; 2]),
        actor: Option<(u32, [u16; 2])>,
        cursor: [u16; 2],
    ) -> Result<(u32, [u16; 2])> {
        let learned = self
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|s| s.identity == skill))
            .ok_or("Skill is not learned")?;
        let definition = self
            .magic
            .records
            .get(&(u32::from(skill), u32::from(learned.level)))
            .ok_or("Unsupported skill definition")?;
        let flags = definition.target_flags();
        // Original dispatcher 0x478bb2: ground, other actor, then self.
        if flags & 4 != 0 {
            return Ok((0, cursor));
        }
        let (target, position) = if flags & (1 | 8) != 0 {
            actor.ok_or("Choose a target for this skill")?
        } else if flags & 2 != 0 {
            return Ok(own);
        } else {
            return Err("This skill's activation path is not supported yet".into());
        };
        Ok((
            target,
            if matches!(definition.sort(), 1 | 6) {
                position
            } else {
                cursor
            },
        ))
    }
    pub fn load(assets: &mut Assets, prefs_path: PathBuf) -> Result<Self> {
        let status_effects = Arc::new(sandbox_data::status_effect::Catalog::parse(
            &assets.read("ini/statuseffect.ini")?,
        )?);
        let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        let mut art = HashMap::new();
        for social in sandbox_net::social::Social::ALL {
            let key = format!("ButtonA{}", social.id());
            let section = catalog
                .section(&key)
                .ok_or("Missing native action button")?;
            let frames = (0..2)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing action button frame")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            art.insert(key, frames);
        }
        for name in [
            "Button200",
            "Button201",
            "Button202",
            "Button490",
            "EmoneyShopON",
            "btn-dssy",
            "EquipTie_TieLockBtn",
            "Button110",
            "Button444",
            "Button203",
            "Button204",
            "Button90",
            "Button91",
            "Button92",
            "Button0",
            "Button7",
            "Dialog32",
            "Dialog9",
            "Button321",
            "Button180",
            "Button181",
            "Dialog11",
            "Dialog58",
            "VipInfoBG",
            "VipInfo1",
            "VipInfo2",
            "VipNO02",
            "VipNO05",
            "VipNO10",
            "VipNOMax",
            "ExeConfirm",
            "ExeCancel",
            "Dialog12",
            "Dialog16",
            "Dialog18",
            "Dialog15",
            "Dialog60",
            "Dialog22",
            "Dialog4",
            "Dialog5",
            "Dialog6",
            "Dialog7",
            "Dialog10",
            "Dialog31",
            "Button3",
            "Button4",
            "Button5",
            "Button9",
            "Button40",
            "Button41",
            "Button42",
            "Button43",
            "Button44",
            "Button45",
            "Button46",
            "Button47",
            "Button54",
            "Button50",
            "Button57",
            "Button510",
            "Button511",
            "Button512",
            "Button513",
            "Button514",
            "Button410",
            "Button412",
            "Button411",
            "Button71",
            "Button70",
            "Button72",
            "Button100",
            "Button101",
            "Button102",
            "Button103",
            "Button104",
            "Button105",
            "Button107",
            "Button108",
            "Check40",
            "Check43",
            "Check46",
            "Check61",
            "Check62",
            "Check63",
            "Check64",
            "Check65",
            "Check100",
            "Check101",
            "Progress40",
            "Progress41",
            "Progress42",
            "Progress46",
            "Progress47",
            "Progress45",
            "Slider0",
            "Image160",
            "Button120",
            "Button121",
            "EmoneyNavigation",
        ] {
            let s = catalog
                .section(name)
                .ok_or_else(|| format!("Missing HUD section {name}"))?;
            let count = s.first("FrameAmount").unwrap_or("0").parse::<usize>()?;
            if count == 0 || count > 16 {
                return Err("Invalid HUD art frame count".into());
            }
            let images = (0..count)
                .map(|i| assets.image(s.first(&format!("Frame{i}")).ok_or("Missing HUD image")?))
                .collect::<Result<Vec<_>>>()?;
            art.insert(name.to_owned(), images);
        }
        for section in catalog
            .sections()
            .iter()
            .filter(|s| s.name.starts_with("Weapon"))
        {
            let count = section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
                .min(16);
            let frames = (0..count)
                .map(|i| {
                    assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing proficiency image")?,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            if !frames.is_empty() {
                art.insert(section.name.clone(), frames);
            }
        }
        let effects = SectionCatalog::parse(&assets.read("ani/effect.ani")?);
        for name in [
            "FireLight",
            "RedLight",
            "BlueLight",
            "RoyalBlueLight",
            "ItemUse",
        ] {
            let section = effects
                .section(name)
                .ok_or("Missing native quality animation")?;
            let count = if name == "ItemUse" { 9 } else { 8 };
            if section
                .first("FrameAmount")
                .and_then(|s| s.parse::<usize>().ok())
                != Some(count)
            {
                return Err("Unexpected quality animation length".into());
            }
            art.insert(
                name.into(),
                (0..count)
                    .map(|i| {
                        assets.image(
                            section
                                .first(&format!("Frame{i}"))
                                .ok_or("Missing quality frame")?,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?,
            );
        }
        let mut preferences = if prefs_path.exists() {
            if std::fs::metadata(&prefs_path)?.len() > 4096 {
                return Err("Settings file exceeds limit".into());
            }
            let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&prefs_path)?)?;
            Preferences {
                bindings: serde_json::from_value(value["bindings"].clone()).unwrap_or(*b"ICEOR"),
                music: value["music"].as_f64().unwrap_or(1.0) as f32,
                sound: value["sound"].as_f64().unwrap_or(1.0) as f32,
                show_names: value["show_names"].as_bool().unwrap_or(true),
                counter: value["counter"].as_bool().unwrap_or(true),
            }
        } else {
            Preferences::default()
        };
        preferences.validate();
        let names = assets.read("ini/ProfessionalName.ini")?;
        let professions = std::str::from_utf8(&names)?
            .lines()
            .filter_map(|line| {
                let (id, name) = line.split_once(',')?;
                Some((id.trim().parse().ok()?, name.trim().to_owned()))
            })
            .collect();
        let magic = Arc::new(sandbox_data::magic::Catalog::parse(
            &assets.read("ini/MagicType.dat")?,
        )?);
        let icons = SectionCatalog::parse(&assets.read("ani/Magic.Ani")?);
        if let Some(path) = icons.section("Magic0").and_then(|s| s.first("Frame0")) {
            let image = assets.image(path)?;
            art.insert(
                "@skill/default".into(),
                vec![
                    image::imageops::crop_imm(
                        &image,
                        0,
                        0,
                        50.min(image.width()),
                        50.min(image.height()),
                    )
                    .to_image(),
                ],
            );
        }
        for definition in magic.records.values() {
            let key = format!("@skill/{}", definition.identity);
            if art.contains_key(&key) {
                continue;
            }
            let name = format!(
                "{}SkillType{}",
                if definition.category() == 1 {
                    "Xp"
                } else {
                    "Magic"
                },
                definition.identity
            );
            if let Some(section) = icons.section(&name)
                && section.first("FrameAmount").unwrap_or("0") != "0"
                && let Some(path) = section.first("Frame0")
            {
                match assets.image(path) {
                    Ok(image) => {
                        let icon = image::imageops::crop_imm(
                            &image,
                            0,
                            0,
                            50.min(image.width()),
                            50.min(image.height()),
                        )
                        .to_image();
                        let mut disabled = icon.clone();
                        for p in disabled.pixels_mut() {
                            for channel in 0..3 {
                                p[channel] /= 2;
                            }
                        }
                        art.insert(key, vec![icon, disabled]);
                    }
                    Err(error) => {
                        eprintln!("Skill icon {} unavailable: {error}", definition.identity)
                    }
                }
            }
        }
        Ok(Self {
            proficiency_names: String::from_utf8_lossy(&assets.read("ini/WeaponSkillName.ini")?)
                .lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().to_owned()))
                })
                .collect(),
            proficiency_exp: String::from_utf8_lossy(&assets.read("ini/WeaponSkillLevelExp.ini")?)
                .lines()
                .filter_map(|l| {
                    let (a, b) = l.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                })
                .collect(),
            xp_dismissed: false,
            skills_open: false,
            skill_category: 2,
            tray_pages: [0; 3],
            selected_skill: None,
            skill_page: 0,
            magic,
            hotbar: crate::hotbar::Bar::default(),
            activation: None,
            actions_open: false,
            last_item_click: None,
            experience: sandbox_data::experience::Table::parse(&assets.read("ini/LevExp.dat")?)?,
            portrait_key: String::new(),
            portrait: None,
            drag: None,
            cursor: [-1.0; 2],
            slot_key: String::new(),
            slot_revision: 0,
            slot_frames: Vec::new(),
            underlay: None,
            foreground: None,
            battle_power: false,
            binding_edit: None,
            allocation: None,
            bag: crate::inventory_slots::Slots::default(),
            catalog: crate::item_catalog::Catalog::load(assets)?,
            inventory: false,
            selected_item: None,
            selected_offer: None,
            selected_stored: None,
            bank_amount: String::new(),
            bank_focus: false,
            chat_after: 0,
            shop_page: 0,
            repair: false,
            drop_confirmation: None,
            purchase: None,

            vitals: crate::vitals::Catalog::load(assets)?,
            width: 1024,
            height: 768,
            cp_shop_width: art["Dialog58"][0]
                .enumerate_pixels()
                .filter(|(_, _, p)| p[3] != 0)
                .map(|(x, _, _)| x + 1)
                .max()
                .unwrap_or(272)
                .clamp(272, 754),
            art,
            gui: SectionCatalog::parse(&assets.read("ini/GUI.ini")?),
            font: crate::labels::font()?,
            number_font: crate::labels::italic_font()?,
            professions,
            panel: None,
            preferences,
            prefs_path,
            status_effects,
            status: None,
            pressed: None,
            hover: None,
            details: false,
            revision: 1,
            cache: None,
        })
    }
    fn rect(&self, key: &str) -> [f32; 4] {
        let Some(s) = self.gui.section(key) else {
            return [0.0; 4];
        };
        ["x", "y", "w", "h"].map(|k| s.first(k).and_then(|v| v.parse().ok()).unwrap_or(0.0))
    }
    pub fn select_hotbar_profile(&mut self, realm: &str, identity: u32) -> Result<bool> {
        let changed = self
            .hotbar
            .select_profile(&self.prefs_path, realm, identity)?;
        if changed {
            self.activation = None;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(changed)
    }
    fn hotbar_rect(&self, index: usize) -> [f32; 4] {
        let origin = self.rect("130-1021");
        [
            origin[0] + index as f32 * 41.0,
            627.0 + origin[1] + (self.height - 768) as f32,
            40.0,
            37.0,
        ]
    }
    fn hotbar_target(&self) -> Option<usize> {
        (0..10).find(|index| {
            let rect = placed_rect(
                self.panel,
                self.inventory,
                self.width,
                Action::Hotbar(*index as u8),
                self.hotbar_rect(*index),
            );
            inside(self.cursor, rect)
        })
    }
    fn bound_item(&self, index: usize) -> Option<&sandbox_net::packet::ItemInfo> {
        let crate::hotbar::Binding::Consumable(kind) =
            self.hotbar.slots.get(index).copied().flatten()?
        else {
            return None;
        };
        let status = self.status.as_ref()?;
        self.bag.0.iter().flatten().find_map(|id| {
            status
                .items
                .iter()
                .find(|i| i.identity == *id && i.slot == 0 && i.kind == kind)
        })
    }
    pub fn activate_hotbar(&mut self, index: usize) -> Command {
        let command = match self.hotbar.slots.get(index).copied().flatten() {
            Some(crate::hotbar::Binding::Social(action)) => Command::Social(action),
            Some(crate::hotbar::Binding::Consumable(_)) => self
                .bound_item(index)
                .map_or(Command::None, |item| self.item_command(item.identity, None)),
            None => Command::None,
        };
        if matches!(command, Command::Item { kind: 4, .. }) {
            self.activation = Some((index, std::time::Instant::now()));
        }
        command
    }
    fn activation_frame(&self) -> Option<(usize, [f32; 4])> {
        let (slot, start) = self.activation?;
        let frame = crate::hotbar::use_frame(start.elapsed())?;
        Some((frame, self.activation_rect(slot, frame)))
    }
    fn activation_rect(&self, slot: usize, frame: usize) -> [f32; 4] {
        let r = placed_rect(
            self.panel,
            self.inventory,
            self.width,
            Action::Hotbar(slot as u8),
            self.hotbar_rect(slot),
        );
        let image = &self.art["ItemUse"][frame];
        [
            // Native 0x437c46 uses one-based columns: (slot+1)*41-101
            // relative to the grid, and HUD top+30. Keep padded registration.
            r[0] + 41.0 - 101.0,
            627.0 + 30.0 + (self.height - 768) as f32,
            image.width() as f32,
            image.height() as f32,
        ]
    }
    pub fn pointer_captured(&self) -> bool {
        self.pressed.is_some() || self.drag.is_some()
    }
    pub fn set_viewport(&mut self, viewport: [f32; 2]) {
        let height = logical_height(viewport);
        let width = logical_width(viewport);
        if self.height != height || self.width != width {
            self.width = width;
            self.height = height;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    fn point(cursor: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
        let r = reference_rect(viewport);
        if r[2] <= 0.0 {
            return [-1.0; 2];
        }
        [
            (cursor[0] - r[0]) * 1024.0 / r[2],
            (cursor[1] - r[1]) * 1024.0 / r[2],
        ]
    }
    fn left_panel_width(&self) -> u32 {
        if matches!(self.panel, Some(Panel::Shop(id)) if self.catalog.shops.get(&id).is_some_and(|s| s.currency == 1))
        {
            self.cp_shop_width
        } else {
            272
        }
    }
    pub fn contains(&self, cursor: [f32; 2], viewport: [f32; 2]) -> bool {
        let p = Self::point(cursor, viewport);
        let full = [
            p[0] + logical_width(viewport).saturating_sub(1024) as f32 * 0.5,
            p[1],
        ];
        if self.tray_buttons().iter().any(|(a, r, _)| {
            inside(
                full,
                placed_rect(self.panel, self.inventory, logical_width(viewport), *a, *r),
            )
        }) {
            return true;
        }
        let extra = logical_height(viewport) as f32 - 768.0;
        self.modal()
            || self.actions_open && inside(p, [283.0, 628.0 + extra, 458.0, 56.0])
            || self.inventory
                && inside(
                    p,
                    [
                        754.0 + (self.width.saturating_sub(1024)) as f32 * 0.5,
                        0.0,
                        270.0,
                        502.0,
                    ],
                )
            || self.battle_power
                && inside(
                    p,
                    [
                        262.0 - (self.width.saturating_sub(1024)) as f32 * 0.5,
                        95.0,
                        257.0,
                        408.0,
                    ],
                )
            || inside(p, [0.0, 627.0 + extra, 1024.0, 141.0])
            || inside(
                p,
                footer_band(logical_width(viewport), logical_height(viewport)),
            )
            || self.panel.is_some_and(|panel| {
                inside(
                    p,
                    match panel {
                        Panel::Status
                        | Panel::Equipment
                        | Panel::Skills
                        | Panel::Proficiencies
                        | Panel::Shop(_)
                        | Panel::Warehouse(_) => [
                            -(logical_width(viewport) as f32 - 1024.0) * 0.5,
                            65.0,
                            self.left_panel_width() as f32,
                            438.0,
                        ],
                        Panel::Settings => [327.0, 237.0 + extra * 0.5, 370.0, 294.0],
                        Panel::Shortcuts => [312.0, 239.0 + extra * 0.5, 400.0, 290.0],
                    },
                )
            })
    }
    fn buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        if let Some(p) = &self.purchase {
            let y = 263.0 + (self.height - 768) as f32 * 0.5;
            let mut buttons = vec![
                (
                    Action::PurchaseConfirm,
                    [391., y + 167., 75., 24.],
                    "ExeConfirm",
                ),
                (
                    Action::PurchaseCancel,
                    [521., y + 167., 75., 24.],
                    "ExeCancel",
                ),
            ];
            if !p.confirm {
                buttons.push((Action::PurchaseAmount, [450., y + 40., 110., 22.], ""));
                for (n, x, art) in [
                    (2, 491., "VipNO02"),
                    (5, 523., "VipNO05"),
                    (10, 555., "VipNO10"),
                    (0, 587., "VipNOMax"),
                ] {
                    buttons.push((Action::PurchaseMore(n), [x, y + 65., 30., 20.], art));
                }
            }
            return buttons;
        }
        if self.drop_confirmation.is_some() {
            let dy = ((self.height - 768) / 2) as f32;
            return vec![
                (
                    Action::ConfirmDrop,
                    [413.0, 390.0 + dy, 62.0, 20.0],
                    "Button0",
                ),
                (
                    Action::CancelDrop,
                    [535.0, 390.0 + dy, 62.0, 20.0],
                    "Button7",
                ),
            ];
        }
        self.content_buttons()
    }
    fn content_buttons(&self) -> Vec<(Action, [f32; 4], &'static str)> {
        let mut b = Vec::new();
        for entry in Entry::ALL {
            let mut rect = entry.bounds();
            rect[1] += (self.height - 768) as f32;
            b.push((Action::Entry(entry), rect, entry.artwork()));
        }
        for (id, action, art) in [
            (1503, Action::Status, "Button40"),
            (1007, Action::Inventory, "Button42"),
            (1026, Action::Unavailable("Friends"), "Button41"),
            (1013, Action::Unavailable("Capture"), "Button412"),
            (1024, Action::Unavailable("Guild"), "Check62"),
            (1009, Action::Actions, "Button44"),
            (1010, Action::Unavailable("Trade"), "Button45"),
            (1011, Action::Unavailable("Team"), "Button46"),
            (1008, Action::Settings, "Button43"),
            (1006, Action::Unavailable("Messages"), "Button410"),
            // SkillBtn.dds is a Friend caption in this corpus. The actual
            // tall Skill control wraps over the second Dialog4 atlas's rows.
            (1022, Action::SkillTray, ""),
            (1012, Action::Unavailable("Walk / run"), "Check40"),
            (1015, Action::Unavailable("Map"), "Check43"),
            (1016, Action::Unavailable("Inspect equipment"), "Button411"),
            (1023, Action::Unavailable("Screen movement"), "Check46"),
            (1501, Action::Health, ""),
            (
                1502,
                if self.display_capacities()[1] == Some(0) {
                    Action::Health
                } else {
                    Action::Mana
                },
                "",
            ),
        ] {
            let mut r = self.rect(&format!("130-{id}"));
            r[1] += 627.0 + (self.height - 768) as f32;
            b.push((action, r, art));
        }
        let shift = (self.height - 768) as f32;
        for index in 0..10 {
            b.push((Action::Hotbar(index as u8), self.hotbar_rect(index), ""));
        }
        if self.actions_open {
            b.push((
                Action::CloseActions,
                [716.0, 635.0 + shift, 12.0, 12.0],
                "Button5",
            ));
            for social in sandbox_net::social::Social::ALL {
                let mut rect = self.rect(&format!("140-{}", social.control()));
                rect[0] += 283.0;
                rect[1] += 628.0 + shift;
                b.push((Action::Social(social), rect, ""));
            }
        }
        // The ring is behind the orb: its rectangular bounds must not steal
        // health/mana pointer hits. Reinsert the two halves above the ring.
        for a in [Action::Health, Action::Mana] {
            if let Some(button) = b.iter().find(|(action, _, _)| *action == a).cloned() {
                b.push(button);
            }
        }
        b.push((Action::Xp, [0.0, 677.0 + shift, 92.0, 92.0], ""));
        b.push((Action::Stamina, [42.0, 685.0 + shift, 8.0, 70.0], ""));
        b.push((Action::Experience, [99.0, 724.0 + shift, 398.0, 8.0], ""));
        if matches!(
            self.panel,
            Some(Panel::Status | Panel::Equipment | Panel::Skills | Panel::Proficiencies)
        ) {
            for (action, key, art) in [
                (Action::CloseTop, "131-1027", "Button5"),
                (Action::Close, "131-1029", "Button3"),
                (Action::Help, "131-1667", "Button4"),
                (Action::RoleTab, "131-1504", "Check61"),
                (Action::BattlePower, "131-1464", ""),
                (Action::Equipment, "131-1506", "Check64"),
                (Action::Proficiencies, "131-1505", "Check63"),
                (Action::Skills, "131-1028", "Check65"),
            ] {
                let mut r = self.rect(key);
                r[1] += 65.0;
                b.push((action, r, art));
            }
        }
        match self.panel {
            Some(Panel::Proficiencies) => {
                for (category, art) in [(0, "Button90"), (1, "Button91"), (2, "Button92")] {
                    b.push((
                        Action::SkillCategory(category),
                        [44. + f32::from(category) * 66., 417., 64., 21.],
                        art,
                    ));
                }
                b.push((
                    Action::SkillPage(false),
                    [223., 350., 17., 17.],
                    "Button203",
                ));
                b.push((Action::SkillPage(true), [223., 384., 17., 17.], "Button204"));
                for (i, p) in self
                    .proficiency_group()
                    .into_iter()
                    .skip(self.skill_page * 6)
                    .take(6)
                    .enumerate()
                {
                    b.push((
                        Action::Proficiency(p.identity),
                        [57., 187. + i as f32 * 38., 160., 37.],
                        "",
                    ));
                }
            }
            Some(Panel::Skills) => {
                for (category, art) in [(2, "Button200"), (0, "Button201"), (1, "Button202")] {
                    let column = if category == 2 {
                        0
                    } else if category == 0 {
                        1
                    } else {
                        2
                    };
                    b.push((
                        Action::SkillCategory(category),
                        [44. + column as f32 * 66., 417., 64., 21.],
                        art,
                    ));
                }
                b.push((
                    Action::SkillPage(false),
                    [223., 350., 17., 17.],
                    "Button203",
                ));
                b.push((Action::SkillPage(true), [223., 384., 17., 17.], "Button204"));
                for (i, skill) in self
                    .skill_group(self.skill_category)
                    .into_iter()
                    .skip(self.skill_page * 6)
                    .take(6)
                    .enumerate()
                {
                    b.push((
                        Action::SelectSkill(skill.identity),
                        [57., 187. + i as f32 * 38., 37., 37.],
                        "",
                    ));
                }
            }
            Some(Panel::Status) => {
                for (action, key, art) in [
                    (Action::Base, "132-1150", "Button71"),
                    (Action::Details, "132-1151", "Button72"),
                ] {
                    let mut r = self.rect(key);
                    r[0] += 40.0;
                    r[1] += 120.0;
                    b.push((action, r, art));
                }
                if !self.details && self.available_points() > 0 {
                    for (index, key) in [
                        (0, "132-1565"),
                        (1, "132-1562"),
                        (2, "132-1563"),
                        (3, "132-1564"),
                    ] {
                        let mut r = self.rect(key);
                        r[0] += 40.0;
                        r[1] += 120.0;
                        b.push((Action::Allocate(index), r, "Button70"));
                    }
                }
            }
            Some(Panel::Settings) => {
                for (action, key, art) in [
                    (Action::CloseTop, "138-1535", "Button5"),
                    (Action::Close, "138-1531", "Button3"),
                    (Action::Help, "138-1667", "Button4"),
                    (Action::Exit, "138-1070", "Button103"),
                    (Action::FullShadow, "138-1072", "Button104"),
                    (Action::SimpleShadow, "138-1077", "Button105"),
                    (Action::Window800, "138-1076", "Button100"),
                    (Action::Window1024, "138-1079", "Button100"),
                    (Action::Fullscreen, "138-1078", "Button101"),
                    (Action::FullscreenAlt, "138-1080", "Button101"),
                    (
                        Action::Unavailable("Character deletion"),
                        "138-1532",
                        "Button102",
                    ),
                    (Action::Shortcuts, "138-1081", "Button107"),
                    (
                        Action::Unavailable("Additional settings"),
                        "138-1082",
                        "Button108",
                    ),
                    (Action::Name, "138-1083", "Check100"),
                    (Action::Counter, "138-1087", "Check101"),
                ] {
                    let mut r = self.rect(key);
                    r[0] += 327.0;
                    r[1] += 237.0 + (self.height - 768) as f32 * 0.5;
                    b.push((action, r, art));
                }
                let y = 265.0 + (self.height - 768) as f32 * 0.5;
                b.push((Action::Music, [407.0, y, 92.0, 36.0], ""));
                b.push((Action::Sound, [563.0, y, 92.0, 36.0], ""));
            }
            Some(Panel::Shortcuts) => {
                let y = (self.height - 768) as f32 * 0.5;
                b.push((Action::CloseTop, [683.0, 262.0 + y, 15.0, 13.0], "Button5"));
                b.push((Action::Close, [601.0, 494.0 + y, 62.0, 20.0], "Button3"));
                b.push((
                    Action::ResetBindings,
                    [588.0, 455.0 + y, 58.0, 20.0],
                    "Button321",
                ));
                for i in 0..5 {
                    b.push((
                        Action::Binding(i),
                        [454.0, 313.0 + y + i as f32 * 30.0, 86.0, 24.0],
                        "",
                    ));
                }
            }
            Some(Panel::Warehouse(id)) => {
                b.push((Action::BankAmount, [127.0, 152.0, 77.0, 16.0], ""));
                b.push((Action::DepositMoney, [46.0, 119.0, 58.0, 20.0], "Button180"));
                b.push((
                    Action::WithdrawMoney,
                    [150.0, 119.0, 58.0, 20.0],
                    "Button181",
                ));
                b.push((Action::CloseTop, [241.0, 85.0, 14.0, 13.0], "Button5"));
                b.push((Action::ShopPrevious, [232.0, 352.0, 17.0, 17.0], ""));
                b.push((Action::ShopNext, [232.0, 386.0, 17.0, 17.0], ""));
                if let Some(w) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id)
                {
                    for (i, item) in w
                        .items
                        .iter()
                        .skip(self.shop_page * 20)
                        .take(20)
                        .enumerate()
                    {
                        b.push((
                            Action::Stored(item.identity),
                            [
                                20.0 + (i % 5) as f32 * 43.0,
                                233.0 + (i / 5) as f32 * 43.0,
                                40.0,
                                40.0,
                            ],
                            "",
                        ));
                    }
                }
            }
            Some(Panel::Shop(npc)) => {
                if self
                    .catalog
                    .shops
                    .get(&npc)
                    .is_some_and(|s| s.currency == 0)
                {
                    b.push((Action::ShopRepair, [33., 289., 62., 20.], "Button110"));
                }
                b.push((Action::Close, [200.0, 289.0, 43.0, 16.0], "Button121"));
                b.push((Action::ShopHelp, [143.0, 289.0, 43.0, 20.0], "Button444"));
                b.push((
                    Action::ShopPrevious,
                    [243.0, 220.0, 16.0, 16.0],
                    "Button203",
                ));
                b.push((Action::ShopNext, [243.0, 255.0, 16.0, 16.0], "Button204"));
                if let Some(shop) = self.catalog.shops.get(&npc) {
                    for (i, id) in shop
                        .items
                        .iter()
                        .skip(self.shop_page * 20)
                        .take(20)
                        .enumerate()
                    {
                        b.push((
                            Action::Offer(*id),
                            [
                                24.0 + (i % 5) as f32 * 43.0,
                                103.0 + (i / 5) as f32 * 43.0,
                                40.0,
                                40.0,
                            ],
                            "",
                        ));
                    }
                }
            }
            Some(Panel::Equipment) => {
                for (slot, key) in [
                    (1, 1672),
                    (2, 1674),
                    (3, 1678),
                    (4, 1677),
                    (5, 1675),
                    (6, 1673),
                    (7, 1679),
                    (8, 1676),
                    (9, 1680),
                ] {
                    let mut r = self.rect(&format!("135-{key}"));
                    r[0] += 40.0;
                    r[1] += 120.0;
                    if let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.slot == slot))
                    {
                        b.push((Action::Item(item.identity), r, ""));
                    }
                }
            }
            None => {}
        }
        if self.inventory {
            b.push((Action::Inventory, [924.0, 447.0, 62.0, 20.0], "Button121"));
            b.push((
                Action::Unavailable("Inventory help"),
                [799.0, 447.0, 62.0, 20.0],
                "Button4",
            ));
            b.push((
                Action::Unavailable("Silver transfer"),
                [825.0, 390.0, 58.0, 20.0],
                "Button120",
            ));
            b.push((
                Action::Unavailable("CP purchase"),
                [814.0, 403.0, 60.0, 36.0],
                "EmoneyNavigation",
            ));
            if let Some(status) = &self.status {
                for (i, id) in self.bag.0.iter().enumerate() {
                    let Some(item) =
                        id.and_then(|id| status.items.iter().find(|item| item.identity == id))
                    else {
                        continue;
                    };
                    b.push((
                        Action::Item(item.identity),
                        [
                            782.0 + (i % 5) as f32 * 43.0,
                            28.0 + (i / 5) as f32 * 43.0,
                            40.0,
                            40.0,
                        ],
                        "",
                    ));
                }
            }
        }
        for (key, action, art) in [
            ("145-1092", Action::ClearChat, "Button514"),
            ("145-1095", Action::Unavailable("Chat log"), "Button512"),
            ("145-1543", Action::Unavailable("Send chat"), "Button511"),
            (
                "145-1185",
                Action::Unavailable("Chat recipients"),
                "Button510",
            ),
            (
                "145-1545",
                Action::Unavailable("Chat recipient selection"),
                "Button57",
            ),
            ("145-1094", Action::Unavailable("Chat channel"), "Button50"),
            (
                "145-1096",
                Action::Unavailable("Chat emoticons"),
                "Button513",
            ),
        ] {
            let mut r = self.rect(key);
            r[0] += 82.0;
            r[1] += 697.0 + (self.height - 768) as f32;
            b.push((action, r, art));
        }
        if self.battle_power {
            b.push((Action::BattleHelp, [312.0, 445.0, 63.0, 20.0], "Button4"));
            b.push((
                Action::CloseBattlePower,
                [412.0, 445.0, 63.0, 20.0],
                "Button3",
            ));
        }
        b.extend(self.tray_buttons());
        b
    }
    pub fn pointer(&mut self, cursor: [f32; 2], viewport: [f32; 2]) {
        let mut p = Self::point(cursor, viewport);
        p[0] += (logical_width(viewport).saturating_sub(1024)) as f32 * 0.5;
        if p != self.cursor {
            self.cursor = p;
            if let Some(drag) = &mut self.drag {
                drag.active |= (p[0] - drag.origin[0]).hypot(p[1] - drag.origin[1]) >= 6.0;
                if drag.active {
                    self.revision = self.revision.wrapping_add(1);
                }
            } else if matches!(self.hover, Some(Action::Item(_))) {
                self.revision = self.revision.wrapping_add(1);
            }
        }
        let hover = self
            .buttons()
            .into_iter()
            .rev()
            .find(|(a, r, _)| {
                if self.battle_power
                    && self.drop_confirmation.is_none()
                    && inside(p, [262.0, 95.0, 257.0, 408.0])
                    && !matches!(a, Action::CloseBattlePower | Action::BattleHelp)
                {
                    return false;
                }
                let r = placed_rect(self.panel, self.inventory, logical_width(viewport), *a, *r);
                inside(p, r)
                    && (*a != Action::Xp
                        || self.art["Progress42"][0]
                            .get_pixel((p[0] - r[0]) as u32, (p[1] - r[1]) as u32)[3]
                            > 16)
            })
            .map(|b| b.0);
        if hover != self.hover {
            self.hover = hover;
            self.revision = self.revision.wrapping_add(1);
        }
        if let Some(action @ (Action::Music | Action::Sound)) = self.pressed {
            self.volume_at(
                action,
                p[0] - (logical_width(viewport).saturating_sub(1024)) as f32 * 0.5,
            );
        }
    }
    fn volume_at(&mut self, action: Action, x: f32) {
        let origin = if action == Action::Music {
            407.0
        } else {
            563.0
        };
        let value = ((x - origin) / 92.0).clamp(0.0, 1.0);
        let slot = if action == Action::Music {
            &mut self.preferences.music
        } else {
            &mut self.preferences.sound
        };
        if (*slot - value).abs() > 0.001 {
            *slot = value;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn press(&mut self, cursor: [f32; 2], viewport: [f32; 2]) {
        self.pointer(cursor, viewport);
        if self.carrying() {
            self.pressed = self.hover;
            return;
        }
        if self.repair {
            self.pointer(cursor, viewport);
            self.pressed = self.hover;
            self.drag = None;
            return;
        }
        if self.hover != Some(Action::BankAmount) {
            self.bank_focus = false;
        }
        self.pressed = self.hover;
        let source = match self.pressed {
            Some(Action::Social(action)) => Some(DragSource::Shortcut {
                from: None,
                binding: crate::hotbar::Binding::Social(action),
            }),
            Some(Action::Hotbar(index)) => {
                self.hotbar.slots[usize::from(index)].map(|binding| DragSource::Shortcut {
                    from: Some(usize::from(index)),
                    binding,
                })
            }
            Some(Action::Item(id)) => self
                .status
                .as_ref()
                .and_then(|s| s.items.iter().find(|i| i.identity == id))
                .cloned()
                .map(DragSource::Owned),
            Some(Action::Offer(kind)) => {
                if let Some(Panel::Shop(npc)) = self.panel {
                    Some(DragSource::Offer { npc, kind })
                } else {
                    None
                }
            }
            Some(Action::Stored(id)) => {
                if let Some(Panel::Warehouse(npc)) = self.panel {
                    self.status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                        .cloned()
                        .map(|item| DragSource::Stored { npc, item })
                } else {
                    None
                }
            }
            _ => None,
        };
        self.drag = source.map(|source| Drag {
            source,
            origin: self.cursor,
            active: false,
            latched: false,
        });
        if let Some(action @ (Action::Music | Action::Sound)) = self.pressed {
            self.volume_at(action, Self::point(cursor, viewport)[0]);
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn cancel_pointer(&mut self) {
        if self.drag.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        if self.pressed.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn hovered(&self) -> bool {
        self.hover.is_some_and(|a| {
            !matches!(
                a,
                Action::Health
                    | Action::Mana
                    | Action::Hotbar(_)
                    | Action::Item(_)
                    | Action::Offer(_)
                    | Action::Stored(_)
                    | Action::SkillTray
                    | Action::TraySkill(_)
                    | Action::TrayPage(_)
            )
        })
    }
    pub fn carrying(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.latched)
    }
    pub fn item_hovered(&self) -> bool {
        matches!(
            self.hover,
            Some(Action::Item(_) | Action::Offer(_) | Action::Stored(_))
        )
    }
    fn tooltip_allowed(&self, action: Action) -> bool {
        if matches!(action, Action::TraySkill(_) | Action::SelectSkill(_)) {
            return true;
        }
        if matches!(action, Action::Entry(_)) {
            return true;
        }
        if let Action::Hotbar(index) = action {
            return matches!(
                self.hotbar.slots[usize::from(index)],
                Some(crate::hotbar::Binding::Consumable(_))
            );
        }
        if matches!(
            action,
            Action::Health | Action::Mana | Action::Xp | Action::Stamina | Action::Experience
        ) {
            return true;
        }
        self.buttons()
            .into_iter()
            .rev()
            .find(|(a, _, _)| *a == action)
            .is_some_and(|(_, rect, _)| rect[1] < 627.0 + (self.height - 768) as f32)
    }
    pub fn right_click(&mut self, cursor: [f32; 2], viewport: [f32; 2]) -> Command {
        self.pointer(cursor, viewport);
        if self.carrying() {
            self.cancel_pointer();
            return Command::None;
        }
        self.cancel_pointer();
        if self.repair {
            self.repair = false;
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        if self.drop_confirmation.is_none()
            && let Some(action) = self.hover
        {
            if let Action::Hotbar(index) = action {
                return self.activate_hotbar(usize::from(index));
            }
            if let Action::Social(action) = action {
                return Command::Social(action);
            }
            if let Action::Offer(kind) = action {
                return self.offer_command(kind);
            }
            // A shop never turns inventory use into a sale. Selling is an
            // explicit drop into the shop; warehouse right-click still stores.
            if let Action::Item(id) = action
                && matches!(self.panel, Some(Panel::Shop(_)))
            {
                return self.item_command(id, None);
            }
            if let Some(command) = self.service_command(action) {
                return command;
            }
            if let Action::Item(id) = action {
                return self.item_command(id, None);
            }
        }
        Command::None
    }
    fn purchase_maximum(&self, p: &crate::purchase::Purchase) -> u32 {
        let Some(s) = &self.status else {
            return 0;
        };
        let Some(item) = self.catalog.items.get(&p.item) else {
            return 0;
        };
        if self
            .catalog
            .shops
            .get(&p.npc)
            .is_none_or(|shop| shop.currency != 1 || !shop.items.contains(&p.item))
        {
            return 0;
        }
        crate::purchase::maximum(
            s.attributes.get(&30).copied().unwrap_or(0),
            item.cp_price,
            s.items.iter().filter(|i| i.slot == 0).count(),
        )
    }
    fn offer_command(&mut self, kind: u32) -> Command {
        if let Some(Panel::Shop(npc)) = self.panel
            && self
                .catalog
                .shops
                .get(&npc)
                .is_some_and(|s| s.currency == 1)
        {
            let p = crate::purchase::Purchase::new(npc, kind);
            if self.purchase_maximum(&p) == 0 {
                return Command::Notice("Not enough CPs or free inventory space.".into());
            }
            self.purchase = Some(p);
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        self.service_command(Action::Offer(kind))
            .unwrap_or(Command::None)
    }
    fn service_command(&self, action: Action) -> Option<Command> {
        let s = self.status.as_ref()?;
        match (self.panel, action) {
            (Some(Panel::Shop(npc)), Action::Offer(kind)) => {
                let shop = self.catalog.shops.get(&npc)?;
                Some(if shop.currency > 1 || !shop.items.contains(&kind) {
                    Command::Notice("This offer is unavailable.".into())
                } else {
                    Command::Shop {
                        revision: s.revision,
                        npc,
                        item: kind,
                        sell: false,
                    }
                })
            }
            (Some(Panel::Shop(npc)), Action::Item(id))
                if s.items.iter().any(|i| i.identity == id && i.slot == 0) =>
            {
                if self.catalog.shops.get(&npc).is_none_or(|s| s.currency != 0) {
                    return Some(Command::Notice("This shop does not buy items.".into()));
                }
                Some(Command::Shop {
                    revision: s.revision,
                    npc,
                    item: id,
                    sell: true,
                })
            }
            (Some(Panel::Warehouse(npc)), Action::Item(id))
                if s.items.iter().any(|i| i.identity == id && i.slot == 0) =>
            {
                Some(Command::Warehouse {
                    revision: s.revision,
                    npc,
                    item: id,
                    action: 1,
                })
            }
            (Some(Panel::Warehouse(npc)), Action::Stored(id))
                if s.warehouse
                    .as_ref()
                    .is_some_and(|w| w.npc == npc && w.items.iter().any(|i| i.identity == id)) =>
            {
                Some(Command::Warehouse {
                    revision: s.revision,
                    npc,
                    item: id,
                    action: 2,
                })
            }
            _ => None,
        }
    }
    fn drag_valid(&self, source: &DragSource) -> bool {
        if let DragSource::Shortcut { from, binding } = source {
            return from.map_or(self.actions_open, |index| {
                self.hotbar.slots.get(index) == Some(&Some(*binding))
            });
        }
        let Some(s) = &self.status else {
            return false;
        };
        match source {
            DragSource::Shortcut { .. } => unreachable!(),
            DragSource::Owned(item) => s
                .items
                .iter()
                .any(|i| i.identity == item.identity && i.raw == item.raw),
            DragSource::Offer { npc, kind } => {
                self.panel == Some(Panel::Shop(*npc))
                    && self
                        .catalog
                        .shops
                        .get(npc)
                        .is_some_and(|shop| shop.items.contains(kind))
            }
            DragSource::Stored { npc, item } => {
                self.panel == Some(Panel::Warehouse(*npc))
                    && s.warehouse.as_ref().is_some_and(|w| {
                        w.npc == *npc
                            && w.items
                                .iter()
                                .any(|i| i.identity == item.identity && i.raw == item.raw)
                    })
            }
        }
    }
    fn item_command(&self, id: u32, target: Option<u8>) -> Command {
        let Some(s) = &self.status else {
            return Command::None;
        };
        let Some(item) = s.items.iter().find(|i| i.identity == id) else {
            return Command::None;
        };
        if item.slot == 0 && crate::item_catalog::slot(item.kind) == 0 {
            let recovery = self.catalog.recovery(item.kind);
            let capacity = self.display_capacities();
            if recovery
                .iter()
                .enumerate()
                .filter(|(_, n)| **n > 0)
                .any(|(i, _)| {
                    s.attributes
                        .get(&[0, 2][i])
                        .zip(capacity[i])
                        .is_some_and(|(current, maximum)| *current >= maximum)
                })
            {
                return Command::None;
            }
        }
        let result = if item.slot != 0 {
            sandbox_net::items::check_unequip(item, &s.items)
                .map(|()| u32::from(item.slot))
                .map_err(|e| e.to_string())
        } else {
            crate::item_catalog::equip_slot(item.kind, s.character.profession, &s.items, target)
                .map_err(|e| e.to_string())
        };
        match result {
            Ok(parameter) => Command::Item {
                revision: s.revision,
                identity: id,
                kind: if item.slot == 0 { 4 } else { 6 },
                parameter,
            },
            Err(error) => Command::Notice(error),
        }
    }
    pub fn release_at(&mut self, floor: bool) -> Command {
        if self
            .drag
            .as_ref()
            .is_some_and(|d| !d.active && !matches!(d.source, DragSource::Shortcut { .. }))
        {
            if let Some(drag) = &mut self.drag {
                drag.active = true;
                drag.latched = true;
            }
            self.pressed = None;
            self.last_item_click = None;
            self.revision = self.revision.wrapping_add(1);
            return Command::None;
        }
        let drag = self.drag.take();
        if let Some(drag) = drag
            && drag.active
        {
            self.pressed = None;
            self.last_item_click = None;
            self.revision = self.revision.wrapping_add(1);
            if let DragSource::Shortcut { from, binding } = drag.source {
                if !self.drag_valid(&DragSource::Shortcut { from, binding }) {
                    return Command::None;
                }
                return self
                    .hotbar
                    .drop_binding(from, binding, self.hotbar_target())
                    .err()
                    .map_or(Command::None, |e| Command::Notice(e.to_string()));
            }
            let Some(s) = &self.status else {
                return Command::None;
            };
            if !self.drag_valid(&drag.source) {
                return Command::None;
            }
            let bag_target = self.inventory
                && inside(self.cursor, [self.width as f32 - 270.0, 0.0, 270.0, 502.0]);
            let item = match drag.source {
                DragSource::Shortcut { .. } => unreachable!(),
                DragSource::Offer { kind, .. } => {
                    return if bag_target {
                        self.offer_command(kind)
                    } else {
                        Command::None
                    };
                }
                DragSource::Stored { item, .. } => {
                    return if bag_target {
                        self.service_command(Action::Stored(item.identity))
                            .unwrap_or(Command::None)
                    } else {
                        Command::None
                    };
                }
                DragSource::Owned(item) => item,
            };
            if item.slot == 0
                && let Some(target) = self.hotbar_target()
            {
                if crate::item_catalog::slot(item.kind) != 0 {
                    return Command::Notice(
                        "Only usable inventory items can be bound here.".into(),
                    );
                }
                return self
                    .hotbar
                    .drop_binding(
                        None,
                        crate::hotbar::Binding::Consumable(item.kind),
                        Some(target),
                    )
                    .err()
                    .map_or(Command::None, |e| Command::Notice(e.to_string()));
            }
            if item.slot == 0
                && inside(self.cursor, [0.0, 65.0, 270.0, 438.0])
                && let Some(command) = self.service_command(Action::Item(item.identity))
            {
                return command;
            }
            if item.slot == 0
                && self.inventory
                && let Some(cell) = crate::inventory_slots::Slots::cell(self.cursor, self.width)
            {
                self.bag.move_to(item.identity, cell);
                return Command::None;
            }
            if item.slot != 0
                && self.inventory
                && self.cursor[0] >= self.width as f32 - 270.0
                && self.cursor[1] < 502.0
            {
                return self.item_command(item.identity, None);
            }
            if self.panel == Some(Panel::Equipment) && item.slot == 0 {
                for (slot, key) in [
                    (1, 1672),
                    (2, 1674),
                    (3, 1678),
                    (4, 1677),
                    (5, 1675),
                    (6, 1673),
                    (7, 1679),
                    (8, 1676),
                    (9, 1680),
                ] {
                    let r = self.rect(&format!("135-{key}"));
                    if inside(self.cursor, [r[0] + 40.0, r[1] + 120.0, r[2], r[3]]) {
                        if slot == 5
                            && !crate::item_catalog::offhand_visible(
                                s.character.profession,
                                &s.items,
                            )
                        {
                            return Command::None;
                        }
                        return self.item_command(item.identity, Some(slot));
                    }
                }
            }
            if floor && item.slot == 0 {
                if !self.catalog.confirm_drop(&item) {
                    return Command::Drop {
                        revision: s.revision,
                        identity: item.identity,
                    };
                }
                self.drop_confirmation = Some((item.identity, s.revision));
            }
            return Command::None;
        }
        self.release()
    }
    pub fn release(&mut self) -> Command {
        let pressed = self.pressed.take();
        self.revision = self.revision.wrapping_add(1);
        match pressed {
            Some(Action::PurchaseConfirm) => return self.accept(),
            Some(Action::PurchaseCancel) => {
                self.purchase = None;
                return Command::None;
            }
            Some(Action::PurchaseAmount) => {
                if let Some(p) = &mut self.purchase {
                    p.select_all = true;
                }
                return Command::None;
            }
            Some(Action::PurchaseMore(n)) => {
                if let Some(p) = &self.purchase {
                    let maximum = self.purchase_maximum(p);
                    let amount = if n == 0 { maximum } else { n };
                    if let Some(p) = &mut self.purchase {
                        p.text = amount.to_string();
                        p.select_all = true;
                    }
                }
                return Command::None;
            }
            _ => {}
        }
        if matches!(pressed, Some(Action::Music | Action::Sound)) {
            return Command::None;
        }
        if pressed != self.hover {
            return Command::None;
        }
        match pressed {
            Some(Action::Entry(Entry::Mall))=>return Command::OpenMall,
            Some(Action::Entry(entry))=>return Command::Notice(match entry {Entry::Help=>"Use the Action panel for poses. Drag actions or usable items onto F1–F10; press the key or right-click a shortcut to activate it.".into(),_=>format!("{} is not available yet.",entry.name())}),
            Some(Action::ShopHelp)=>return Command::Notice("Right-click an item to buy or sell it. You can also drag items between the shop and your inventory.".into()),
            Some(Action::ShopRepair)=>self.repair = !self.repair,
            Some(Action::Actions)=>self.actions_open = !self.actions_open,
            Some(Action::CloseActions)=>self.actions_open=false,
            Some(Action::Social(action))=>return Command::Social(action),
            Some(Action::Hotbar(_))=>{},
            Some(Action::Skills)=>self.panel=if self.panel==Some(Panel::Skills){None}else{Some(Panel::Skills)},
            Some(Action::Proficiencies)=>{self.panel=Some(Panel::Proficiencies);self.skill_category=0;self.skill_page=0;},
            Some(Action::Proficiency(_))=>{},
            Some(Action::SkillTray)=>{self.skills_open = !self.skills_open;if self.skills_open {self.xp_dismissed=false;}},
            Some(Action::SkillCategory(category))=>{self.skill_category=category;self.skill_page=0;},
            Some(Action::TrayPage(category))=>self.tray_pages[usize::from(category)]=self.tray_pages[usize::from(category)].wrapping_add(1),
            Some(Action::SelectSkill(id)|Action::TraySkill(id)) if self.skill_enabled(id)=>{
                self.skills_open=false;
                self.xp_dismissed=true;
                let immediate=self.status.as_ref().and_then(|s|s.skills.iter().find(|s|s.identity==id)).and_then(|s|self.magic.records.get(&(u32::from(id),u32::from(s.level)))).is_some_and(|d|d.category()==1 && d.target_flags()&2!=0);
                if immediate { self.revision=self.revision.wrapping_add(1);return Command::CastSelf(id); }
                self.selected_skill=Some(id);
            },
            Some(Action::SelectSkill(_)|Action::TraySkill(_))=>{},
            Some(Action::SkillPage(next))=>{let count=if self.panel==Some(Panel::Proficiencies){self.proficiency_group().len()}else{self.skill_group(self.skill_category).len()};let pages=count.saturating_sub(1)/6;self.skill_page=if next{(self.skill_page+1).min(pages)}else{self.skill_page.saturating_sub(1)};},
            Some(Action::Shortcuts)=>self.panel=Some(Panel::Shortcuts),
            Some(Action::Binding(index))=>self.binding_edit=Some(usize::from(index)),
            Some(Action::ResetBindings)=>{self.preferences.bindings = *b"ICEOR";self.binding_edit=None;},
            Some(Action::ClearChat)=>self.chat_after=self.status.as_ref().and_then(|s|s.messages.last()).map_or(0,|m|m.0),
            Some(Action::BankAmount)=>self.bank_focus=true,
            Some(Action::DepositMoney|Action::WithdrawMoney)=>{
                self.bank_focus=false;
                if let Some(Panel::Warehouse(npc))=self.panel {
                    if let Ok(amount)=self.bank_amount.parse::<u32>() && amount>0 {return Command::Bank {npc,amount,withdraw:pressed==Some(Action::WithdrawMoney)};}
                    return Command::Notice("Enter a positive silver amount.".into());
                }
            },
            Some(Action::Stored(id))=>self.selected_stored=Some(id),
            Some(Action::CancelDrop)=>self.drop_confirmation=None,
            Some(Action::ConfirmDrop)=>{if let Some((identity,revision))=self.drop_confirmation.take() {return Command::Drop {revision,identity};}},
            Some(Action::Inventory)=>{self.inventory = !self.inventory;self.selected_item=None;},
            Some(Action::Offer(id))=>self.selected_offer=Some(id),
            Some(Action::ShopPrevious)=>self.shop_page=self.shop_page.saturating_sub(1),
            Some(Action::ShopNext)=>{let count=match self.panel {Some(Panel::Shop(id))=>self.catalog.shops.get(&id).map_or(0,|s|s.items.len()),Some(Panel::Warehouse(id))=>self.status.as_ref().and_then(|s|s.warehouse.as_ref()).filter(|w|w.npc==id).map_or(0,|w|w.items.len()),_=>0};self.shop_page=(self.shop_page+1).min(count.saturating_sub(1)/20);},
            Some(Action::Equipment)=>self.panel=Some(Panel::Equipment),
            Some(Action::Item(id))=> {
                if self.repair && let Some(Panel::Shop(npc))=self.panel && let Some(s)=&self.status {
                    return Command::Repair {revision:s.revision,npc,item:id};
                }
                let now=std::time::Instant::now();
                let double=self.last_item_click.is_some_and(|(old,time)|old==id && now.duration_since(time)<std::time::Duration::from_millis(400));
                self.last_item_click=Some((id,now));
                self.selected_item=None;
                if double {
                    self.last_item_click=None;
                    return self.item_command(id,None);
                }
            },
            Some(Action::Allocate(index))=>{
                if self.available_points()==0 {return Command::Notice("No unreserved attribute points.".into());}
                if let Some(s)=&self.status {
                    if s.attributes.get(&11).copied().unwrap_or(0)==0 {return Command::Notice("No free attribute points.".into());}
                    let mut points=[0;4];points[usize::from(index)]=1;
                    return Command::Allocate {revision:s.revision,points};
                }
            },
            Some(Action::Status)=>{self.panel=if self.panel==Some(Panel::Status){None}else{Some(Panel::Status)};},
            Some(Action::Settings)=>{self.panel=if self.panel==Some(Panel::Settings){None}else{Some(Panel::Settings)};},
            Some(Action::Close|Action::CloseTop)=>{self.panel=None;self.repair=false;},
            Some(Action::Base)=>self.details=false,Some(Action::RoleTab)=>{self.details=false;self.panel=Some(Panel::Status);},Some(Action::Details)=>self.details=true,
            Some(Action::Name)=>self.preferences.show_names = !self.preferences.show_names,
            Some(Action::Counter)=>return Command::Notice("The kill counter is not available yet.".into()),
            Some(Action::Exit)=>return Command::Exit,
            Some(Action::Window800)=>return Command::Resize([800,600]),Some(Action::Window1024)=>return Command::Resize([1024,768]),Some(Action::Fullscreen|Action::FullscreenAlt)=>return Command::Fullscreen,
            Some(Action::FullShadow)=>return Command::Notice("Full shadows are not available yet.".into()),
            Some(Action::Help)=>return Command::Notice("Status shows values received from the server. Music and Sound adjust volume; Show Name toggles world names. Click outside a window to continue moving.".into()),
            Some(Action::BattlePower)=>self.battle_power = !self.battle_power,
            Some(Action::CloseBattlePower)=>self.battle_power=false,
            Some(Action::BattleHelp)=>return Command::Notice("Battle power combines your level, rebirths, equipment quality, sockets, Super gems, upgrades and supported bonuses.".into()),
            Some(Action::Unavailable(name))=>return Command::Notice(format!("{name} is not available yet.")),
            _=>{}
        }
        Command::None
    }
    pub fn close(&mut self) -> bool {
        if self.purchase.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        self.repair = false;
        if self.carrying() {
            self.cancel_pointer();
            return true;
        }
        self.drag = None;
        self.last_item_click = None;
        self.binding_edit = None;
        if self.actions_open {
            self.actions_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.skills_open {
            self.skills_open = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.battle_power {
            self.battle_power = false;
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        if self.drop_confirmation.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
            return true;
        }
        let was = self.panel.take().is_some() | self.inventory;
        self.inventory = false;
        self.selected_item = None;
        if was {
            self.pressed = None;
            self.revision = self.revision.wrapping_add(1);
        }
        was
    }
    pub fn shortcut(&mut self, key: u8) -> Option<Command> {
        if !key.is_ascii_uppercase() {
            return None;
        }
        if let Some(index) = self.binding_edit.take() {
            let previous = self.preferences.bindings[index];
            if let Some(other) = self.preferences.bindings.iter().position(|b| *b == key) {
                self.preferences.bindings[other] = previous;
            }
            self.preferences.bindings[index] = key;
            self.revision = self.revision.wrapping_add(1);
            return Some(Command::None);
        }
        let index = self.preferences.bindings.iter().position(|b| *b == key)?;
        if index == 4 {
            return Some(Command::WalkRun);
        }
        self.revision = self.revision.wrapping_add(1);
        match index {
            0 => self.inventory = !self.inventory,
            1 => {
                self.panel = if self.panel == Some(Panel::Status) {
                    None
                } else {
                    Some(Panel::Status)
                }
            }
            2 => {
                self.panel = if self.panel == Some(Panel::Equipment) {
                    None
                } else {
                    Some(Panel::Equipment)
                }
            }
            3 => {
                self.panel = if self.panel == Some(Panel::Settings) {
                    None
                } else {
                    Some(Panel::Settings)
                }
            }
            _ => {}
        }
        Some(Command::None)
    }
    pub fn modal(&self) -> bool {
        self.drop_confirmation.is_some() || self.purchase.is_some()
    }
    pub fn accept(&mut self) -> Command {
        if let Some(p) = &self.purchase {
            let Some(quantity) = p.amount().filter(|n| *n <= self.purchase_maximum(p)) else {
                return Command::Notice(
                    "Please enter an amount within your CP and inventory limit.".into(),
                );
            };
            self.revision = self.revision.wrapping_add(1);
            if !p.confirm {
                if let Some(p) = &mut self.purchase {
                    p.confirm = true;
                }
                return Command::None;
            }
            let p = self.purchase.take().expect("Validated purchase");
            return self
                .status
                .as_ref()
                .map_or(Command::None, |s| Command::Purchase {
                    revision: s.revision,
                    npc: p.npc,
                    item: p.item,
                    quantity,
                });
        }
        if let Some((identity, revision)) = self.drop_confirmation.take() {
            self.revision = self.revision.wrapping_add(1);
            Command::Drop { revision, identity }
        } else {
            Command::None
        }
    }
    pub fn shop(&mut self, id: u32, assets: &mut Assets) -> bool {
        self.repair = false;
        let Some(shop) = self.catalog.shops.get(&id) else {
            return false;
        };
        let items = shop.items.clone();
        self.catalog.prepare(assets, items);
        self.panel = Some(Panel::Shop(id));
        self.inventory = true;
        self.shop_page = 0;
        self.selected_offer = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
        true
    }
    pub fn repair_cursor(&self) -> bool {
        self.repair
            && matches!(self.panel, Some(Panel::Shop(_)))
            && matches!(self.hover, Some(Action::Item(_)))
    }
    pub fn service(&self) -> Option<u32> {
        if self.panel == Some(Panel::Shop(sandbox_net::items::MALL_ID)) {
            return None;
        }
        if let Some(Panel::Shop(id) | Panel::Warehouse(id)) = self.panel {
            Some(id)
        } else {
            None
        }
    }
    pub fn warehouse(&mut self, id: u32) {
        self.bank_amount.clear();
        self.bank_focus = false;
        self.panel = Some(Panel::Warehouse(id));
        self.inventory = true;
        self.shop_page = 0;
        self.selected_stored = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn editing(&self) -> bool {
        self.purchase.as_ref().is_some_and(|p| !p.confirm)
            || self.bank_focus && matches!(self.panel, Some(Panel::Warehouse(_)))
    }
    pub fn bank_text(&mut self, text: &str, backspace: bool) {
        if let Some(p) = &mut self.purchase {
            p.edit(text, backspace);
            self.revision = self.revision.wrapping_add(1);
            return;
        }
        if backspace {
            self.bank_amount.pop();
        } else if text.bytes().all(|c| c.is_ascii_digit())
            && self.bank_amount.len() + text.len() <= 10
        {
            self.bank_amount.push_str(text);
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn update(&mut self, status: sandbox_net::state::Snapshot) {
        if self
            .selected_skill
            .is_some_and(|id| !self.skill_enabled_for(&status, id))
        {
            self.selected_skill = None;
            self.revision = self.revision.wrapping_add(1);
        }
        let xp = |s: &sandbox_net::state::Snapshot| {
            s.attributes.get(&26).is_some_and(|flags| flags & 16 != 0)
        };
        if !xp(&status) || self.status.as_ref().is_none_or(|old| !xp(old)) {
            self.xp_dismissed = false;
        }
        if self
            .status
            .as_ref()
            .is_some_and(|old| old.character.identity != status.character.identity)
        {
            self.purchase = None;
        }
        self.bag.sync(
            status
                .items
                .iter()
                .filter(|i| i.slot == 0)
                .map(|i| i.identity),
        );
        if self.drag.as_ref().is_some_and(|d| match &d.source {
            DragSource::Owned(item) => !status
                .items
                .iter()
                .any(|i| i.identity == item.identity && i.raw == item.raw),
            DragSource::Stored { npc, item } => !status.warehouse.as_ref().is_some_and(|w| {
                w.npc == *npc
                    && w.items
                        .iter()
                        .any(|i| i.identity == item.identity && i.raw == item.raw)
            }),
            _ => !self.drag_valid(&d.source),
        }) {
            self.drag = None;
            self.pressed = None;
        }
        if self
            .allocation
            .as_ref()
            .is_some_and(|a| a.acknowledged(status.attributes.get(&11).copied()))
        {
            self.allocation = None;
            self.revision = self.revision.wrapping_add(1);
        }
        for choice in [&mut self.selected_item, &mut self.drop_confirmation] {
            if let Some((id, _)) = *choice {
                let unchanged = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id))
                    .zip(status.items.iter().find(|i| i.identity == id))
                    .is_some_and(|(a, b)| a.raw == b.raw);
                *choice = unchanged.then_some((id, status.revision));
            }
        }
        let changed = self.status.as_ref().is_none_or(|old| {
            if old
                .items
                .iter()
                .filter(|i| [4, 5].contains(&i.slot))
                .map(|i| (i.identity, i.kind, i.slot))
                .ne(status
                    .items
                    .iter()
                    .filter(|i| [4, 5].contains(&i.slot))
                    .map(|i| (i.identity, i.kind, i.slot)))
            {
                return true;
            }
            if old.skills != status.skills
                || old.proficiencies != status.proficiencies
                || old.xp_started != status.xp_started
                || old.xp_active_started != status.xp_active_started
                || old.attributes.get(&26) != status.attributes.get(&26)
            {
                return true;
            }
            if self
                .hotbar
                .slots
                .iter()
                .any(|b| matches!(b, Some(crate::hotbar::Binding::Consumable(_))))
                && old
                    .items
                    .iter()
                    .map(|i| (&i.identity, &i.kind, &i.slot, &i.raw))
                    .ne(status
                        .items
                        .iter()
                        .map(|i| (&i.identity, &i.kind, &i.slot, &i.raw)))
            {
                return true;
            }
            if old.messages != status.messages {
                return true;
            }
            if old.revision != status.revision && (self.inventory || self.panel.is_some()) {
                return true;
            }
            if (self.panel == Some(Panel::Status) || self.battle_power)
                && sandbox_net::battle_power::calculate(old)
                    != sandbox_net::battle_power::calculate(&status)
            {
                return true;
            }
            if self.vitals.maxima(old) != self.vitals.maxima(&status) {
                return true;
            }
            let keys: &[u32] = if self.panel == Some(Panel::Status) {
                &[0, 1, 2, 3, 5, 6, 7, 9, 11, 13, 14, 15, 16, 17, 28]
            } else {
                &[0, 1, 2, 3, 5, 9, 13, 28]
            };
            keys.iter()
                .any(|key| old.attributes.get(key) != status.attributes.get(key))
                || self.panel == Some(Panel::Status)
                    && (old.character.name != status.character.name
                        || old.character.mate != status.character.mate)
        });
        self.status = Some(status);
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn clear(&mut self) {
        self.xp_dismissed = false;
        self.skills_open = false;
        self.tray_pages = [0; 3];
        self.selected_skill = None;
        self.skill_page = 0;
        self.hotbar = crate::hotbar::Bar::default();
        self.actions_open = false;
        self.bag = crate::inventory_slots::Slots::default();
        self.last_item_click = None;
        self.battle_power = false;
        self.chat_after = 0;
        self.bank_focus = false;
        self.binding_edit = None;
        self.allocation = None;
        self.drop_confirmation = None;
        self.status = None;
        self.close();
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn allocation_sent(&mut self, points: [u8; 4]) {
        if let Some(pending) = &mut self.allocation {
            pending.reserve(points);
            self.revision = self.revision.wrapping_add(1);
            return;
        }
        if let Some(s) = &self.status {
            let expected = [16, 17, 15, 14, 11].map(|k| s.attributes.get(&k).copied().unwrap_or(0));
            let mut allocation = Allocation { expected };
            allocation.reserve(points);
            self.allocation = Some(allocation);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn save(&self) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(
            &serde_json::json!({"bindings":self.preferences.bindings,"music":self.preferences.music,"sound":self.preferences.sound,"show_names":self.preferences.show_names,"counter":self.preferences.counter}),
        )?;
        std::fs::write(&self.prefs_path, bytes)?;
        Ok(())
    }
    pub fn export_input_checks(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Input check needs a recorded character")?;
        let original_bag = self.bag.clone();
        // Exercise a silent legacy server without opening a socket or editing
        // the recorded snapshot's authoritative attributes.
        let mut allocation_fixture = original.clone();
        allocation_fixture.attributes.insert(11, 23);
        self.update(allocation_fixture.clone());
        self.allocation_sent([1, 0, 0, 0]);
        if self.available_points() != 22 || self.status.as_ref().unwrap().attributes[&11] != 23 {
            return Err("Allocation did not reserve only the submitted point".into());
        }
        self.allocation_sent([0, 1, 0, 0]);
        if self.available_points() != 21 {
            return Err("Repeated allocation lost its reservation".into());
        }
        allocation_fixture.attributes.insert(11, 21);
        self.update(allocation_fixture);
        if self.allocation.is_some() {
            return Err("Free-point acknowledgement did not settle allocation".into());
        }
        self.update(original.clone());
        self.bag = original_bag.clone();
        if !original
            .items
            .iter()
            .any(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 0)
            || !original
                .items
                .iter()
                .any(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 4)
            || !original.items.iter().any(|i| i.slot == 4)
            || !original.items.iter().any(|i| i.slot == 5)
        {
            std::fs::write(directory.join("item-input-checks.json"),br#"{"schema":1,"applicable":false,"reason":"Fixture needs a usable item, spare weapon and both weapon slots"}"#)?;
            return Ok(());
        }
        self.panel = Some(Panel::Equipment);
        self.inventory = true;
        self.hover = None;
        self.pressed = None;
        self.drop_confirmation = None;
        self.revision = self.revision.wrapping_add(1);
        let viewport = [self.width as f32, self.height as f32];
        let point = |view: &Self, id| -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == Action::Item(id))
                .ok_or("Recorded input item has no control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, Action::Item(id), r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        };
        let usable = original
            .items
            .iter()
            .find(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 0)
            .ok_or("Input fixture lacks usable inventory item")?
            .clone();
        let use_point = point(self, usable.identity)?;
        self.pointer(use_point, viewport);
        self.press(use_point, viewport);
        if !matches!(self.release_at(false), Command::None) || self.selected_item.is_some() {
            return Err("An ordinary left-click selected or used the inventory item".into());
        }
        if !self.carrying() || self.hovered() {
            return Err("Inventory click did not lift the item with a normal cursor".into());
        }
        self.last_item_click = None;
        // Moving a bag item swaps cells locally and never sends an item action.
        let source_cell = self
            .bag
            .0
            .iter()
            .position(|id| *id == Some(usable.identity))
            .unwrap();
        let target_cell = (source_cell + 1) % 40;
        let previous_target = self.bag.0[target_cell];
        let target = [
            self.width as f32 - 242.0 + (target_cell % 5) as f32 * 43.0 + 20.0,
            28.0 + (target_cell / 5) as f32 * 43.0 + 20.0,
        ];
        self.press(use_point, viewport);
        self.pointer(target, viewport);
        if !matches!(self.release_at(false), Command::None)
            || self.bag.0[target_cell] != Some(usable.identity)
            || self.bag.0[source_cell] != previous_target
        {
            return Err("Bag-to-bag drag did not swap the presentation cells".into());
        }
        self.bag = original_bag.clone();
        if !matches!(self.right_click(use_point,viewport),Command::Item{identity,kind:4,parameter:0,..} if identity==usable.identity)
        {
            return Err("Right-click did not dispatch native use".into());
        }
        let weapon = original
            .items
            .iter()
            .find(|i| i.slot == 0 && crate::item_catalog::slot(i.kind) == 4)
            .ok_or("Input fixture lacks inventory weapon")?
            .clone();
        let start = point(self, weapon.identity)?;
        self.pointer(start, viewport);
        self.press(start, viewport);
        let r = self.rect("135-1677");
        let target = [40.0 + r[0] + r[2] * 0.5, 120.0 + r[1] + r[3] * 0.5];
        self.pointer(target, viewport);
        if !matches!(self.release_at(false),Command::Item{identity,kind:4,parameter:4,..} if identity==weapon.identity)
        {
            return Err("Dragging to main hand did not dispatch native equip".into());
        }
        self.pointer(start, viewport);
        self.press(start, viewport);
        let floor = [600.0, 420.0];
        self.pointer(floor, viewport);
        self.render(character)
            .0
            .save(directory.join("synthetic-item-drag.png"))?;
        if !matches!(self.release_at(true), Command::None)
            || self.drop_confirmation.map(|c| c.0) != Some(weapon.identity)
        {
            return Err("Floor drag did not request drop confirmation".into());
        }
        self.render(character)
            .0
            .save(directory.join("synthetic-drag-drop-confirmation.png"))?;
        self.drop_confirmation = None;
        let main = original
            .items
            .iter()
            .find(|i| i.slot == 4)
            .ok_or("Input fixture lacks main hand")?;
        let main_point = point(self, main.identity)?;
        if original.items.iter().any(|i| i.slot == 5)
            && !matches!(self.right_click(main_point, viewport), Command::Notice(_))
        {
            return Err("Main-hand unequip ignored occupied off hand".into());
        }
        self.pointer(start, viewport);
        self.press(start, viewport);
        self.pointer(floor, viewport);
        let mut changed = original.clone();
        changed.items.retain(|i| i.identity != weapon.identity);
        changed.revision = changed.revision.wrapping_add(1);
        self.update(changed);
        if self.drag.is_some() || !matches!(self.release_at(true), Command::None) {
            return Err("A stale drag survived an item removal".into());
        }
        self.status = Some(original);
        self.bag = original_bag;
        self.panel = None;
        self.inventory = false;
        self.hover = None;
        self.pressed = None;
        self.drag = None;
        self.selected_item = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("item-input-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"schema":1,"source":"recorded-native-snapshot","socketsOpened":false,"livePlayerChanged":false,"rightClickUse":true,"dragEquip":true,"dragDropConfirmation":true,"unequipOrder":true,"staleDragCancelled":true,"leftClickDoesNotSelect":true,"bagDragSwaps":true,"repeatedAllocationReservation":true,"partialAttributeAcknowledgement":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_interaction_checks(
        &mut self,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Interaction checks need a recorded snapshot")?;
        let bag = self.bag.clone();
        let viewport = [self.width as f32, self.height as f32];
        fn center(view: &View, action: Action) -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == action)
                .ok_or("Missing interaction control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, action, r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        }
        fn drag(
            view: &mut View,
            source: Action,
            target: [f32; 2],
            viewport: [f32; 2],
        ) -> Result<Command> {
            let from = center(view, source)?;
            view.pointer(from, viewport);
            view.press(from, viewport);
            view.pointer(target, viewport);
            Ok(view.release_at(false))
        }
        self.panel = Some(Panel::Status);
        self.details = false;
        self.inventory = false;
        let mut attributes = original.clone();
        attributes.attributes.insert(11, 23);
        let strength = attributes.attributes.get(&16).copied().unwrap_or(0);
        self.update(attributes);
        for spent in 0..23 {
            self.pressed = Some(Action::Allocate(0));
            self.hover = self.pressed;
            if !matches!(
                self.release(),
                Command::Allocate {
                    points: [1, 0, 0, 0],
                    ..
                }
            ) {
                return Err("Allocation blocked despite available points".into());
            }
            self.allocation_sent([1, 0, 0, 0]);
            if self.value(11) != (22 - spent).to_string()
                || self.value(16) != (strength + spent + 1).to_string()
                || self.status.as_ref().unwrap().attributes[&11] != 23
            {
                return Err("Allocation prediction changed confirmed data or lost a click".into());
            }
        }
        if self
            .content_buttons()
            .iter()
            .any(|(a, _, _)| matches!(a, Action::Allocate(_)))
        {
            return Err("Allocation controls exceeded the free-point budget".into());
        }
        self.allocation = None;
        self.update(original.clone());
        let owned = original
            .items
            .iter()
            .find(|i| i.slot == 0)
            .ok_or("Interaction fixture needs an inventory item")?
            .clone();
        let (npc, offer) = self
            .catalog
            .shops
            .iter()
            .find(|(_, s)| s.currency == 0 && !s.items.is_empty())
            .map(|(id, s)| (*id, s.items[0]))
            .ok_or("No native silver shop")?;
        self.panel = Some(Panel::Shop(npc));
        self.inventory = true;
        let point = center(self, Action::Offer(offer))?;
        if !matches!(self.right_click(point,viewport),Command::Shop{sell:false,item,..} if item==offer)
        {
            return Err("Shop right-click did not buy".into());
        }
        let point = center(self, Action::Item(owned.identity))?;
        if matches!(
            self.right_click(point, viewport),
            Command::Shop { sell: true, .. }
        ) {
            return Err("Shop right-click sold an inventory item".into());
        }
        self.render(character)
            .0
            .save(directory.join("inventory-sale-tooltip.png"))?;
        let bag_target = [self.width as f32 - 200.0, 220.0];
        if !matches!(
            drag(self, Action::Offer(offer), bag_target, viewport)?,
            Command::Shop { sell: false, .. }
        ) {
            return Err("Shop-to-bag drag did not buy".into());
        }
        if !matches!(
            drag(self, Action::Item(owned.identity), [80.0, 270.0], viewport)?,
            Command::Shop { sell: true, .. }
        ) {
            return Err("Bag-to-shop drag did not sell".into());
        }
        let mut warehouse = original.clone();
        let mut raw = vec![0; 24];
        raw[..4].copy_from_slice(&0x7fff_0001_u32.to_le_bytes());
        raw[4..8].copy_from_slice(&owned.kind.to_le_bytes());
        raw[23] = 3;
        warehouse.warehouse = Some(sandbox_net::warehouse::Warehouse {
            npc: 8,
            balance: Some(0),
            items: vec![sandbox_net::warehouse::Item {
                identity: 0x7fff_0001,
                kind: owned.kind,
                raw,
            }],
            ready: true,
            raw: Vec::new(),
        });
        self.update(warehouse.clone());
        self.panel = Some(Panel::Warehouse(8));
        let point = center(self, Action::Item(owned.identity))?;
        if !matches!(
            self.right_click(point, viewport),
            Command::Warehouse { action: 1, .. }
        ) {
            return Err("Warehouse right-click did not store".into());
        }
        let point = center(self, Action::Stored(0x7fff_0001))?;
        if !matches!(
            self.right_click(point, viewport),
            Command::Warehouse { action: 2, .. }
        ) {
            return Err("Warehouse right-click did not withdraw".into());
        }
        if !matches!(
            drag(self, Action::Item(owned.identity), [80.0, 270.0], viewport)?,
            Command::Warehouse { action: 1, .. }
        ) {
            return Err("Bag-to-warehouse drag did not store".into());
        }
        if !matches!(
            drag(self, Action::Stored(0x7fff_0001), bag_target, viewport)?,
            Command::Warehouse { action: 2, .. }
        ) {
            return Err("Warehouse-to-bag drag did not withdraw".into());
        }
        self.pointer(point, viewport);
        self.press(point, viewport);
        self.pointer(bag_target, viewport);
        warehouse.warehouse.as_mut().unwrap().items.clear();
        self.update(warehouse);
        if self.drag.is_some() || !matches!(self.release_at(false), Command::None) {
            return Err("Removed warehouse item survived a drag".into());
        }
        self.update(original);
        self.bag = bag;
        self.panel = None;
        self.inventory = false;
        self.drag = None;
        self.hover = None;
        self.pressed = None;
        for (name, action) in [
            ("status", Action::Status),
            ("items", Action::Inventory),
            ("friends", Action::Unavailable("Friends")),
            ("chat-emotes", Action::Unavailable("Chat emoticons")),
        ] {
            let point = center(self, action)?;
            self.pointer(point, viewport);
            self.render(character);
            if self.foreground.is_some() {
                return Err("A bottom-panel button still shows a tooltip".into());
            }
            self.render(character)
                .0
                .save(directory.join(format!("hud-{name}-hover.png")))?;
        }
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("interaction-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticWarehouse":true,"syntheticAllocation":true,"all23PointsWithoutWaiting":true,"shopRightClickAndDrag":true,"warehouseRightClickAndDrag":true,"staleWarehouseDragCancelled":true,"footerButtonTooltipsDisabled":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_hotbar_checks(
        &mut self,
        assets: &mut Assets,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Shortcut check needs a recorded character")?;
        let bar = self.hotbar.clone();
        let bag = self.bag.clone();
        self.hotbar = crate::hotbar::Bar::default();
        self.panel = None;
        self.inventory = true;
        self.actions_open = false;
        let viewport = [self.width as f32, self.height as f32];
        fn point(view: &View, action: Action) -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == action)
                .ok_or("Missing shortcut test control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, action, r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        }
        fn drag(
            view: &mut View,
            source: Action,
            target: Action,
            viewport: [f32; 2],
        ) -> Result<Command> {
            let from = point(view, source)?;
            let to = point(view, target)?;
            view.pointer(from, viewport);
            view.press(from, viewport);
            if !view.pointer_captured() {
                return Err("Held shortcut drag lost mouse capture".into());
            }
            view.pointer(to, viewport);
            Ok(view.release_at(false))
        }
        let open = point(self, Action::Actions)?;
        self.pointer(open, viewport);
        self.press(open, viewport);
        self.release_at(false);
        if !self.actions_open {
            return Err("Action button did not open the native panel".into());
        }
        for (index, action) in sandbox_net::social::Social::ALL.into_iter().enumerate() {
            let p = point(self, Action::Social(action))?;
            self.pointer(p, viewport);
            if !self.hovered() {
                return Err("Action panel button lost its pointing-hand cursor".into());
            }
            self.press(p, viewport);
            if !matches!(self.release_at(false),Command::Social(a) if a==action) {
                return Err("Action panel click did not perform its action".into());
            }
            if !matches!(
                drag(
                    self,
                    Action::Social(action),
                    Action::Hotbar(index as u8),
                    viewport
                )?,
                Command::None
            ) {
                return Err("Binding a social action sent a gameplay command".into());
            }
            if !matches!(self.activate_hotbar(index),Command::Social(a) if a==action) {
                return Err("Function-key binding resolved the wrong social action".into());
            }
            let p = point(self, Action::Hotbar(index as u8))?;
            self.pointer(p, viewport);
            if self.hovered() {
                return Err("Shortcut cell changed the normal cursor".into());
            }
            if !matches!(self.right_click(p,viewport),Command::Social(a) if a==action) {
                return Err("Right-click shortcut did not perform its action".into());
            }
        }
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("actions-and-hotbar.png"))?;
        if !matches!(
            drag(self, Action::Hotbar(0), Action::Hotbar(9), viewport)?,
            Command::None
        ) || self.hotbar.slots[0]
            != Some(crate::hotbar::Binding::Social(
                sandbox_net::social::Social::Sit,
            ))
        {
            return Err("Shortcut swapping failed".into());
        }
        let mut fixture = original.clone();
        fixture.attributes.insert(0, 1);
        fixture.revision = fixture.revision.wrapping_add(1);
        for id in [0x7ffe0001_u32, 0x7ffe0002] {
            let mut raw = [0; 44];
            raw[..2].copy_from_slice(&44_u16.to_le_bytes());
            raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
            raw[4..8].copy_from_slice(&id.to_le_bytes());
            raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
            raw[12] = 1;
            raw[14] = 1;
            raw[16] = 1;
            fixture
                .items
                .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        }
        self.update(fixture.clone());
        self.catalog.prepare(assets, [1000000]);
        if !matches!(
            drag(self, Action::Item(0x7ffe0001), Action::Hotbar(1), viewport)?,
            Command::None
        ) {
            return Err("Binding a consumable sent an item transaction".into());
        }
        if !matches!(
            self.activate_hotbar(1),
            Command::Item {
                identity: 0x7ffe0001,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Consumable shortcut did not use an owned inventory identity".into());
        }
        let p = point(self, Action::Hotbar(1))?;
        if !matches!(
            self.right_click(p, viewport),
            Command::Item {
                identity: 0x7ffe0001,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Consumable shortcut right-click did not dispatch use".into());
        }
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("synthetic-consumable-hotbar.png"))?;
        let base = self.render(character).0.clone();
        for frame in 0..9 {
            let r = self.activation_rect(1, frame);
            let mut image = base.clone();
            image::imageops::overlay(
                &mut image,
                &self.art["ItemUse"][frame],
                r[0].round() as i64,
                r[1].round() as i64,
            );
            image.save(directory.join(format!("hotbar-use-{frame}.png")))?;
        }
        let mana = self
            .catalog
            .items
            .keys()
            .copied()
            .filter(|kind| {
                let recovery = self.catalog.recovery(*kind);
                recovery[1] > 0 && recovery[0] == 0
            })
            .min()
            .ok_or("Missing native mana item metadata")?;
        let mut full = fixture.clone();
        full.attributes
            .extend([(0, 100), (1, 100), (2, 10), (3, 10)]);
        let mut raw = full
            .items
            .iter()
            .find(|i| i.identity == 0x7ffe0001)
            .unwrap()
            .raw;
        raw[4..8].copy_from_slice(&0x7ffe0003_u32.to_le_bytes());
        raw[8..12].copy_from_slice(&mana.to_le_bytes());
        full.items
            .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        full.revision = full.revision.wrapping_add(100);
        self.update(full);
        self.hotbar.slots[2] = Some(crate::hotbar::Binding::Consumable(mana));
        let previous_effect = self.activation;
        for index in [1, 2] {
            let p = point(self, Action::Hotbar(index as u8))?;
            if !matches!(self.activate_hotbar(index), Command::None)
                || !matches!(self.right_click(p, viewport), Command::None)
                || self.activation != previous_effect
            {
                return Err(
                    "Full HP/mana potion must send no command, notice or new effect".into(),
                );
            }
        }
        self.update(fixture.clone());
        fixture.items.retain(|i| i.identity != 0x7ffe0001);
        fixture.revision = fixture.revision.wrapping_add(1);
        self.update(fixture.clone());
        if !matches!(
            self.activate_hotbar(1),
            Command::Item {
                identity: 0x7ffe0002,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Shortcut retained the consumed identity".into());
        }
        fixture.items.retain(|i| i.identity != 0x7ffe0002);
        fixture.revision = fixture.revision.wrapping_add(1);
        self.update(fixture);
        if !matches!(self.activate_hotbar(1), Command::None) {
            return Err("An exhausted consumable shortcut sent an item request".into());
        }
        if !self.close() || self.actions_open {
            return Err("Escape did not close the action panel".into());
        }
        self.update(original);
        self.hotbar = bar;
        self.bag = bag;
        self.panel = None;
        self.inventory = false;
        self.drag = None;
        self.hover = None;
        self.pressed = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("hotbar-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticConsumables":true,"allTenActionButtons":true,"dragActionsToAllTenSlots":true,"heldDragCapture":true,"keyboardAndRightClickDispatch":true,"shortcutNormalCursor":true,"actionPanelPointingHand":true,"shortcutSwap":true,"consumableUsesCurrentOwnedIdentity":true,"exhaustedConsumableSendsNothing":true,"fullHealthAndManaSilent":true,"originalItemUseFrames":9,"itemUseFrameMilliseconds":50,"escapeClosesActions":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_shop_checks(
        &mut self,
        assets: &mut Assets,
        directory: &std::path::Path,
        character: &Character,
    ) -> Result<()> {
        let original = self
            .status
            .clone()
            .ok_or("Shop check needs a recorded snapshot")?;
        fn point(view: &View, action: Action) -> Result<[f32; 2]> {
            let (_, r, _) = view
                .buttons()
                .into_iter()
                .find(|(a, _, _)| *a == action)
                .ok_or("Missing native shop control")?;
            let r = placed_rect(view.panel, view.inventory, view.width, action, r);
            Ok([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5])
        }
        fn click(view: &mut View, action: Action) -> Result<Command> {
            let p = point(view, action)?;
            let v = [view.width as f32, view.height as f32];
            view.pointer(p, v);
            view.press(p, v);
            Ok(view.release_at(false))
        }
        self.panel = Some(Panel::Shop(3));
        self.inventory = true;
        self.repair = false;
        for entry in Entry::ALL {
            let p = point(self, Action::Entry(entry))?;
            self.pointer(p, [self.width as f32, self.height as f32]);
            if self.hover != Some(Action::Entry(entry)) || !self.hovered() {
                return Err("Above-chat entry has wrong placement or cursor".into());
            }
        }
        for (action, art) in [
            (Action::ShopPrevious, "Button203"),
            (Action::ShopNext, "Button204"),
            (Action::Close, "Button121"),
            (Action::ShopHelp, "Button444"),
            (Action::ShopRepair, "Button110"),
        ] {
            if !self
                .buttons()
                .iter()
                .any(|(a, _, key)| *a == action && *key == art)
            {
                return Err("Shop uses non-native control artwork".into());
            }
        }
        let offer = self
            .catalog
            .shops
            .get(&3)
            .and_then(|s| s.items.first())
            .copied()
            .ok_or("Shop offers missing")?;
        self.pointer(
            point(self, Action::Offer(offer))?,
            [self.width as f32, self.height as f32],
        );
        if !self.item_hovered() || self.hovered() {
            return Err("Shop offer must retain the normal cursor".into());
        }
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("shop-native-controls.png"))?;
        let mut fixture = original.clone();
        let mut raw = original
            .items
            .iter()
            .find(|i| crate::item_catalog::slot(i.kind) > 0)
            .ok_or("Missing equipment sample")?
            .raw;
        raw[4..8].copy_from_slice(&0x7ffd0001_u32.to_le_bytes());
        raw[12..14].copy_from_slice(&50_u16.to_le_bytes());
        raw[14..16].copy_from_slice(&100_u16.to_le_bytes());
        raw[18] = 0;
        fixture
            .items
            .push(sandbox_net::packet::ItemInfo::decode(&raw)?);
        fixture.revision = fixture.revision.wrapping_add(1);
        self.update(fixture);
        click(self, Action::ShopRepair)?;
        let p = point(self, Action::Item(0x7ffd0001))?;
        self.pointer(p, [self.width as f32, self.height as f32]);
        if !self.repair_cursor()
            || !matches!(
                click(self, Action::Item(0x7ffd0001))?,
                Command::Repair {
                    npc: 3,
                    item: 0x7ffd0001,
                    ..
                }
            )
        {
            return Err("Repair mode/cursor/dispatch failed".into());
        }
        if !matches!(
            self.right_click(p, [self.width as f32, self.height as f32]),
            Command::None
        ) || self.repair
        {
            return Err("Right-click did not cancel repair without using an item".into());
        }
        click(self, Action::Close)?;
        if self.panel.is_some() {
            return Err("Shop footer Close failed".into());
        }
        if let Some(id) = self
            .catalog
            .shops
            .iter()
            .find(|(_, s)| s.currency != 0)
            .map(|(id, _)| *id)
        {
            self.panel = Some(Panel::Shop(id));
            if self
                .buttons()
                .iter()
                .any(|(a, _, _)| *a == Action::ShopRepair)
            {
                return Err("CP shop exposes silver repair".into());
            }
        }
        let mut potion_fixture = original.clone();
        potion_fixture.attributes.insert(0, 1);
        potion_fixture.revision = potion_fixture.revision.wrapping_add(100);
        let mut potion_raw = original.items[0].raw;
        potion_raw[4..8].copy_from_slice(&0x7ffc0001_u32.to_le_bytes());
        potion_raw[8..12].copy_from_slice(&1000000_u32.to_le_bytes());
        potion_raw[12..14].copy_from_slice(&1_u16.to_le_bytes());
        potion_raw[14..16].copy_from_slice(&1_u16.to_le_bytes());
        potion_raw[18] = 0;
        potion_fixture
            .items
            .push(sandbox_net::packet::ItemInfo::decode(&potion_raw)?);
        self.update(potion_fixture);
        self.panel = Some(Panel::Shop(3));
        self.catalog.prepare(assets, [1000000]);
        let potion_point = point(self, Action::Item(0x7ffc0001))?;
        if !matches!(
            self.right_click(potion_point, [self.width as f32, self.height as f32]),
            Command::Item {
                identity: 0x7ffc0001,
                kind: 4,
                parameter: 0,
                ..
            }
        ) {
            return Err("Vanilla use with a shop open became a sale or failed to use".into());
        }
        self.update(original.clone());
        if !matches!(click(self, Action::Entry(Entry::Mall))?, Command::OpenMall) {
            return Err("Mall entry did not dispatch".into());
        }
        if !self.shop(sandbox_net::items::MALL_ID, assets) {
            return Err("Mall catalog could not open".into());
        }
        let mall = self
            .catalog
            .shops
            .get(&sandbox_net::items::MALL_ID)
            .ok_or("Missing native Mall catalog")?;
        if mall.currency != 1 || mall.items.is_empty() || self.service().is_some() {
            return Err("Mall must use global CP catalog without a nearby NPC".into());
        }
        let offers: Vec<_> = mall.items.iter().filter_map(|id| self.catalog.items.get(id).map(|i| serde_json::json!({"type":id,"name":i.name,"cpPrice":i.cp_price,"formattedPrice":crate::currency::text(i.cp_price)}))).collect();
        let first = mall.items[0];
        let p = point(self, Action::Offer(first))?;
        self.pointer(p, [self.width as f32, self.height as f32]);
        self.render(character)
            .0
            .save(directory.join("shopping-mall.png"))?;
        if !self.item_hovered()
            || self.hovered()
            || !matches!(
                self.right_click(p, [self.width as f32, self.height as f32]),
                Command::None
            )
            || self.purchase.is_none()
        {
            return Err("Mall offer did not open its quantity dialog with a normal cursor".into());
        }
        self.render(character)
            .0
            .save(directory.join("mall-quantity.png"))?;
        let maximum = self.purchase_maximum(self.purchase.as_ref().unwrap());
        self.purchase.as_mut().unwrap().text = (maximum + 1).to_string();
        if !matches!(self.accept(), Command::Notice(_)) {
            return Err("Over-limit Mall quantity was accepted".into());
        }
        self.purchase.as_mut().unwrap().text = maximum.to_string();
        if !matches!(self.accept(), Command::None) || !self.purchase.as_ref().unwrap().confirm {
            return Err("Mall cost confirmation was skipped".into());
        }
        self.render(character)
            .0
            .save(directory.join("mall-confirmation.png"))?;
        if !matches!(self.accept(),Command::Purchase{npc:sandbox_net::items::MALL_ID,item,quantity,..} if item==first && quantity==maximum)
        {
            return Err("Mall confirmation dispatched the wrong quantity".into());
        }
        std::fs::write(
            directory.join("mall-catalog-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"nativeShopId":sandbox_net::items::MALL_ID,"currency":"CP","offers":offers,"buyDispatch":true,"twoStepConfirmation":true,"maximumQuantity":maximum,"rejectsOverLimit":true,"itemCursor":"normal","livePurchaseVerified":false}),
            )?,
        )?;
        self.update(original);
        self.panel = None;
        self.inventory = false;
        self.repair = false;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        std::fs::write(
            directory.join("shop-followup-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"socketsOpened":false,"livePlayerChanged":false,"syntheticDamagedItem":true,"syntheticVanilla":true,"vanillaUsesNotSellsWithShopOpen":true,"fourAboveChatEntries":true,"nativePagingHelpCloseRepairArt":true,"shopOfferNormalCursor":true,"repairHammerCursor":true,"repairDispatch":true,"rightClickCancelsRepair":true,"cpShopHasNoSilverRepair":true}),
            )?,
        )?;
        Ok(())
    }
    pub fn export_unicode(
        &mut self,
        character: &Character,
        directory: &std::path::Path,
    ) -> Result<()> {
        let old = self.status.clone();
        let Some(status) = self.status.as_mut() else {
            return Err("Unicode UI check needs a recorded snapshot".into());
        };
        status.messages = vec![(1, "مرحباً بالعالم 👋🏽 — Conquer 5065 — أهلاً يا أحمد 🇪🇬".into())];
        let item = status
            .items
            .iter()
            .find(|i| i.slot == 0)
            .cloned()
            .ok_or("Unicode tooltip check needs an inventory item")?;
        let info = self
            .catalog
            .items
            .get_mut(&item.kind)
            .ok_or("Missing tooltip metadata")?;
        let name = std::mem::replace(&mut info.name, "سيف خارق ⚔️ — العربية".into());
        self.inventory = true;
        self.panel = None;
        self.hover = Some(Action::Item(item.identity));
        self.cursor = [900., 200.];
        self.revision = self.revision.wrapping_add(1);
        let result = self
            .render(character)
            .0
            .save(directory.join("unicode-chat-tooltip.png"));
        self.catalog
            .items
            .get_mut(&item.kind)
            .expect("retained metadata")
            .name = name;
        self.status = old;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        result?;
        Ok(())
    }

    pub fn export(&mut self, directory: &std::path::Path, character: &Character) -> Result<()> {
        std::fs::create_dir(directory)?;
        let original = self.panel;
        let inventory = self.inventory;
        let battle_power = self.battle_power;
        let details = self.details;
        let hover = self.hover.take();
        for (name, panel, detail) in [
            ("hud", None, false),
            ("status", Some(Panel::Status), false),
            ("details", Some(Panel::Status), true),
            ("settings", Some(Panel::Settings), false),
            ("shortcuts", Some(Panel::Shortcuts), false),
            ("equipment", Some(Panel::Equipment), false),
            ("battle-power", Some(Panel::Status), false),
            ("shop-layout", Some(Panel::Shop(3)), false),
            (
                "synthetic-empty-warehouse-layout",
                Some(Panel::Warehouse(8)),
                false,
            ),
        ] {
            self.panel = panel;
            self.battle_power = name == "battle-power";
            self.details = detail;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("{name}.png")))?;
            if name == "equipment" {
                for frame in 0..8 {
                    let mut image = self.render(character).0.clone();
                    for slot in &self.slot_frames {
                        image::imageops::overlay(
                            &mut image,
                            &slot.frames[frame % slot.frames.len()],
                            slot.rect[0] as i64,
                            slot.rect[1] as i64,
                        );
                    }
                    if let Some(portrait) = &self.portrait {
                        image::imageops::overlay(
                            &mut image,
                            portrait,
                            crate::paperdoll::ORIGIN[0],
                            crate::paperdoll::ORIGIN[1],
                        );
                    }
                    image.save(directory.join(format!("equipment-quality-{frame}.png")))?;
                }
            }
        }
        if let Some(id) = self
            .status
            .as_ref()
            .and_then(|s| s.items.iter().find(|i| i.slot == 4).map(|i| i.identity))
        {
            self.panel = Some(Panel::Equipment);
            self.hover = Some(Action::Item(id));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("equipment-tooltip.png"))?;
            self.hover = None;
        }
        self.panel = None;
        self.inventory = true;
        self.revision = self.revision.wrapping_add(1);
        self.render(character)
            .0
            .save(directory.join("inventory.png"))?;
        if let Some((id, revision)) = self.status.as_ref().and_then(|s| {
            s.items
                .iter()
                .find(|i| i.slot == 0)
                .map(|i| (i.identity, s.revision))
        }) {
            self.hover = Some(Action::Item(id));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("item-tooltip.png"))?;
            self.hover = None;
            self.drop_confirmation = Some((id, revision));
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-drop-confirmation.png"))?;
            self.drop_confirmation = None;
        }
        self.inventory = false;
        for (name, action) in [
            ("health-tooltip", Action::Health),
            ("xp-tooltip", Action::Xp),
            ("stamina-tooltip", Action::Stamina),
            ("experience-tooltip", Action::Experience),
            (
                "right-gauge-tooltip",
                if self.display_capacities()[1] == Some(0) {
                    Action::Health
                } else {
                    Action::Mana
                },
            ),
        ] {
            self.hover = Some(action);
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join(format!("{name}.png")))?;
        }
        // Explicitly synthetic visual fixture: exercise positive mana and a
        // partial fill without changing the live snapshot or sending packets.
        let status = self.status.clone();
        // Exercise the real cache-update path, rather than only repainting
        // synthetic artwork directly: counters must update with panels closed.
        for key in [5, 9, 28] {
            if let Some(mut sample) = status.clone() {
                self.status = status.clone();
                self.panel = None;
                self.inventory = false;
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                let before = self.render(character).1;
                let value = sample
                    .attributes
                    .get(&key)
                    .copied()
                    .unwrap_or(0)
                    .wrapping_add(1);
                sample.attributes.insert(key, value);
                sample.revision = sample.revision.wrapping_add(1);
                self.update(sample);
                if self.render(character).1 == before {
                    return Err("A server gauge update did not invalidate the HUD".into());
                }
            }
        }
        if let Some(fixture) = status.clone() {
            let mut chat = fixture.clone();
            chat.messages = vec![
                (1, "Synthetic chat layout: an earlier line.".into()),
                (
                    2,
                    "Synthetic chat layout: newest line above the HUD.".into(),
                ),
            ];
            self.status = Some(chat);
            self.hover = None;
            self.revision = self.revision.wrapping_add(1);
            self.render(character)
                .0
                .save(directory.join("synthetic-chat-layout.png"))?;
            if let Some(maximum) = self
                .experience
                .maximum(fixture.character.level)
                .filter(|m| *m > 0)
            {
                let mut exp = fixture.clone();
                exp.attributes.insert(5, maximum / 2);
                self.status = Some(exp);
                self.hover = Some(Action::Experience);
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join("synthetic-experience-half.png"))?;
            }
            for (name, xp, stamina) in [
                ("synthetic-xp-stamina-half", 50, 50),
                ("synthetic-xp-stamina-full", 100, 100),
                ("synthetic-blessed-stamina", 75, 150),
            ] {
                let mut sample = fixture.clone();
                sample.attributes.extend([(28, xp), (9, stamina)]);
                self.status = Some(sample);
                self.hover = None;
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("{name}.png")))?;
            }
            for (name, mana, max_mana, action) in [
                ("synthetic-mana-tooltip", 25, 100, Action::Mana),
                ("synthetic-no-mana-tooltip", 0, 0, Action::Health),
            ] {
                let mut fixture = fixture.clone();
                fixture
                    .attributes
                    .extend([(0, 50), (1, 100), (2, mana), (3, max_mana)]);
                self.status = Some(fixture);
                self.hover = Some(action);
                self.revision = self.revision.wrapping_add(1);
                self.render(character)
                    .0
                    .save(directory.join(format!("{name}.png")))?;
            }
        }
        self.status = status;
        self.hover = hover;
        self.panel = original;
        self.inventory = inventory;
        self.battle_power = battle_power;
        self.details = details;
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    fn art(&self, image: &mut RgbaImage, name: &str, frame: usize, x: i64, y: i64) {
        if let Some(frames) = self.art.get(name) {
            image::imageops::overlay(image, &frames[frame.min(frames.len() - 1)], x, y);
        }
    }
    fn item_icon(&self, image: &mut RgbaImage, kind: u32, color: u16, rect: [f32; 4]) {
        if let Some(icon) = self.catalog.icons.get(&self.catalog.icon_key(kind, color)) {
            let scale = (rect[2] / icon.width() as f32)
                .min(rect[3] / icon.height() as f32)
                .min(1.0);
            let w = (icon.width() as f32 * scale).round().max(1.0) as u32;
            let h = (icon.height() as f32 * scale).round().max(1.0) as u32;
            let fitted = image::imageops::resize(icon, w, h, image::imageops::FilterType::Lanczos3);
            image::imageops::overlay(
                image,
                &fitted,
                (rect[0] + (rect[2] - w as f32) * 0.5) as i64,
                (rect[1] + (rect[3] - h as f32) * 0.5) as i64,
            );
        }
    }
    fn slice(
        &self,
        image: &mut RgbaImage,
        name: &str,
        frame: usize,
        source: [u32; 4],
        dest: [i64; 2],
    ) {
        let src = &self.art[name][frame];
        let crop = image::imageops::crop_imm(src, source[0], source[1], source[2], source[3]);
        image::imageops::overlay(image, &crop.to_image(), dest[0], dest[1]);
    }
    fn available_points(&self) -> u64 {
        let confirmed = self
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&11))
            .copied()
            .unwrap_or(0);
        self.allocation
            .as_ref()
            .map_or(confirmed, |a| confirmed.min(a.expected[4]))
    }
    fn value(&self, key: u32) -> String {
        if let Some(allocation) = &self.allocation
            && let Some(index) = [16, 17, 15, 14, 11].iter().position(|k| *k == key)
        {
            return allocation.expected[index].to_string();
        }
        self.status
            .as_ref()
            .and_then(|s| s.attributes.get(&key))
            .map_or_else(|| "--".into(), ToString::to_string)
    }
    pub fn maximum_health(&self) -> Option<u64> {
        self.status.as_ref().and_then(|s| self.vitals.maxima(s)[0])
    }
    pub fn prepare_portrait(&mut self, assets: &mut Assets, character: &Character) {
        if self.panel != Some(Panel::Equipment) {
            return;
        }
        let key = format!(
            "{}:{}:{:?}",
            character.body_id,
            character.weapon_action,
            character
                .parts
                .iter()
                .map(|p| (&p.texture, &p.mesh.name))
                .collect::<Vec<_>>()
        );
        if self.portrait_key == key {
            return;
        }
        self.portrait_key = key;
        match crate::paperdoll::Fit::new(character)
            .and_then(|fit| crate::paperdoll::render(assets, character, fit, 0.0))
        {
            Ok(image) => self.portrait = Some(image),
            Err(error) => {
                self.portrait = None;
                eprintln!("Equipment portrait unavailable: {error}");
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn portrait_rect(&self, viewport: [f32; 2]) -> Option<[f32; 4]> {
        if self.panel != Some(Panel::Equipment) {
            return None;
        }
        let r = viewport_rect(viewport);
        let sx = r[2] / self.width as f32;
        let sy = r[3] / self.height as f32;
        Some([
            r[0] + crate::paperdoll::ORIGIN[0] as f32 * sx,
            r[1] + crate::paperdoll::ORIGIN[1] as f32 * sy,
            crate::paperdoll::SIZE[0] as f32 * sx,
            crate::paperdoll::SIZE[1] as f32 * sy,
        ])
    }
    pub fn gpu_layers(&mut self, character: &Character) -> GpuLayers<'_> {
        self.render(character);
        GpuLayers {
            xp_bar: self
                .status
                .as_ref()
                .and_then(|s| s.xp_active_started.or(s.xp_started))
                .and_then(|start| crate::xp_timer::bar(start.elapsed(), [self.width, self.height])),
            image: self.underlay.as_ref().expect("HUD underlay composed"),
            foreground: self.foreground.as_ref(),
            revision: self.revision,
            equipment: self.equipment_frames(),
            item_use: (&self.art["ItemUse"], self.activation_frame()),
        }
    }
    pub fn equipment_frames(&self) -> Option<(&[SlotFrames], u64)> {
        (self.panel == Some(Panel::Equipment) || self.inventory)
            .then_some((&self.slot_frames, self.slot_revision))
    }
    fn prepare_slots(&mut self, background: &RgbaImage) {
        let key = format!(
            "{:?}:{}:{:?}:{:?}:{:?}",
            self.panel == Some(Panel::Equipment),
            self.inventory,
            self.selected_item.map(|i| i.0),
            self.bag.0,
            self.status
                .iter()
                .flat_map(|s| &s.items)
                .map(|i| (i.identity, i.kind, i.color, i.slot))
                .collect::<Vec<_>>()
        );
        if self.slot_key == key {
            return;
        }
        let items = self.status.as_ref().map_or(&[][..], |s| s.items.as_slice());
        let mut controls = Vec::new();
        if self.panel == Some(Panel::Equipment) {
            for (slot, key) in [
                (1, 1672),
                (2, 1674),
                (3, 1678),
                (4, 1677),
                (5, 1675),
                (6, 1673),
                (7, 1679),
                (8, 1676),
                (9, 1680),
            ] {
                if slot == 5
                    && self.status.as_ref().is_some_and(|s| {
                        !crate::item_catalog::offhand_visible(s.character.profession, &s.items)
                    })
                {
                    continue;
                }
                let r = self.rect(&format!("135-{key}"));
                controls.push((
                    slot,
                    [r[0] + 40.0, r[1] + 120.0, r[2], r[3]],
                    items.iter().find(|i| i.slot == slot),
                ));
            }
        }
        if self.inventory {
            for i in 0..40 {
                controls.push((
                    0,
                    [
                        782.0 + (i % 5) as f32 * 43.0,
                        28.0 + (i / 5) as f32 * 43.0,
                        40.0,
                        40.0,
                    ],
                    self.bag.0[i].and_then(|id| items.iter().find(|item| item.identity == id)),
                ));
            }
        }
        let mut slots = Vec::new();
        for (slot, rect, item) in controls {
            let effect = item.and_then(|i| quality_effect(i.kind, slot));
            let mut frames = Vec::new();
            for frame in 0..if effect.is_some() { 8 } else { 1 } {
                let mut image = image::imageops::crop_imm(
                    background,
                    rect[0] as u32 - 2,
                    rect[1] as u32 - 2,
                    rect[2] as u32 + 4,
                    rect[3] as u32 + 4,
                )
                .to_image();
                if let Some(effect) = effect {
                    // 0x465658 draws the 64x64 source to the item control extent,
                    // before the icon, preserving the authored colors and alpha.
                    let source = &self.art[effect][frame];
                    let crop = image::imageops::crop_imm(
                        source,
                        0,
                        0,
                        64.min(source.width()),
                        64.min(source.height()),
                    );
                    let light = image::imageops::resize(
                        &*crop,
                        rect[2] as u32,
                        rect[3] as u32,
                        image::imageops::FilterType::Triangle,
                    );
                    image::imageops::overlay(&mut image, &light, 2, 2);
                }
                if let Some(item) = item {
                    let local = [2.0, 2.0, rect[2], rect[3]];
                    self.item_icon(&mut image, item.kind, item.color, local);
                    if self.selected_item.is_some_and(|i| i.0 == item.identity) {
                        selection_border(&mut image, local);
                    }
                }
                frames.push(image);
            }
            slots.push(SlotFrames {
                rect: [rect[0] - 2.0, rect[1] - 2.0, rect[2] + 4.0, rect[3] + 4.0],
                frames,
            });
        }
        self.slot_frames = slots;
        self.slot_key = key;
        self.slot_revision = self.slot_revision.wrapping_add(1);
    }
    pub fn display_capacities(&self) -> [Option<u64>; 2] {
        self.status
            .as_ref()
            .map_or([None; 2], |s| self.vitals.maxima(s))
    }
    fn experience_values(&self) -> Option<(u64, u64)> {
        let s = self.status.as_ref()?;
        Some((
            *s.attributes.get(&5)?,
            self.experience.maximum(s.character.level)?,
        ))
    }
    fn vertical(
        &self,
        image: &mut RgbaImage,
        art: (&str, usize),
        size: [u32; 2],
        origin: [i64; 2],
        range: (u64, u64),
    ) {
        let (value, maximum) = range;
        if maximum == 0 {
            return;
        }
        let h = (u128::from(value.min(maximum)) * u128::from(size[1]) / u128::from(maximum)) as u32;
        if h == 0 {
            return;
        }
        let src = &self.art[art.0][art.1];
        if src.width() < size[0] || src.height() < size[1] {
            return;
        }
        let crop = image::imageops::crop_imm(src, 0, size[1] - h, size[0], h).to_image();
        image::imageops::overlay(image, &crop, origin[0], origin[1] + i64::from(size[1] - h));
    }
    fn draw_chat(&self, image: &mut RgbaImage) {
        let Some(s) = &self.status else {
            return;
        };
        let messages: Vec<_> = s
            .messages
            .iter()
            .filter(|m| m.0 > self.chat_after)
            .rev()
            .take(5)
            .collect();
        let count = messages.len();
        for (i, (_, text)) in messages.into_iter().rev().enumerate() {
            crate::labels::write(
                image,
                &self.font,
                text,
                [
                    5.0,
                    self.height as f32 - 148.0 - (count - 1 - i) as f32 * 16.0,
                ],
                [255, 235, 100],
            );
        }
    }
    fn draw_badge(&self, image: &mut RgbaImage) {
        if let Some(status) = &self.status {
            let value = sandbox_net::battle_power::calculate(status)
                .total()
                .to_string();
            let width = value
                .chars()
                .map(|c| self.number_font.metrics(c, 25.0).advance_width)
                .sum::<f32>();
            crate::labels::write_sized(
                image,
                &self.number_font,
                &value,
                [(28.0 - width * 0.5).max(1.0), 77.0],
                25.0,
                [255; 3],
            );
        }
    }
    fn draw_battle_power(&self, image: &mut RgbaImage) {
        self.art(image, "Dialog60", 0, 262, 95);
        self.art(
            image,
            "Button4",
            usize::from(self.pressed == Some(Action::BattleHelp)),
            312,
            445,
        );
        if let Some(s) = &self.status {
            let bp = sandbox_net::battle_power::calculate(s);
            for (value, y) in [
                (bp.level, 48),
                (bp.rebirth, 84),
                (bp.quality, 120),
                (bp.sockets, 156),
                (bp.gems, 192),
                (bp.upgrades, 228),
                (bp.other, 264),
                (bp.total(), 310),
            ] {
                crate::labels::write(
                    image,
                    &self.font,
                    &value.to_string(),
                    [402.0, 95.0 + y as f32],
                    [255, 255, 255],
                );
            }
        }
        self.art(
            image,
            "Button3",
            usize::from(self.pressed == Some(Action::CloseBattlePower)),
            412,
            445,
        );
    }
    fn draw_purchase(&self, image: &mut RgbaImage) {
        let Some(p) = &self.purchase else {
            return;
        };
        let x = 321.0 + (self.width.saturating_sub(1024) / 2) as f32;
        let y = 263.0 + (self.height - 768) as f32 * 0.5;
        self.art(image, "VipInfoBG", 0, x as i64, y as i64);
        self.art(image, "VipInfo1", 0, (x + 21.) as i64, (y + 130.) as i64);
        self.item_icon(image, p.item, 3, [x + 38., y + 38., 64., 64.]);
        let name = self.catalog.name(p.item);
        let write = |image: &mut RgbaImage, text: &str, offset: [f32; 2], color| {
            crate::labels::write_sized(
                image,
                &self.number_font,
                text,
                [x + offset[0], y + offset[1]],
                12.,
                color,
            );
        };
        write(image, &name, [25., 132.], [255, 255, 255]);
        if p.confirm {
            let price = self.catalog.items.get(&p.item).map_or(0, |i| i.cp_price);
            let amount = p.amount().unwrap_or(0);
            write(
                image,
                "Are you sure you want to spend",
                [130., 20.],
                [255, 255, 255],
            );
            write(
                image,
                &format!(
                    "{} CPs",
                    crate::currency::text(u64::from(price) * u64::from(amount))
                ),
                [130., 45.],
                [255, 255, 0],
            );
            write(
                image,
                &format!("on {amount} {name}(s)?"),
                [130., 75.],
                [255, 255, 255],
            );
        } else {
            write(
                image,
                "Please enter the amount you want to buy.",
                [130., 20.],
                [255, 255, 255],
            );
            self.art(image, "VipInfo2", 0, (x + 129.) as i64, (y + 40.) as i64);
            write(image, &format!("{}|", p.text), [132., 42.], [255, 255, 255]);
            write(image, "More", [130., 65.], [255, 255, 255]);
            write(image, "At most, you can buy", [130., 95.], [255, 255, 255]);
            write(
                image,
                &format!("{} more", self.purchase_maximum(p)),
                [187., 111.],
                [255, 255, 0],
            );
            write(image, &format!("{name}(s)"), [170., 125.], [255, 255, 0]);
        }
        for (a, r, art) in self.buttons() {
            if !art.is_empty() {
                self.art(
                    image,
                    art,
                    usize::from(self.pressed == Some(a)),
                    (r[0] + (self.width.saturating_sub(1024) / 2) as f32) as i64,
                    r[1] as i64,
                );
            }
        }
    }
    fn draw_drop(&self, image: &mut RgbaImage) {
        let Some((id, _)) = self.drop_confirmation else {
            return;
        };
        let dx = i64::from(self.width - 1024) / 2;
        let dy = i64::from(self.height - 768) / 2;
        let dim = RgbaImage::from_pixel(self.width, self.height, image::Rgba([0, 0, 0, 150]));
        image::imageops::overlay(image, &dim, 0, 0);
        self.art(image, "Dialog15", 0, 367 + dx, 329 + dy);
        let name = self
            .status
            .as_ref()
            .and_then(|s| s.items.iter().find(|i| i.identity == id))
            .map(|i| self.catalog.name(i.kind))
            .unwrap_or_else(|| "this item".into());
        crate::labels::write(
            image,
            &self.font,
            &format!("Drop {name}?"),
            [385.0 + dx as f32, 350.0 + dy as f32],
            [255, 80, 80],
        );
        for (action, r, art) in self.buttons() {
            self.art(
                image,
                art,
                usize::from(self.pressed == Some(action)),
                r[0] as i64 + dx,
                r[1] as i64,
            );
        }
    }
    pub fn render(&mut self, character: &Character) -> (&RgbaImage, u64) {
        if self
            .cache
            .as_ref()
            .is_none_or(|(revision, _)| *revision != self.revision)
        {
            let shift = i64::from(self.height - 768);
            let mut image = RgbaImage::new(1024, self.height);
            let mut pending_tooltip = None;
            let mut equipment_background = None;
            // Native 0x436338: orb backing, colored gauges, then the four
            // authored frame rectangles. Their alpha supplies the glass sheen.
            self.art(&mut image, "Progress45", 0, 0, 627 + shift);
            let capacities = self.display_capacities();
            let full_health = capacities[1] == Some(0);
            for (key, art, frame, x) in [
                (0, "Progress40", usize::from(full_health) * 2, 4_i64),
                (2, "Progress41", 0, 52_i64),
            ] {
                if key == 2 && full_health {
                    continue;
                }
                let maximum = capacities[key as usize / 2].or_else(|| {
                    (key == 0 && character.maximum_health > 0)
                        .then_some(u64::from(character.maximum_health))
                });
                if let Some(max) = maximum.filter(|v| *v > 0) {
                    let current = self
                        .status
                        .as_ref()
                        .and_then(|s| s.attributes.get(&key).copied())
                        .unwrap_or(u64::from(character.health));
                    let src = &self.art[art][frame];
                    if let Some([sx, sy, w, h]) = gauge_crop(src, current, max) {
                        let width = w.min(if key == 0 {
                            if full_health { 86 } else { 36 }
                        } else {
                            34
                        });
                        let crop = image::imageops::crop_imm(src, sx, sy, width, h);
                        image::imageops::overlay(
                            &mut image,
                            &crop.to_image(),
                            x,
                            681 + shift + i64::from(sy),
                        );
                    }
                }
            }
            if let Some(stamina) = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&9))
                .copied()
            {
                self.vertical(
                    &mut image,
                    ("Progress46", 0),
                    [8, 70],
                    [42, 685 + shift],
                    (stamina, 100),
                );
                if stamina > 100 {
                    self.vertical(
                        &mut image,
                        ("Progress47", 0),
                        [8, 35],
                        [42, 679 + shift],
                        (stamina - 100, 50),
                    );
                }
            }
            self.slice(
                &mut image,
                "Dialog4",
                0,
                [0, 112, 256, 144],
                [0, 624 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                0,
                [0, 0, 256, 54],
                [256, 715 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                1,
                [0, 0, 256, 54],
                [512, 715 + shift],
            );
            self.slice(
                &mut image,
                "Dialog4",
                1,
                [0, 64, 256, 54],
                [768, 715 + shift],
            );
            for frame in 0..4 {
                self.art(
                    &mut image,
                    "Dialog5",
                    frame,
                    82 + frame as i64 * 256,
                    695 + shift,
                );
            }
            if self.actions_open {
                self.art(&mut image, "Dialog22", 0, 283, 628 + shift);
            }
            if let Some(xp) = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&28))
                .copied()
            {
                self.vertical(
                    &mut image,
                    ("Progress42", 0),
                    [92, 92],
                    [0, 677 + shift],
                    (xp, 100),
                );
            }
            if let Some((current, maximum)) = self.experience_values().filter(|(_, m)| *m > 0) {
                let width = (u128::from(current.min(maximum)) * 398 / u128::from(maximum)) as u32;
                for y in 0..4_u32 {
                    let color = if y == 0 {
                        [241, 208, 110, 255]
                    } else if y < 3 {
                        [232, 163, 38, 255]
                    } else {
                        [171, 145, 108, 255]
                    };
                    for x in 0..width {
                        image.put_pixel(99 + x, 724 + self.height - 768 + y, image::Rgba(color));
                    }
                }
            }
            if self.panel == Some(Panel::Status) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog7", 0, 40, 120);
                self.draw_badge(&mut image);
                if self.details {
                    self.art(&mut image, "Dialog31", 0, 49, 314);
                }
                for (key, value) in [
                    (
                        "132-1130",
                        self.status
                            .as_ref()
                            .map_or(character.name.clone(), |s| s.character.name.clone()),
                    ),
                    ("132-1131", self.value(13)),
                    (
                        "132-1132",
                        self.status.as_ref().map_or_else(
                            || character.profession_name().to_owned(),
                            |s| {
                                self.professions
                                    .get(&s.character.profession)
                                    .cloned()
                                    .unwrap_or_else(|| format!("{}", s.character.profession))
                            },
                        ),
                    ),
                    ("132-1133", self.value(6)),
                    (
                        "132-1134",
                        self.status.as_ref().map_or_else(
                            || "--".into(),
                            |s| spouse_label(&s.character.mate).to_owned(),
                        ),
                    ),
                    (
                        "132-1135",
                        self.status
                            .as_ref()
                            .and_then(|s| s.guild.as_ref())
                            .filter(|g| g.identity != 0)
                            .map_or_else(
                                || "--".into(),
                                |g| {
                                    g.name
                                        .clone()
                                        .unwrap_or_else(|| format!("Guild {}", g.identity))
                                },
                            ),
                    ),
                    (
                        "132-1136",
                        self.status
                            .as_ref()
                            .and_then(|s| s.guild.as_ref())
                            .map_or_else(|| "--".into(), |g| g.position()),
                    ),
                    ("132-1137", self.value(16)),
                    ("132-1566", self.value(17)),
                    ("132-1567", self.value(15)),
                    ("132-1568", self.value(14)),
                    ("132-1569", self.value(11)),
                ] {
                    if self.details
                        && ["132-1137", "132-1566", "132-1567", "132-1568", "132-1569"]
                            .contains(&key)
                    {
                        continue;
                    }
                    let r = self.rect(key);
                    crate::labels::write(
                        &mut image,
                        &self.font,
                        &value,
                        [40.0 + r[0], 120.0 + r[1]],
                        [255, 255, 255],
                    );
                }
                if self.details {
                    let combat = self.status.as_ref().and_then(|s| self.catalog.combat(s));
                    for (index, key) in ["132-1152", "132-1153", "132-1154", "132-1155"]
                        .into_iter()
                        .enumerate()
                    {
                        let r = self.rect(key);
                        crate::labels::write(
                            &mut image,
                            &self.font,
                            combat
                                .as_ref()
                                .map_or("--", |values| values[index].as_str()),
                            [40.0 + r[0], 120.0 + r[1]],
                            [255, 255, 255],
                        );
                    }
                }
            }
            if self.panel == Some(Panel::Proficiencies) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog9", 0, 40, 120);
                self.draw_badge(&mut image);
                for (i, p) in self
                    .proficiency_group()
                    .into_iter()
                    .skip(self.skill_page * 6)
                    .take(6)
                    .enumerate()
                {
                    let key = format!("Weapon{}", p.identity);
                    if let Some(icon) = self
                        .art
                        .get(&key)
                        .or_else(|| self.art.get("Weapon0"))
                        .and_then(|v| v.first())
                    {
                        let icon = image::imageops::resize(
                            icon,
                            37,
                            37,
                            image::imageops::FilterType::Lanczos3,
                        );
                        image::imageops::overlay(&mut image, &icon, 57, 187 + i as i64 * 38);
                    }
                    for (art, offset) in proficiency_marks(p.level) {
                        self.art(
                            &mut image,
                            art,
                            0,
                            118 + offset[0],
                            188 + i as i64 * 38 + offset[1],
                        );
                    }
                }
                let chosen = if let Some(Action::Proficiency(id)) = self.hover {
                    self.status
                        .as_ref()
                        .and_then(|s| s.proficiencies.iter().find(|p| p.identity == id))
                } else {
                    self.proficiency_group().first().copied()
                };
                if let Some(p) = chosen {
                    let name = self
                        .proficiency_names
                        .get(&p.identity)
                        .cloned()
                        .unwrap_or_else(|| format!("Weapon {}", p.identity));
                    let required = self
                        .proficiency_exp
                        .get(&(p.level + 1))
                        .copied()
                        .filter(|n| *n > 0);
                    let exp = required.map_or_else(
                        || "EXP: --".to_owned(),
                        |n| format!("EXP: {:.3}%", f64::from(p.experience) * 100. / f64::from(n)),
                    );
                    for (i, text) in [
                        format!("{name}: Level {}", p.level),
                        exp,
                        "Weapon proficiency can be increased.".to_owned(),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let mut line = RgbaImage::new(174, 18);
                        crate::labels::write_sized(
                            &mut line,
                            &self.number_font,
                            text,
                            [0., 0.],
                            12.,
                            [255, 255, 255],
                        );
                        image::imageops::overlay(&mut image, &line, 57, 129 + i as i64 * 18);
                    }
                }
            }
            if self.panel == Some(Panel::Skills) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog9", 0, 40, 120);
                self.draw_badge(&mut image);
                for (i, skill) in self
                    .skill_group(self.skill_category)
                    .into_iter()
                    .skip(self.skill_page * 6)
                    .take(6)
                    .enumerate()
                {
                    self.skill_icon(
                        &mut image,
                        skill.identity,
                        [57., 187. + i as f32 * 38., 37., 37.],
                    );
                }
                let description = match self.hover {
                    Some(Action::SelectSkill(id)) => Some(id),
                    _ => self.selected_skill,
                };
                if let Some(id) = description {
                    for (i, text) in self.skill_text(id).iter().enumerate() {
                        // Native description stays in the panel's upper box.
                        let mut line = RgbaImage::new(174, 18);
                        crate::labels::write_sized(
                            &mut line,
                            &self.number_font,
                            text,
                            [0., 0.],
                            12.,
                            [255, 255, 255],
                        );
                        image::imageops::overlay(&mut image, &line, 57, 129 + i as i64 * 18);
                    }
                }
            }
            if self.panel == Some(Panel::Settings) {
                self.art(&mut image, "Dialog10", 0, 327, 237 + shift / 2);
            }
            if self.panel == Some(Panel::Shortcuts) {
                let y = shift / 2;
                self.art(&mut image, "Dialog32", 0, 312, 239 + y);
                for (i, name) in ["Inventory", "Status", "Equipment", "Options", "Walk / run"]
                    .into_iter()
                    .enumerate()
                {
                    crate::labels::write(
                        &mut image,
                        &self.font,
                        name,
                        [358.0, 315.0 + y as f32 + i as f32 * 30.0],
                        [255, 230, 100],
                    );
                    let value = if self.binding_edit == Some(i) {
                        "Press a letter".into()
                    } else {
                        char::from(self.preferences.bindings[i]).to_string()
                    };
                    crate::labels::write(
                        &mut image,
                        &self.font,
                        &value,
                        [456.0, 315.0 + y as f32 + i as f32 * 30.0],
                        [255, 255, 255],
                    );
                }
            }
            if self.panel == Some(Panel::Equipment) {
                self.art(&mut image, "Dialog6", 0, 0, 65);
                self.art(&mut image, "Dialog16", 0, 40, 120);
                if self.status.as_ref().is_some_and(|s| {
                    crate::item_catalog::offhand_visible(s.character.profession, &s.items)
                }) || self.status.is_none()
                    && (character.weapons.len() > 1
                        || matches!(character.profession, Some(20 | 40)))
                {
                    self.art(&mut image, "Image160", 0, 95, 369);
                }
                self.draw_badge(&mut image);
                equipment_background = Some(image.clone());
            }
            if let Some(Panel::Shop(id)) = self.panel {
                let cp = self.catalog.shops.get(&id).is_some_and(|s| s.currency == 1);
                self.art(
                    &mut image,
                    if cp { "Dialog58" } else { "Dialog11" },
                    0,
                    0,
                    65,
                );
            }
            if let Some(Panel::Warehouse(id)) = self.panel {
                self.art(&mut image, "Dialog18", 0, 0, 65);
                crate::labels::write(
                    &mut image,
                    &self.font,
                    &format!(
                        "{}{}",
                        crate::currency::text(&self.bank_amount),
                        if self.bank_focus { "|" } else { "" }
                    ),
                    [128.0, 152.0],
                    [255, 255, 255],
                );
                if let Some(w) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id)
                {
                    let balance = w
                        .balance
                        .map_or_else(|| "--".to_owned(), crate::currency::text);
                    crate::labels::write(
                        &mut image,
                        &self.font,
                        &balance,
                        [130.0, 187.0],
                        [255, 255, 255],
                    );
                }
            }
            if self.inventory {
                self.art(&mut image, "Dialog12", 0, 754, 0);
                crate::labels::write(
                    &mut image,
                    &self.font,
                    &balance_text(self.value(4)),
                    [874.0, 386.0],
                    [255, 255, 255],
                );
                crate::labels::write(
                    &mut image,
                    &self.font,
                    &balance_text(self.value(30)),
                    [874.0, 420.0],
                    [255, 255, 255],
                );
            }
            let mut slot_background = image.clone();
            if let Some(background) = equipment_background.take() {
                let left = image::imageops::crop_imm(&background, 0, 65, 272, 438);
                image::imageops::overlay(&mut slot_background, &*left, 0, 65);
            }
            if self.inventory || self.panel == Some(Panel::Equipment) {
                self.prepare_slots(&slot_background);
            }
            for (action, rect, art) in self.content_buttons() {
                if let Action::Social(social) = action {
                    self.art(
                        &mut image,
                        &format!("ButtonA{}", social.id()),
                        usize::from(self.pressed == Some(action)),
                        rect[0] as i64,
                        rect[1] as i64,
                    );
                }
                if let Action::Hotbar(index) = action {
                    match self.hotbar.slots[usize::from(index)] {
                        Some(crate::hotbar::Binding::Social(social)) => self.art(
                            &mut image,
                            &format!("ButtonA{}", social.id()),
                            0,
                            rect[0] as i64 + 3,
                            rect[1] as i64 + 5,
                        ),
                        Some(crate::hotbar::Binding::Consumable(kind)) => {
                            let color = self.bound_item(usize::from(index)).map_or(3, |i| i.color);
                            self.item_icon(&mut image, kind, color, rect);
                            let count = self.status.as_ref().map_or(0, |s| {
                                s.items
                                    .iter()
                                    .filter(|i| i.slot == 0 && i.kind == kind)
                                    .count()
                            });
                            crate::labels::write_sized(
                                &mut image,
                                &self.font,
                                &count.to_string(),
                                [rect[0] + 1., rect[1] + 1.],
                                12.,
                                [0, 0, 0],
                            );
                            crate::labels::write_sized(
                                &mut image,
                                &self.font,
                                &count.to_string(),
                                [rect[0], rect[1]],
                                12.0,
                                if count == 0 {
                                    [150, 150, 150]
                                } else {
                                    [255, 255, 255]
                                },
                            );
                        }
                        None => {}
                    }
                }
                if matches!(action, Action::CloseBattlePower | Action::BattleHelp) {
                    continue;
                }
                if let Action::Stored(id) = action
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                {
                    self.item_icon(&mut image, item.kind, item.color(), rect);
                }

                if let Action::Offer(id) = action {
                    self.item_icon(&mut image, id, 3, rect);
                }
                if (matches!(action,Action::Offer(id) if self.selected_offer==Some(id)))
                    || (matches!(action,Action::Stored(id) if self.selected_stored==Some(id)))
                {
                    selection_border(&mut image, rect);
                }
                if let Action::Item(id) = action
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id))
                {
                    self.item_icon(&mut image, item.kind, item.color, rect);
                    if self
                        .selected_item
                        .is_some_and(|(selected, _)| selected == id)
                    {
                        selection_border(&mut image, rect);
                        for x in rect[0] as u32..(rect[0] + rect[2]) as u32 {
                            for y in [rect[1] as u32, (rect[1] + rect[3] - 1.0) as u32] {
                                if x < image.width() && y < image.height() {
                                    image.put_pixel(x, y, image::Rgba([255, 220, 70, 255]));
                                }
                            }
                        }
                    }
                }
                if art.is_empty() {
                    continue;
                }
                let selected = match action {
                    Action::ShopRepair => self.repair,
                    Action::RoleTab => self.panel == Some(Panel::Status),
                    Action::Equipment => self.panel == Some(Panel::Equipment),
                    Action::Proficiencies => self.panel == Some(Panel::Proficiencies),
                    Action::Skills => self.panel == Some(Panel::Skills),
                    Action::SkillCategory(category) => self.skill_category == category,
                    Action::Name => self.preferences.show_names,
                    Action::Counter => self.preferences.counter,
                    _ => self.pressed == Some(action),
                };
                self.art(
                    &mut image,
                    art,
                    usize::from(selected),
                    rect[0] as i64,
                    rect[1] as i64,
                );
            }
            if self.panel == Some(Panel::Settings) {
                for (x, v) in [
                    (407.0, self.preferences.music),
                    (563.0, self.preferences.sound),
                ] {
                    self.art(
                        &mut image,
                        "Slider0",
                        0,
                        (x + 92.0 * v) as i64,
                        265 + shift / 2,
                    );
                }
            }
            if let Some(action) = self
                .hover
                .filter(|_| !self.drag.as_ref().is_some_and(|d| d.active))
                .filter(|action| self.tooltip_allowed(*action))
            {
                let xp_text = format!("XP: {} / 100", self.value(28));
                let stamina_text = format!("Stamina: {}", self.value(9));
                let experience_text = self.experience_values().map_or_else(
                    || format!("EXP: {}", self.value(5)),
                    |(v, m)| {
                        if m == 0 {
                            format!("EXP: {v} (maximum level)")
                        } else {
                            format!("EXP: {:.3}% ({v} / {m})", v as f64 / m as f64 * 100.0)
                        }
                    },
                );
                let gauge_text = if matches!(action, Action::Health | Action::Mana) {
                    let index = usize::from(action == Action::Mana);
                    let current = self
                        .status
                        .as_ref()
                        .and_then(|s| s.attributes.get(&[0, 2][index]))
                        .copied()
                        .unwrap_or(if index == 0 {
                            u64::from(character.health)
                        } else {
                            0
                        });
                    Some(format!(
                        "{}: {} / {}",
                        if index == 0 { "Health" } else { "Mana" },
                        current,
                        self.display_capacities()[index]
                            .map_or_else(|| "?".into(), |v| v.to_string())
                    ))
                } else {
                    None
                };
                let mut item_lines = if let Action::Hotbar(index) = action {
                    self.bound_item(usize::from(index))
                        .map(|i| self.catalog.tooltip(i))
                } else if let Action::Item(id) = action {
                    self.status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id))
                        .map(|i| self.catalog.tooltip(i))
                } else if let Action::Offer(kind) = action {
                    let currency = if let Some(Panel::Shop(id)) = self.panel {
                        self.catalog.shops.get(&id).map_or(0, |s| s.currency)
                    } else {
                        0
                    };
                    Some(self.catalog.offer_tooltip(kind, currency))
                } else {
                    None
                };
                if let Action::Item(id) = action
                    && matches!(self.panel,Some(Panel::Shop(npc)) if self.catalog.shops.get(&npc).is_some_and(|s|s.currency==0))
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id && i.slot == 0))
                    && let Some(price) = self.catalog.sell_price(item)
                    && let Some(lines) = &mut item_lines
                {
                    lines.push(crate::item_catalog::TooltipLine {
                        text: format!("Sell at: {}", crate::currency::text(price)),
                        color: [255, 255, 0],
                    });
                }
                let item_text = item_lines
                    .as_ref()
                    .and_then(|l| l.first())
                    .map(|l| l.text.clone());
                let offer_text = if let Action::Offer(id) = action {
                    self.catalog
                        .items
                        .get(&id)
                        .map(|i| {
                            let cp=matches!(self.panel,Some(Panel::Shop(shop)) if self.catalog.shops.get(&shop).is_some_and(|s|s.currency==1));
                            format!("{} - {} {}",i.name,crate::currency::text(if cp {i.cp_price}else{i.price}),if cp {"CPs"}else{"silver"})
                        })
                } else {
                    None
                };
                let stored_text = if let Action::Stored(id) = action {
                    self.status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                        .map(|i| self.catalog.name(i.kind))
                } else {
                    None
                };
                let allocation_text = match action {
                    Action::Allocate(index) => Some(format!(
                        "Allocate one {} point. {} available",
                        ["Strength", "Agility", "Vitality", "Spirit"][usize::from(index.min(3))],
                        self.available_points(),
                    )),
                    _ => None,
                };
                let text = match action {
                    Action::Skills
                    | Action::Proficiencies
                    | Action::Proficiency(_)
                    | Action::SelectSkill(_)
                    | Action::SkillPage(_)
                    | Action::SkillTray
                    | Action::SkillCategory(_)
                    | Action::TrayPage(_)
                    | Action::TraySkill(_) => "",
                    Action::PurchaseAmount
                    | Action::PurchaseMore(_)
                    | Action::PurchaseConfirm
                    | Action::PurchaseCancel => "",
                    Action::Entry(entry) => entry.name(),
                    Action::ShopRepair => "Repair",
                    Action::ShopHelp => "Help",
                    Action::Actions => "Actions",
                    Action::CloseActions => "Close",
                    Action::Social(social) => social.name(),
                    Action::Hotbar(_) => item_text.as_deref().unwrap_or("Shortcut"),
                    Action::Stored(_) => stored_text.as_deref().unwrap_or("Stored item"),
                    Action::BankAmount => "Silver amount",
                    Action::DepositMoney => "Deposit silver",
                    Action::WithdrawMoney => "Withdraw silver",
                    Action::ClearChat => "Clear received messages",
                    Action::Shortcuts => "Keyboard shortcuts",
                    Action::Binding(_) => "Click, then press a letter to change this shortcut",
                    Action::ResetBindings => "Restore default shortcuts",
                    Action::Offer(_) => offer_text.as_deref().unwrap_or("Unknown offer"),
                    Action::ShopPrevious => "Previous page",
                    Action::ShopNext => "Next page",
                    Action::ConfirmDrop => "Drop this item on the ground",
                    Action::CancelDrop => "Keep this item",
                    Action::Inventory => "Inventory",
                    Action::Equipment => "Equipment",
                    Action::Item(_) => item_text.as_deref().unwrap_or("Item unavailable"),
                    Action::Allocate(_) => {
                        allocation_text.as_deref().unwrap_or("Allocate one point")
                    }
                    Action::BattlePower => "Battle power evaluation",
                    Action::BattleHelp => "Battle power help",
                    Action::Health | Action::Mana => gauge_text.as_deref().unwrap_or(""),
                    Action::Xp => xp_text.as_str(),
                    Action::Stamina => stamina_text.as_str(),
                    Action::Experience => experience_text.as_str(),
                    Action::Status => "Character status",
                    Action::Settings => "Options",
                    Action::Close | Action::CloseTop | Action::CloseBattlePower => "Close",
                    Action::RoleTab => "Character information",
                    Action::Details => "Detailed information",
                    Action::Base => "Basic information",
                    Action::Exit => "Exit game",
                    Action::Name => "Show character names",
                    Action::Counter => "Kill counter",
                    Action::Music => "Music volume",
                    Action::Sound => "Sound volume",
                    Action::Window800 => "800 x 600 window",
                    Action::Window1024 => "1024 x 768 window",
                    Action::Fullscreen | Action::FullscreenAlt => "Full screen",
                    Action::FullShadow => "Full shadows",
                    Action::SimpleShadow => "Simple shadows",
                    Action::Help => "Help",
                    Action::Unavailable(name) => name,
                };
                if let Some((_, rect, _)) = self
                    .buttons()
                    .into_iter()
                    .rev()
                    .find(|(a, _, _)| *a == action)
                {
                    let item_tip = item_lines.is_some();
                    let lines = item_lines.unwrap_or_else(|| {
                        if let Action::TraySkill(id) | Action::SelectSkill(id) = action {
                            return self
                                .skill_text(id)
                                .into_iter()
                                .map(|text| crate::item_catalog::TooltipLine {
                                    text,
                                    color: [255, 255, 255],
                                })
                                .collect();
                        }
                        vec![crate::item_catalog::TooltipLine {
                            text: text.to_owned(),
                            color: [255, 255, 220],
                        }]
                    });
                    let font = if item_tip
                        || matches!(action, Action::TraySkill(_) | Action::SelectSkill(_))
                    {
                        &self.number_font
                    } else {
                        &self.font
                    };
                    let mut wrapped = Vec::new();
                    for line in lines {
                        if let Some(rows) = crate::unicode_text::wrap(
                            &line.text,
                            240.,
                            12.,
                            crate::unicode_text::Style::Sans,
                        ) {
                            wrapped.extend(rows.into_iter().map(|row| (row, line.color)));
                            continue;
                        }
                        let mut row = String::new();
                        for word in line.text.split_whitespace() {
                            let next = if row.is_empty() {
                                word.to_owned()
                            } else {
                                format!("{row} {word}")
                            };
                            let width = next
                                .chars()
                                .map(|c| font.metrics(c, 12.0).advance_width)
                                .sum::<f32>();
                            if width > 240.0 && !row.is_empty() {
                                wrapped.push((std::mem::take(&mut row), line.color));
                            }
                            if !row.is_empty() {
                                row.push(' ');
                            }
                            row.push_str(word);
                        }
                        if !row.is_empty() {
                            wrapped.push((row, line.color));
                        }
                    }
                    let text_x = if item_tip { 72.0 } else { 5.0 };
                    let width = (wrapped
                        .iter()
                        .map(|(l, _)| {
                            crate::unicode_text::width(l, 12., crate::unicode_text::Style::Sans)
                                .unwrap_or_else(|| {
                                    l.chars()
                                        .map(|c| font.metrics(c, 12.0).advance_width)
                                        .sum::<f32>()
                                })
                        })
                        .fold(0.0, f32::max)
                        + text_x
                        + 6.0)
                        .ceil() as u32;
                    let width = width.min(self.width).max(if item_tip { 160 } else { 1 });
                    let height = (wrapped.len() as u32 * 18 + 8)
                        .max(if item_tip { 72 } else { 1 })
                        .min(self.height - 8);
                    let rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
                    let cursor = if self.cursor[0] >= 0.0 {
                        self.cursor
                    } else {
                        [rect[0] + 56.0, rect[1] + rect[3]]
                    };
                    let x = (cursor[0] - 56.0)
                        .max(0.0)
                        .min(self.width.saturating_sub(width) as f32)
                        as u32;
                    let above_footer = rect[1] >= 697.0 + (self.height - 768) as f32;
                    let y = (if above_footer {
                        rect[1] - height as f32 - 6.0
                    } else {
                        cursor[1] + 18.0
                    })
                    .max(0.0)
                    .min(self.height.saturating_sub(height) as f32)
                        as u32;
                    let mut tip =
                        RgbaImage::from_pixel(width, height, image::Rgba([28, 28, 28, 176]));
                    if item_tip {
                        selection_border(&mut tip, [0., 0., width as f32, height as f32]);
                    }
                    let tip_item = match action {
                        Action::Item(id) => self
                            .status
                            .as_ref()
                            .and_then(|s| s.items.iter().find(|i| i.identity == id)),
                        Action::Hotbar(index) => self.bound_item(usize::from(index)),
                        _ => None,
                    };
                    if let Some(item) = tip_item {
                        self.item_icon(&mut tip, item.kind, item.color, [4.0, 5.0, 64.0, 64.0]);
                    } else if let Action::Offer(kind) = action {
                        self.item_icon(&mut tip, kind, 3, [4., 5., 64., 64.]);
                    }
                    for (i, (line, color)) in wrapped.iter().enumerate() {
                        if 4 + i as u32 * 18 + 14 > height {
                            break;
                        }
                        crate::labels::write_sized(
                            &mut tip,
                            font,
                            line,
                            [
                                crate::unicode_text::right_aligned_x(
                                    line,
                                    12.,
                                    crate::unicode_text::Style::Sans,
                                    text_x,
                                    width as f32 - text_x - 6.,
                                ),
                                4.0 + i as f32 * 18.0,
                            ],
                            12.0,
                            *color,
                        );
                    }
                    pending_tooltip = Some((tip, x, y));
                }
            }
            let mut image = if self.width > 1024 {
                let mut wide = footer_backing(&image, self.width);
                let status = matches!(
                    self.panel,
                    Some(
                        Panel::Status
                            | Panel::Equipment
                            | Panel::Skills
                            | Panel::Proficiencies
                            | Panel::Shop(_)
                            | Panel::Warehouse(_)
                    )
                )
                .then(|| {
                    let width = self.left_panel_width();
                    let status = image::imageops::crop_imm(&image, 0, 65, width, 438).to_image();
                    for y in 65..503 {
                        for x in 0..width {
                            image.put_pixel(x, y, image::Rgba([0; 4]));
                        }
                    }
                    status
                });
                let inventory = self.inventory.then(|| {
                    let panel = image::imageops::crop_imm(&image, 754, 0, 270, 502).to_image();
                    for y in 0..502 {
                        for x in 754..1024 {
                            image.put_pixel(x, y, image::Rgba([0; 4]));
                        }
                    }
                    panel
                });
                image::imageops::overlay(&mut wide, &image, i64::from((self.width - 1024) / 2), 0);
                if let Some(panel) = inventory {
                    image::imageops::overlay(&mut wide, &panel, i64::from(self.width - 270), 0);
                }
                // The original left edge was clipped by the game window.
                // Reflect only the gold right rim about the orb's authored
                // center to close its missing left rim in the exposed gutter.
                let cap = exposed_gauge_rim(&self.art["Dialog4"][0]);
                image::imageops::overlay(
                    &mut wide,
                    &cap,
                    i64::from((self.width - 1024) / 2) - 6,
                    668 + i64::from(self.height - 768),
                );
                if let Some(status) = status {
                    image::imageops::overlay(&mut wide, &status, 0, 65);
                }
                wide
            } else {
                image
            };
            self.draw_chat(&mut image);
            self.draw_skill_controls(&mut image);
            // Software portraits are evidence only; native redraws animate the
            // cached slot patches on the GPU without changing the HUD bitmap.
            if (self.panel == Some(Panel::Equipment) || self.inventory) && self.portrait.is_some() {
                for slot in &self.slot_frames {
                    image::imageops::overlay(
                        &mut image,
                        &slot.frames[0],
                        slot.rect[0] as i64
                            + if slot.rect[0] >= 754.0 {
                                i64::from(self.width - 1024)
                            } else {
                                0
                            },
                        slot.rect[1] as i64,
                    );
                }
            }
            if self.battle_power {
                self.draw_battle_power(&mut image);
            }
            if self.panel == Some(Panel::Equipment)
                && let Some(portrait) = &self.portrait
            {
                image::imageops::overlay(
                    &mut image,
                    portrait,
                    crate::paperdoll::ORIGIN[0],
                    crate::paperdoll::ORIGIN[1],
                );
            }
            self.underlay = Some(image.clone());
            let mut foreground = RgbaImage::new(self.width, self.height);
            let mut has_foreground = false;
            if self.purchase.is_some() {
                self.draw_purchase(&mut foreground);
                has_foreground = true;
            } else if self.drop_confirmation.is_some() {
                self.draw_drop(&mut foreground);
                has_foreground = true;
            } else if let Some((tip, x, y)) = pending_tooltip {
                image::imageops::overlay(&mut foreground, &tip, i64::from(x), i64::from(y));
                has_foreground = true;
            }
            self.foreground = has_foreground.then_some(foreground);

            if let Some(drag) = self.drag.as_ref().filter(|d| d.active) {
                let image = self
                    .foreground
                    .get_or_insert_with(|| RgbaImage::new(self.width, self.height));
                if let DragSource::Shortcut {
                    binding: crate::hotbar::Binding::Social(social),
                    ..
                } = &drag.source
                {
                    if let Some(frames) = self.art.get(&format!("ButtonA{}", social.id())) {
                        image::imageops::overlay(
                            image,
                            &frames[0],
                            (self.cursor[0] - 17.0) as i64,
                            (self.cursor[1] - 17.0) as i64,
                        );
                    }
                } else if let Some(icon) = self.catalog.icons.get(
                    &self
                        .catalog
                        .icon_key(drag.source.icon().0, drag.source.icon().1),
                ) {
                    image::imageops::overlay(
                        image,
                        icon,
                        (self.cursor[0] - 20.0) as i64,
                        (self.cursor[1] - 20.0) as i64,
                    );
                }
            }
            if let Some(foreground) = &self.foreground {
                image::imageops::overlay(&mut image, foreground, 0, 0);
            }
            self.cache = Some((self.revision, image));
        }
        let (revision, image) = self.cache.as_ref().expect("HUD composed");
        (image, *revision)
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn proficiency_uses_native_fives_stars_and_twenty_emblem() {
        assert_eq!(super::proficiency_marks(1), vec![("Weaponlevel1", [0, 0])]);
        assert_eq!(
            super::proficiency_marks(12),
            vec![
                ("Weaponlevel5", [0, 4]),
                ("Weaponlevel5", [26, 4]),
                ("Weaponlevel1", [48, 0]),
                ("Weaponlevel1", [62, 0])
            ]
        );
        assert_eq!(
            super::proficiency_marks(4).last(),
            Some(&("Weaponlevel1", [14, 16]))
        );
        assert_eq!(
            super::proficiency_marks(20),
            vec![("Weaponlevel20", [38, 4])]
        );
        assert!(super::proficiency_marks(u16::MAX).is_empty());
    }
    use super::*;
    #[test]
    fn currency_labels_keep_native_grouping_and_unknown_values() {
        assert_eq!(balance_text("4994918".into()), "4,994,918");
        assert_eq!(balance_text("1000".into()), "1,000");
        assert_eq!(balance_text("0".into()), "0");
        assert_eq!(balance_text("--".into()), "--");
    }
    #[test]
    fn native_quality_lights_keep_grade_and_family_filters_separate_from_slots() {
        assert_eq!(quality_effect(420339, 4), Some("FireLight"));
        assert_eq!(quality_effect(420338, 4), Some("RedLight"));
        assert_eq!(quality_effect(420337, 4), Some("BlueLight"));
        assert_eq!(quality_effect(420336, 4), Some("RoyalBlueLight"));
        for kind in [420335, 700009, 800000, 1_000_009, u32::MAX] {
            assert_eq!(quality_effect(kind, 4), None);
        }
        assert_eq!(quality_effect(1_000_009, 9), Some("FireLight"));
        assert_eq!(quality_effect(700009, 7), Some("FireLight"));
    }
    #[test]
    fn panels_and_picking_share_edge_anchors_in_wide_and_odd_widths() {
        for width in [1024, 1365, 1366, 2048] {
            let left = placed_rect(
                Some(Panel::Equipment),
                true,
                width,
                Action::Item(1),
                [193.0, 134.0, 40.0, 40.0],
            );
            assert_eq!(left[0], 193.0);
            let right = placed_rect(
                Some(Panel::Status),
                true,
                width,
                Action::Item(2),
                [782.0, 28.0, 40.0, 40.0],
            );
            assert_eq!(right[0], width as f32 - 242.0);
            let hud = placed_rect(
                None,
                false,
                width,
                Action::Status,
                [502.0, 721.0, 46.0, 22.0],
            );
            assert_eq!(hud[0], 502.0 + ((width - 1024) / 2) as f32);
            assert_eq!(
                placed_rect(
                    Some(Panel::Status),
                    true,
                    width,
                    Action::CloseBattlePower,
                    [412.0, 445.0, 63.0, 20.0]
                )[0],
                412.0
            );
        }
    }
    #[test]
    fn painted_button_bounds_exclude_transparent_atlas_padding() {
        let mut selected = RgbaImage::new(50, 50);
        selection_border(&mut selected, [3.0, 4.0, 40.0, 40.0]);
        for (x, y) in [(3, 4), (42, 4), (3, 43), (42, 43), (3, 20), (42, 20)] {
            assert_eq!(selected.get_pixel(x, y)[3], 255);
        }
        assert_eq!(selected.get_pixel(20, 20)[3], 0);
    }
    #[test]
    fn exposed_gauge_rim_cannot_copy_the_rectangular_panel_joint_or_cover_native_art() {
        let atlas = RgbaImage::from_pixel(256, 256, image::Rgba([255; 4]));
        let rim = exposed_gauge_rim(&atlas);
        assert_eq!(rim.dimensions(), (6, 100));
        assert_eq!(rim.get_pixel(5, 56)[3], 255);
        for y in 80..100 {
            for x in 0..6 {
                assert_eq!(rim.get_pixel(x, y)[3], 0);
            }
        }
        assert_eq!(rim.get_pixel(0, 0)[3], 0);
    }
    #[test]
    fn wider_footer_continues_native_edge_rows_without_seams_or_stretching_controls() {
        let reference =
            RgbaImage::from_fn(1024, 768, |x, y| image::Rgba([x as u8, y as u8, 80, 255]));
        let mut image = footer_backing(&reference, 1366);
        let right = 171 + 1024;
        for y in 695..768 {
            assert_eq!(image.get_pixel(right, y), reference.get_pixel(1023, y));
            assert_eq!(
                image.get_pixel(right + 31, y),
                image.get_pixel(right + 32, y)
            );
            assert_eq!(
                image.get_pixel(right + 63, y),
                image.get_pixel(right + 64, y)
            );
        }
        for x in [0, 171, 1195, 1365] {
            assert_eq!(image.get_pixel(x, 694)[3], 0);
            assert_eq!(image.get_pixel(x, 695)[3], 255);
            assert_eq!(image.get_pixel(x, 767)[3], 255);
        }
        let foreground = RgbaImage::from_pixel(1024, 1, image::Rgba([1, 2, 3, 255]));
        image::imageops::overlay(&mut image, &foreground, 171, 740);
        assert_eq!(
            *image.get_pixel(171 + 502, 740),
            image::Rgba([1, 2, 3, 255])
        );
        for x in [0.0, 1365.0] {
            assert!(inside(
                View::point([x, 730.0], [1366.0, 768.0]),
                footer_band(1366, 768)
            ));
            assert!(!inside(
                View::point([x, 694.0], [1366.0, 768.0]),
                footer_band(1366, 768)
            ));
        }
    }
    #[test]
    fn gauge_fraction_preserves_the_original_74_row_registration() {
        let mut image = RgbaImage::new(128, 128);
        for y in 3..74 {
            image.put_pixel(8, y, image::Rgba([255, 0, 0, 255]));
        }
        assert_eq!(gauge_crop(&image, 100, 100), Some([0, 0, 128, 74]));
        assert_eq!(gauge_crop(&image, 50, 100), Some([0, 37, 128, 37]));
        assert_eq!(gauge_crop(&image, 0, 100), None);
        assert_eq!(gauge_crop(&image, 100, 0), None);
        assert_eq!(gauge_crop(&image, 200, 100), Some([0, 0, 128, 74]));
    }
    #[test]
    fn empty_spouse_and_left_edge_status_picking_remain_consistent() {
        for name in ["", " ", "None", "无", "無"] {
            assert_eq!(spouse_label(name), "--");
        }
        assert_eq!(spouse_label("Alice"), "Alice");
        let r = reference_rect([1366.0, 768.0]);
        let mut p = View::point([20.0, 200.0], [1366.0, 768.0]);
        p[0] += (logical_width([1366.0, 768.0]) as f32 - 1024.0) * 0.5;
        assert_eq!(p, [20.0, 200.0]);
        assert_eq!(r[0], 171.0);
    }
    #[test]
    fn hud_is_centered_and_never_stretched_or_scene_zoomed() {
        assert_eq!(reference_rect([1366.0, 768.0]), [171.0, 0.0, 1024.0, 768.0]);
        assert_eq!(viewport_rect([800.0, 600.0]), [0.0, 0.0, 800.0, 600.0]);
        assert_eq!(
            reference_rect([1920.0, 1080.0]),
            [448.0, 0.0, 1024.0, 1080.0]
        );
        assert_eq!(
            View::point([448.0 + 502.0, 1033.0], [1920.0, 1080.0]),
            [502.0, 1033.0]
        );
        let p = View::point([171.0 + 652.0, 746.0], [1366.0, 768.0]);
        assert!(inside(p, [652.0, 746.0, 46.0, 22.0]));
        assert!(!inside([652.0, 745.0], [652.0, 746.0, 46.0, 22.0]));
    }
    #[test]
    fn preferences_reject_nonfinite_and_out_of_range_volume() {
        let mut p = Preferences {
            music: f32::NAN,
            sound: 9.0,
            ..Default::default()
        };
        p.validate();
        assert_eq!(p.music, 1.0);
        assert_eq!(p.sound, 1.0);
    }
    #[test]
    fn cached_shortcuts_must_be_unique_letters_and_cannot_capture_escape_or_enter() {
        let mut p = Preferences {
            bindings: *b"IIEOR",
            ..Preferences::default()
        };
        p.validate();
        assert_eq!(p.bindings, *b"ICEOR");
        p.bindings = [27, b'C', b'E', b'O', 13];
        p.validate();
        assert_eq!(p.bindings, *b"ICEOR");
        p.bindings = *b"ABCDE";
        p.validate();
        assert_eq!(p.bindings, *b"ABCDE");
    }
}
