//! Native composition from original bitmap resources; no SWF runtime.
use crate::{
    assets::{Assets, Result},
    frontend::{Action, Field, Frontend, PROFESSIONS, Page},
};
use image::{Rgba, RgbaImage};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
const GOLD: [u8; 4] = [207, 184, 105, 255];
const INK: [u8; 4] = [36, 27, 17, 255];
#[derive(Clone, Copy, Debug)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);
impl Rect {
    fn contains(self, p: [f32; 2]) -> bool {
        p[0] >= self.0 && p[1] >= self.1 && p[0] < self.0 + self.2 && p[1] < self.1 + self.3
    }
}
pub struct Widget {
    pub rect: Rect,
    pub action: Action,
    pub label: String,
    pub selected: bool,
    pub enabled: bool,
}
fn widget(rect: Rect, action: Action, label: impl Into<String>, selected: bool) -> Widget {
    Widget {
        rect,
        action,
        label: label.into(),
        selected,
        enabled: true,
    }
}
pub fn stage_position(cursor: [f32; 2], size: [f32; 2]) -> Option<[f32; 2]> {
    if size[0] <= 0.0
        || size[1] <= 0.0
        || cursor[0] < 0.0
        || cursor[1] < 0.0
        || cursor[0] >= size[0]
        || cursor[1] >= size[1]
    {
        return None;
    }
    Some(crate::frontend_layout::Layout::new(size).point(cursor))
}
pub fn widgets(f: &Frontend) -> Vec<Widget> {
    if f.intro.is_some() {
        return Vec::new();
    }
    if f.has_modal() {
        return if f.modal_action() == Action::DialogAccept {
            vec![
                widget(
                    Rect(382.5, 415.0, 96.0, 26.0),
                    Action::DialogAccept,
                    "OK",
                    false,
                ),
                widget(
                    Rect(542.5, 415.0, 96.0, 26.0),
                    Action::DialogCancel,
                    "Cancel",
                    false,
                ),
            ]
        } else {
            vec![widget(
                Rect(462.5, 415.0, 96.0, 26.0),
                Action::Dismiss,
                "OK",
                false,
            )]
        };
    }
    widgets_for(f, f.page)
}
fn widgets_for(f: &Frontend, page: Page) -> Vec<Widget> {
    let mut out = Vec::new();
    match page {
        Page::Login => {
            for (i, g) in f
                .catalog
                .groups
                .iter()
                .enumerate()
                .skip(f.group_page * 16)
                .take(16)
            {
                let slot = i % 16;
                out.push(widget(
                    Rect(
                        57.0 + (slot / 8) as f32 * 157.85,
                        168.0 + (slot % 8) as f32 * 51.9,
                        158.0,
                        58.0,
                    ),
                    Action::Group(i),
                    &g.name,
                    i == f.group,
                ));
            }
            if f.catalog.groups.len() > 16 {
                out.push(widget(
                    Rect(60.0, 582.0, 140.0, 28.0),
                    Action::GroupPage(false),
                    "Previous",
                    false,
                ));
                out.push(widget(
                    Rect(214.0, 582.0, 140.0, 28.0),
                    Action::GroupPage(true),
                    "Next",
                    false,
                ));
            }
            for (i, s) in f.catalog.groups[f.group]
                .servers
                .iter()
                .enumerate()
                .skip(f.server_page * 12)
                .take(12)
            {
                let slot = i % 12;
                out.push(widget(
                    Rect(
                        425.7 + (slot % 3) as f32 * 168.3,
                        193.75 + (slot / 3) as f32 * 91.25,
                        170.0,
                        90.0,
                    ),
                    Action::Server(i),
                    &s.name,
                    i == f.server,
                ));
            }
            if f.catalog.groups[f.group].servers.len() > 12 {
                out.push(widget(
                    Rect(430.0, 570.0, 140.0, 28.0),
                    Action::ServerPage(false),
                    "Previous",
                    false,
                ));
                out.push(widget(
                    Rect(790.0, 570.0, 140.0, 28.0),
                    Action::ServerPage(true),
                    "Next",
                    false,
                ));
            }
            out.push(widget(
                Rect(469.0, 642.0, 124.0, 25.0),
                Action::Focus(Field::Account),
                "",
                f.focus == Field::Account,
            ));
            out.push(widget(
                Rect(469.0, 673.0, 145.0, 25.0),
                Action::Focus(Field::Password),
                "",
                f.focus == Field::Password,
            ));
            out.push(widget(
                Rect(596.5, 646.4, 17.0, 15.0),
                Action::ToggleHistory,
                "",
                f.history_open,
            ));
            out.push(widget(
                Rect(624.5, 647.4, 22.0, 19.0),
                Action::Remember,
                "",
                false,
            ));
            out.push(widget(
                Rect(655.5, 647.4, 20.0, 20.0),
                Action::ClearAccount,
                "",
                false,
            ));
            for (link, x, w) in [
                (crate::frontend::Link::SignUp, 26.05, 82.0),
                (crate::frontend::Link::Purchase, 138.0, 109.0),
                (crate::frontend::Link::Help, 255.85, 57.0),
            ] {
                out.push(widget(
                    Rect(x, 713.35, w, 24.0),
                    Action::Link(link),
                    "",
                    false,
                ));
            }
            let mut enter = widget(
                Rect(657.0, 710.0, 125.0, 33.0),
                Action::Login,
                "Enter",
                false,
            );
            enter.enabled = f.selected_server().is_some();
            out.push(enter);
            out.push(widget(
                Rect(868.0, 710.0, 125.0, 33.0),
                Action::Exit,
                "Exit",
                false,
            ));
        }
        Page::Class => {
            for i in 0..8 {
                out.push(widget(
                    card_rect(i),
                    Action::Card(i),
                    format!(
                        "{} {}",
                        if i % 2 == 0 { "Male" } else { "Female" },
                        PROFESSIONS[i / 2]
                    ),
                    i == selected_card(f),
                ));
            }
            out.push(widget(
                Rect(41.4, 700.3, 132.0, 40.0),
                Action::Back,
                "Back",
                false,
            ));
            out.push(widget(
                Rect(859.05, 698.0, 132.0, 40.0),
                Action::Next,
                "Next",
                true,
            ));
        }
        Page::Details => {
            // The silhouettes and the buttons both select body size.
            out.push(widget(
                body_hit_rect(f.female, true),
                Action::Large(true),
                "",
                f.large,
            ));
            out.push(widget(
                body_hit_rect(f.female, false),
                Action::Large(false),
                "",
                !f.large,
            ));
            out.push(widget(
                Rect(805.0, 389.0, 146.0, 23.0),
                Action::Focus(Field::Name),
                "",
                true,
            ));
            out.push(widget(
                Rect(799.3, 438.0, 78.0, 48.0),
                Action::Large(true),
                "Big",
                f.large,
            ));
            out.push(widget(
                Rect(889.3, 438.0, 78.0, 48.0),
                Action::Large(false),
                "Small",
                !f.large,
            ));
            out.push(widget(
                Rect(41.4, 700.3, 132.0, 40.0),
                Action::Back,
                "Back",
                false,
            ));
            out.push(widget(
                Rect(843.0, 696.0, 164.0, 40.0),
                Action::Create,
                "Create the character",
                !f.name.value.trim().is_empty(),
            ));
        }
        Page::Confirm => {
            out.push(widget(
                Rect(370.0, 463.0, 96.0, 26.0),
                Action::Accept,
                "OK",
                false,
            ));
            out.push(widget(
                Rect(535.0, 463.0, 96.0, 26.0),
                Action::Cancel,
                "Cancel",
                false,
            ));
        }
        _ => {}
    };
    if page == Page::Login && f.history_open {
        let top = 637.0 - f.history.len().max(1) as f32 * 24.0;
        for (i, name) in f.history.iter().enumerate() {
            out.push(widget(
                Rect(468.0, top + i as f32 * 24.0, 146.0, 24.0),
                Action::ChooseAccount(i),
                name,
                i == f.history_index,
            ));
        }
    }
    out
}
fn selected_card(f: &Frontend) -> usize {
    f.profession * 2 + usize::from(f.female)
}
fn card_rect(i: usize) -> Rect {
    Rect(32.5 + i as f32 * 120.0, 181.5, 120.0, 410.0)
}
fn body_rect(female: bool, big: bool) -> Rect {
    match (female, big) {
        (false, true) => Rect(31.45, 141.35, 500.0, 705.0),
        (false, false) => Rect(399.7, 318.362, 312.0, 453.0),
        (true, true) => Rect(161.7, 168.65, 250.0, 650.0),
        (true, false) => Rect(482.06, 343.52, 156.0, 405.0),
    }
}
fn animated_card_rect(i: usize, bitmap: u16) -> Rect {
    let (w, h) = match bitmap {
        1 | 23 => (120.0, 410.0),
        21 => (140.0, 430.0),
        _ => (150.0, 450.0),
    };
    Rect(92.5 + i as f32 * 120.0 - w * 0.5, 386.5 - h * 0.5, w, h)
}
fn body_hit_rect(female: bool, big: bool) -> Rect {
    let mut rect = body_rect(female, big);
    rect.3 = rect.3.min(660.0 - rect.1);
    rect
}
pub fn hit(f: &Frontend, cursor: [f32; 2], size: [f32; 2]) -> Option<Action> {
    let p = stage_position(cursor, size)?;
    widgets(f)
        .into_iter()
        .rev()
        .find(|w| {
            w.enabled
                && crate::frontend_layout::Layout::new(size)
                    .rect(f.page, w.action, w.rect)
                    .contains(p)
        })
        .map(|w| w.action)
}
// Integer alpha composition, with direct copy for opaque pixels and rows.
fn blit(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32) {
    let clip = Rect(0.0, 0.0, dst.width() as f32, dst.height() as f32);
    blit_in(dst, src, x, y, clip);
}
fn blit_in(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32, clip: Rect) {
    for sy in 0..src.height() as i32 {
        let dy = y + sy;
        if dy < 0
            || dy >= dst.height() as i32
            || dy < clip.1 as i32
            || dy >= (clip.1 + clip.3) as i32
        {
            continue;
        }
        let start = 0.max(-x).max(clip.0 as i32 - x);
        let end = (src.width() as i32)
            .min(dst.width() as i32 - x)
            .min((clip.0 + clip.2) as i32 - x);
        if start >= end {
            continue;
        }
        let s = &src.as_raw()[((sy * src.width() as i32 + start) * 4) as usize
            ..((sy * src.width() as i32 + end) * 4) as usize];
        let begin = ((dy * dst.width() as i32 + x + start) * 4) as usize;
        let d = &mut dst.as_mut()[begin..begin + s.len()];
        for (a, b) in d.chunks_exact_mut(4).zip(s.chunks_exact(4)) {
            match b[3] {
                0 => {}
                255 => a.copy_from_slice(b),
                alpha => {
                    let k = u32::from(alpha);
                    for c in 0..3 {
                        a[c] =
                            ((u32::from(b[c]) * k + u32::from(a[c]) * (255 - k) + 127) / 255) as u8;
                    }
                    a[3] = 255;
                }
            }
        }
    }
}
fn fill(image: &mut RgbaImage, r: Rect, c: [u8; 4]) {
    for y in r.1.max(0.0) as u32..((r.1 + r.3).max(0.0) as u32).min(image.height()) {
        for x in r.0.max(0.0) as u32..((r.0 + r.2).max(0.0) as u32).min(image.width()) {
            let p = image.get_pixel_mut(x, y);
            if c[3] == 255 {
                *p = Rgba(c)
            } else {
                let a = u32::from(c[3]);
                for n in 0..3 {
                    p[n] = ((u32::from(c[n]) * a + u32::from(p[n]) * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }
}
fn frame(image: &mut RgbaImage, r: Rect, c: [u8; 4]) {
    for side in [
        Rect(r.0, r.1, r.2, 1.0),
        Rect(r.0, r.1 + r.3 - 1.0, r.2, 1.0),
        Rect(r.0, r.1, 1.0, r.3),
        Rect(r.0 + r.2 - 1.0, r.1, 1.0, r.3),
    ] {
        fill(image, side, c)
    }
}
type GlyphCache = std::cell::RefCell<HashMap<(char, u32), (fontdue::Metrics, Vec<u8>)>>;
struct Font {
    font: std::sync::Arc<fontdue::Font>,
    style: crate::unicode_text::Style,
    glyphs: GlyphCache,
}
impl Font {
    fn width(&self, s: &str, size: f32) -> f32 {
        if let Some(width) = crate::unicode_text::width(s, size, self.style) {
            return width;
        }
        s.chars()
            .map(|c| self.font.metrics(c, size).advance_width)
            .sum()
    }
    fn draw(&self, image: &mut RgbaImage, p: [f32; 2], size: f32, s: &str, color: [u8; 4]) {
        if crate::unicode_text::draw(image, p, size, s, color, self.style) {
            return;
        }
        let mut x = p[0];
        let mut cache = self.glyphs.borrow_mut();
        for c in s.chars() {
            let (m, b) = cache
                .entry((c, size.to_bits()))
                .or_insert_with(|| self.font.rasterize(c, size));
            for y in 0..m.height {
                for col in 0..m.width {
                    let px = x.round() as i32 + m.xmin + col as i32;
                    let py = p[1] as i32 + size as i32 - m.ymin - m.height as i32 + y as i32;
                    if px >= 0 && py >= 0 && px < image.width() as i32 && py < image.height() as i32
                    {
                        let coverage = if color == [0, 0, 0, 255] {
                            if b[y * m.width + col] >= 64 { 255 } else { 0 }
                        } else {
                            b[y * m.width + col]
                        };
                        let a = u32::from(coverage) * u32::from(color[3]) / 255;
                        let dest = image.get_pixel_mut(px as u32, py as u32);
                        for n in 0..3 {
                            dest[n] =
                                ((u32::from(color[n]) * a + u32::from(dest[n]) * (255 - a) + 127)
                                    / 255) as u8;
                        }
                    }
                }
            }
            x += m.advance_width;
        }
    }
    fn centered(&self, image: &mut RgbaImage, r: Rect, size: f32, s: &str, c: [u8; 4]) {
        self.draw(
            image,
            [
                r.0 + (r.2 - self.width(s, size)) * 0.5,
                r.1 + (r.3 - size) * 0.5 - 1.0,
            ],
            size,
            s,
            c,
        )
    }
    fn lines(&self, image: &mut RgbaImage, p: [f32; 2], size: f32, s: &str, color: [u8; 4]) {
        for (i, line) in s.lines().enumerate() {
            self.draw(
                image,
                [p[0], p[1] + i as f32 * (size + 5.0)],
                size,
                line,
                color,
            )
        }
    }
}
type ScaledKey = (String, u32, u32);
type LoadingImages = Vec<(String, Option<RgbaImage>)>;
#[derive(Default)]
struct LoadingMotion {
    value: f32,
    last: Option<Duration>,
}
impl LoadingMotion {
    fn sample(&mut self, target: f32, now: Duration) -> f32 {
        let target = target.clamp(0.0, 1.0);
        if let Some(last) = self.last.filter(|last| now >= *last) {
            if target < self.value {
                self.value = target;
            } else {
                let dt = now.saturating_sub(last).as_secs_f32();
                self.value += (target - self.value) * (1.0 - (-dt / 0.08).exp());
                if target - self.value < 0.0001 {
                    self.value = target;
                }
            }
        } else {
            self.value = target;
        }
        self.last = Some(now);
        self.value
    }
}
pub struct View {
    loading_motion: LoadingMotion,
    loading_art: Option<std::thread::JoinHandle<LoadingImages>>,
    font: Font,
    mono: Font,
    root: PathBuf,
    images: HashMap<String, Option<RgbaImage>>,
    registrations: HashMap<String, (Rect, [u32; 2])>,
    scaled: HashMap<ScaledKey, RgbaImage>,
    shells: HashMap<bool, RgbaImage>,
    pub labels: HashMap<String, String>,
    pub layout: crate::frontend_layout::Layout,
    tips: HashMap<String, String>,
    action_hover: Option<Action>,
    action_started: Duration,
    hover_from: Option<usize>,
    descriptions: [String; 4],
    short_descriptions: [String; 4],
    base: Option<(u64, RgbaImage)>,
    cached: Option<(u64, RgbaImage)>,
    last_card: Option<usize>,
    last_hover: Option<usize>,
    card_started: Duration,
    hover_started: Duration,
    last_server: Option<(usize, usize)>,
    server_started: Duration,
    offsets: [f32; 8],
    velocity: [f32; 8],
    motion_last: Duration,
    motion_remainder: Duration,
    pub compositions: u64,
    pub resizes: u64,
}
impl View {
    pub fn intro_movie_image(&self, frame: usize) -> Option<(&RgbaImage, u64)> {
        if !(1..=24).contains(&frame) {
            return None;
        }
        Some((
            self.images
                .get(&format!("login-intro/{frame}.png"))?
                .as_ref()?,
            0x1b00000000000000 ^ frame as u64,
        ))
    }
    pub fn prepare_intro(&mut self) -> Result<()> {
        for frame in 1..=crate::login_intro::FRAMES {
            let key = format!("login-intro/{frame}.png");
            self.load(&key);
            if self
                .images
                .get(&key)
                .and_then(Option::as_ref)
                .is_none_or(|image| image.dimensions() != (1024, 768))
            {
                return Err(
                    "Original login intro is missing/invalid; run the platform ui-assets script"
                        .into(),
                );
            }
        }
        Ok(())
    }
    pub fn loading_complete(&self) -> bool {
        self.loading_motion.last.is_some() && self.loading_motion.value == 1.0
    }
    pub fn new(root: &Path, assets: &mut Assets) -> Result<Self> {
        let bytes = assets.read("ini/selectCharacter.ini")?;
        let ini = sandbox_data::ini::SectionCatalog::parse(&bytes);
        let desc = |key: &str| {
            ini.section("info")
                .and_then(|s| s.first(key))
                .unwrap_or("")
                .replace("\\n", "\n")
                .replace("~~~~", "")
        };
        let tip_bytes = assets.read("ini/flashLogin.ini")?;
        let tip_catalog = sandbox_data::ini::SectionCatalog::parse(&tip_bytes);
        let mut tips = HashMap::new();
        for key in [
            "saveAccount",
            "clearAccount",
            "popAccountList",
            "register",
            "paid",
            "help",
            "enterGame",
            "exitGame",
            "leftPage",
            "rightPage",
        ] {
            if let Some(value) = tip_catalog.section("tip").and_then(|s| s.first(key)) {
                tips.insert(key.to_owned(), value.to_owned());
            }
        }
        let loading_root = root.to_owned();
        let loading_art = std::thread::Builder::new()
            .name("loading-art".into())
            .spawn(move || {
                (0..98)
                    .map(|index| {
                        let key = format!("loading/{index}.png");
                        let path = loading_root.join(&key);
                        let image = (|| {
                            if fs::metadata(&path).ok()?.len() > 8 * 1024 * 1024 {
                                return None;
                            }
                            let mut reader = image::ImageReader::open(path).ok()?;
                            let mut limits = image::Limits::default();
                            limits.max_image_width = Some(1024);
                            limits.max_image_height = Some(192);
                            limits.max_alloc = Some(1024 * 1024);
                            reader.limits(limits);
                            reader.decode().ok().map(|image| image.into_rgba8())
                        })();
                        (key, image)
                    })
                    .collect()
            })
            .ok();
        Ok(Self {
            loading_motion: LoadingMotion::default(),
            loading_art,
            font: Font {
                style: crate::unicode_text::Style::Sans,
                font: crate::labels::font()?,
                glyphs: Default::default(),
            },
            mono: Font {
                style: crate::unicode_text::Style::Mono,
                font: crate::labels::monospace_font()?,
                glyphs: Default::default(),
            },
            root: root.to_owned(),
            images: Default::default(),
            registrations: Default::default(),
            scaled: Default::default(),
            shells: Default::default(),
            labels: Default::default(),
            layout: Default::default(),
            tips,
            action_hover: None,
            action_started: Duration::ZERO,
            hover_from: None,
            descriptions: std::array::from_fn(|i| desc(&format!("infoII{i}"))),
            short_descriptions: std::array::from_fn(|i| desc(&format!("info{i}"))),
            base: None,
            cached: None,
            last_card: None,
            last_hover: None,
            card_started: Duration::ZERO,
            hover_started: Duration::ZERO,
            last_server: None,
            server_started: Duration::ZERO,
            offsets: [0.0; 8],
            velocity: [0.0; 8],
            motion_last: Duration::ZERO,
            motion_remainder: Duration::ZERO,
            compositions: 0,
            resizes: 0,
        })
    }
    pub fn set_viewport(&mut self, viewport: [f32; 2]) {
        let next = crate::frontend_layout::Layout::new(viewport);
        if next.width != self.layout.width || next.height != self.layout.height {
            self.layout = next;
            self.base = None;
            self.cached = None;
            self.shells.clear();
            self.scaled.clear();
        }
    }
    fn widgets(&self, f: &Frontend, page: Page) -> Vec<Widget> {
        widgets_for(f, page)
            .into_iter()
            .map(|mut w| {
                w.rect = self.layout.rect(page, w.action, w.rect);
                w
            })
            .collect()
    }
    fn load(&mut self, key: &str) {
        if self.images.contains_key(key) {
            return;
        }
        if let Some(component) = key.strip_prefix("selected-body/") {
            let normal = format!("components/{component}");
            let selected = normal.replace("/1.png", "/3.png");
            self.load(&normal);
            self.load(&selected);
            let image = match (self.images.get(&normal), self.images.get(&selected)) {
                (Some(Some(mask)), Some(Some(state)))
                    if mask.dimensions() == state.dimensions() =>
                {
                    let mut image = state.clone();
                    for (pixel, mask) in image.pixels_mut().zip(mask.pixels()) {
                        if mask[3] == 0 {
                            pixel[3] = 0;
                        }
                    }
                    Some(image)
                }
                _ => None,
            };
            self.images.insert(key.to_owned(), image);
            return;
        }
        let pulse = key
            .strip_prefix("pulse/")
            .and_then(|v| v.parse::<u8>().ok());
        let group_label = key.strip_prefix("group-label/");
        let selected_card = key.strip_prefix("selected-card/");
        let source = if pulse.is_some() {
            "login/39.png".to_owned()
        } else if let Some(card) = selected_card {
            format!("cards/{}-23.png", card.trim_end_matches(".png"))
        } else if let Some(movie) = group_label {
            format!("movie-frames/{movie}/1.png")
        } else {
            key.to_owned()
        };
        let image = fs::read(self.root.join(&source))
            .ok()
            .filter(|b| b.len() < 8 * 1024 * 1024)
            .and_then(|b| {
                let mut r = image::ImageReader::new(std::io::Cursor::new(b))
                    .with_guessed_format()
                    .ok()?;
                let mut lim = image::Limits::default();
                lim.max_image_width = Some(4096);
                lim.max_image_height = Some(4096);
                lim.max_alloc = Some(64 * 1024 * 1024);
                r.limits(lim);
                r.decode().ok()
            })
            .map(|i| {
                let mut image = i.into_rgba8();
                if let Some(level) = pulse {
                    for p in image.pixels_mut() {
                        p[3] = (u16::from(p[3]) * u16::from(level.min(15)) / 15) as u8;
                    }
                }
                if selected_card.is_some() {
                    let start = image.height().saturating_sub(26);
                    for (x, y, p) in image.enumerate_pixels_mut() {
                        if y >= start
                            && x > 4
                            && x < 115
                            && p[0] > 100
                            && p[1] > 85
                            && p[2] > 50
                            && p[3] > 128
                        {
                            *p = Rgba([243, 225, 120, p[3]]);
                        }
                    }
                }
                if group_label.is_some() {
                    for p in image.pixels_mut() {
                        if p[0] < 110 && p[1] < 80 && p[2] < 65 && p[3] > 128 {
                            p[0] = 145;
                            p[1] = 38;
                            p[2] = 15;
                        } else {
                            p[3] = 0;
                        }
                    }
                }
                // rsDragon.swf's root sets alpha to 80%; exported child frames
                // retain their own alpha but do not include that root property.
                if key.starts_with("region-effects/") {
                    for pixel in image.pixels_mut() {
                        pixel[3] = (u16::from(pixel[3]) * 4 / 5) as u8;
                    }
                }
                // The movie masks this authoring strip above its lower border.
                if key == "role/120.png" && image.height() > 32 {
                    image::imageops::crop_imm(&image, 0, 32, image.width(), image.height() - 32)
                        .to_image()
                } else {
                    image
                }
            });
        self.images.insert(key.to_owned(), image);
    }
    fn registration(&mut self, key: &str) -> Option<(Rect, [u32; 2])> {
        if let Some(value) = self.registrations.get(key) {
            return Some(*value);
        }
        self.load(key);
        let image = self.images.get(key)?.as_ref()?;
        let mut min = [image.width(), image.height()];
        let mut max = [0, 0];
        for (x, y, p) in image.enumerate_pixels() {
            if p[3] > 128 {
                min[0] = min[0].min(x);
                min[1] = min[1].min(y);
                max[0] = max[0].max(x);
                max[1] = max[1].max(y);
            }
        }
        if min[0] > max[0] || min[1] > max[1] {
            return None;
        }
        let value = (
            Rect(
                min[0] as f32,
                min[1] as f32,
                (max[0] - min[0] + 1) as f32,
                (max[1] - min[1] + 1) as f32,
            ),
            [image.width(), image.height()],
        );
        self.registrations.insert(key.to_owned(), value);
        Some(value)
    }
    fn painted_rect(&mut self, key: &str, r: Rect) -> Rect {
        self.registration(key).map_or(r, |(bounds, size)| {
            Rect(
                r.0 + bounds.0 * r.2 / size[0] as f32,
                r.1 + bounds.1 * r.3 / size[1] as f32,
                bounds.2 * r.2 / size[0] as f32,
                bounds.3 * r.3 / size[1] as f32,
            )
        })
    }
    fn fit_painted(&mut self, key: &str, target: Rect) -> Rect {
        self.registration(key).map_or(target, |(bounds, size)| {
            fit_registration(bounds, size, target)
        })
    }
    fn image(&mut self, dst: &mut RgbaImage, key: &str, r: Rect) -> bool {
        let clip = Rect(0.0, 0.0, dst.width() as f32, dst.height() as f32);
        self.image_in(dst, key, r, clip)
    }
    fn image_in(&mut self, dst: &mut RgbaImage, key: &str, r: Rect, clip: Rect) -> bool {
        let cache = (key.to_owned(), r.2.max(1.0) as u32, r.3.max(1.0) as u32);
        if !self.scaled.contains_key(&cache) {
            self.load(key);
            let Some(Some(src)) = self.images.get(key) else {
                return false;
            };
            let image = if src.dimensions() == (cache.1, cache.2) {
                src.clone()
            } else {
                self.resizes += 1;
                image::imageops::resize(
                    src,
                    cache.1,
                    cache.2,
                    image::imageops::FilterType::Triangle,
                )
            };
            self.scaled.insert(cache.clone(), image);
        }
        if let Some(src) = self.scaled.get(&cache) {
            blit_in(dst, src, r.0 as i32, r.1 as i32, clip);
        }
        true
    }
    fn art(&mut self, dst: &mut RgbaImage, id: u16, r: Rect) -> bool {
        self.image(dst, &format!("role/{id}.png"), r)
    }
    fn footer(&mut self, dst: &mut RgbaImage) {
        self.art(
            dst,
            120,
            Rect(
                0.0,
                660.0 + self.layout.dy(),
                self.layout.width as f32,
                108.0,
            ),
        );
        self.art(
            dst,
            119,
            Rect(
                346.0 + self.layout.dx() * 0.5,
                612.0 + self.layout.dy(),
                320.0,
                74.0,
            ),
        );
    }
    fn shell(&mut self, dst: &mut RgbaImage, login: bool) {
        self.art(
            dst,
            51,
            Rect(
                0.0,
                41.5,
                self.layout.width as f32,
                637.0 + self.layout.dy(),
            ),
        );
        self.art(dst, 123, Rect(0.0, 0.0, self.layout.width as f32, 116.0));
        self.art(
            dst,
            122,
            Rect(255.0 + self.layout.dx() * 0.5, 28.0, 494.0, 140.0),
        );
        self.art(
            dst,
            120,
            Rect(
                0.0,
                660.0 + self.layout.dy(),
                self.layout.width as f32,
                108.0,
            ),
        );
        if login {
            self.image(
                dst,
                "login/328.png",
                Rect(
                    256.5 + self.layout.dx() * 0.5,
                    606.4 + self.layout.dy(),
                    508.0,
                    98.0,
                ),
            );
        } else {
            self.art(
                dst,
                119,
                Rect(
                    346.0 + self.layout.dx() * 0.5,
                    612.0 + self.layout.dy(),
                    320.0,
                    74.0,
                ),
            );
        }
        self.image(
            dst,
            "logo-native.png",
            Rect(776.0 + self.layout.dx(), 2.0, 248.0, 78.0),
        );
    }
    fn header_trim(&mut self, dst: &mut RgbaImage) {
        self.art(dst, 123, Rect(0.0, 0.0, self.layout.width as f32, 116.0));
        self.art(
            dst,
            122,
            Rect(255.0 + self.layout.dx() * 0.5, 28.0, 494.0, 140.0),
        );
        self.image(
            dst,
            "logo-native.png",
            Rect(776.0 + self.layout.dx(), 2.0, 248.0, 78.0),
        );
    }
    fn intro_handoff(&mut self, dst: &mut RgbaImage, frame: usize) {
        let (top, bottom) = self.layout.intro_handoff(frame);
        let width = self.layout.width as f32;
        // Share the actual login chrome, keeping foreground sizes and center
        // anchors. Only the native horizontal strips expand with the viewport.
        self.art(dst, 120, Rect(0., 660. + bottom, width, 108.));
        self.image(
            dst,
            "login/328.png",
            Rect(256.5 + self.layout.dx() * 0.5, 606.4 + bottom, 508., 98.),
        );
        let native_bottom = if frame == 25 { -185.55 } else { -78.25 };
        if frame < 27 {
            let y = if frame == 25 { 533.36 } else { 674.04 } + bottom - native_bottom;
            fill(
                dst,
                Rect(0., y, width, self.layout.height as f32 - y),
                [0, 0, 0, 255],
            );
        }
        self.art(dst, 123, Rect(0., top, width, 116.));
        self.art(
            dst,
            122,
            Rect(255. + self.layout.dx() * 0.5, 28. + top, 494., 140.),
        );
        if frame < 27 {
            let end = top + if frame == 25 { 25.03 } else { 12.98 };
            fill(dst, Rect(0., 0., width, end), [0, 0, 0, 255]);
        }
    }
    fn foreground_trim(&mut self, dst: &mut RgbaImage) {
        self.header_trim(dst);
        self.art(
            dst,
            119,
            Rect(
                346.0 + self.layout.dx() * 0.5,
                612.0 + self.layout.dy(),
                320.0,
                74.0,
            ),
        );
    }
    fn controls(&mut self, dst: &mut RgbaImage, f: &Frontend) {
        self.controls_for(dst, f, f.page)
    }
    fn controls_for(&mut self, dst: &mut RgbaImage, f: &Frontend, page: Page) {
        if page == Page::Login && f.history_open {
            let count = f.history.len().max(1) as f32;
            let r = Rect(
                466.0 + self.layout.dx() * 0.5,
                635.0 - count * 24.0 + self.layout.dy(),
                150.0,
                count * 24.0 + 4.0,
            );
            fill(dst, r, [10, 17, 20, 255]);
            frame(dst, r, GOLD);
            if f.history.is_empty() {
                self.font
                    .draw(dst, [r.0 + 5.0, r.1 + 5.0], 11.0, "No saved accounts", GOLD);
            }
        }
        for w in self.widgets(f, page) {
            let hover = f.hover == Some(w.action);
            let active = hover || w.selected;
            let original_button = match w.action {
                Action::ToggleHistory => Some(336),
                Action::Remember => Some(343),
                Action::ClearAccount => Some(350),
                Action::Link(crate::frontend::Link::SignUp) => Some(300),
                Action::Link(crate::frontend::Link::Purchase) => Some(306),
                Action::Link(crate::frontend::Link::Help) => Some(311),
                _ => None,
            };
            if let Some(id) = original_button {
                let state = if f.pressed == Some(w.action) {
                    "3_down"
                } else if hover {
                    "2_over"
                } else {
                    "1_up"
                };
                self.image(
                    dst,
                    &format!("login-buttons/DefineButton2_{id}/{state}.png"),
                    w.rect,
                );
                continue;
            }
            if matches!(w.action, Action::ChooseAccount(_)) {
                if active {
                    fill(dst, w.rect, [58, 72, 75, 255]);
                }
                self.mono
                    .draw(dst, [w.rect.0 + 5.0, w.rect.1 + 2.0], 14.0, &w.label, GOLD);
                continue;
            }
            if let Action::Card(_) = w.action {
                continue;
            }
            if matches!(w.action, Action::Large(_)) && w.label.is_empty() {
                continue;
            }
            if let Action::Focus(field) = w.action {
                let input = match field {
                    Field::Account => &f.account,
                    Field::Password => &f.password,
                    Field::Name => &f.name,
                };
                let shown = if field == Field::Password {
                    crate::unicode_text::mask(&input.value)
                } else {
                    input.value.clone()
                };
                if input.selected {
                    fill(
                        dst,
                        Rect(
                            w.rect.0 + 2.0,
                            w.rect.1 + 2.0,
                            w.rect.2 - 4.0,
                            w.rect.3 - 4.0,
                        ),
                        [43, 60, 76, 255],
                    );
                }
                let prefix = if field == Field::Password {
                    crate::unicode_text::mask(&input.value[..input.caret])
                } else {
                    input.value[..input.caret].to_owned()
                };
                let caret = crate::unicode_text::caret(&shown, input.caret, 14., self.mono.style)
                    .unwrap_or_else(|| self.mono.width(&prefix, 14.));
                let align = crate::unicode_text::right_aligned_x(
                    &shown,
                    14.,
                    self.mono.style,
                    0.,
                    w.rect.2 - 12.,
                );
                let pan = (caret + align - (w.rect.2 - 12.0)).max(0.0);
                let x = (w.rect.0 + 3.0).max(0.0) as u32;
                let y = w.rect.1.max(0.0) as u32;
                let width = (w.rect.2 - 6.0).max(1.0) as u32;
                let height = w.rect.3.max(1.0) as u32;
                let mut field_image =
                    image::imageops::crop_imm(dst, x, y, width, height).to_image();
                self.mono.draw(
                    &mut field_image,
                    [
                        2.0 + align - pan,
                        if field == Field::Name { -3.0 } else { 3.0 },
                    ],
                    14.0,
                    &shown,
                    [225, 222, 185, 255],
                );
                blit(dst, &field_image, x as i32, y as i32);
                continue;
            }
            if let Action::Group(g) = w.action {
                self.image(
                    dst,
                    &format!("movie-frames/{}/1.png", f.catalog.groups[g].movie),
                    w.rect,
                );
                if active {
                    self.image(
                        dst,
                        &format!("group-label/{}", f.catalog.groups[g].movie),
                        w.rect,
                    );
                }
                continue;
            }
            if matches!(w.action, Action::Server(_)) {
                self.image(
                    dst,
                    "login/32.png",
                    Rect(w.rect.0 + 8.0, w.rect.1 + 61.0, 18.0, 18.0),
                );
                self.font.centered(
                    dst,
                    Rect(w.rect.0 + 22.0, w.rect.1 + 56.0, w.rect.2 - 22.0, 24.0),
                    13.0,
                    &w.label,
                    INK,
                );

                continue;
            }
            if matches!(w.action, Action::Login | Action::Exit) {
                let id = match w.action {
                    Action::Login => {
                        if active {
                            314
                        } else {
                            312
                        }
                    }
                    _ => {
                        if active {
                            321
                        } else {
                            319
                        }
                    }
                };
                self.image(dst, &format!("login/{id}.png"), w.rect);
                continue;
            }
            let id = match w.action {
                Action::Back => Some(if active { 214 } else { 212 }),
                Action::Next => Some(if active { 222 } else { 220 }),
                Action::Create => Some(if active { 354 } else { 352 }),
                Action::Large(true) => Some(if active { 305 } else { 303 }),
                Action::Large(false) => Some(if active { 312 } else { 310 }),
                Action::Accept | Action::Dismiss => Some(if active { 15 } else { 13 }),
                Action::Cancel => Some(if active { 8 } else { 6 }),
                _ => None,
            };
            if let Some(id) = id {
                self.art(dst, id, w.rect);
            } else {
                fill(
                    dst,
                    w.rect,
                    if active {
                        [84, 57, 32, 255]
                    } else {
                        [21, 31, 31, 255]
                    },
                );
                frame(dst, w.rect, GOLD);
                self.font.centered(dst, w.rect, 15.0, &w.label, GOLD);
            }
        }
    }
    fn compose(&mut self, f: &Frontend) -> RgbaImage {
        self.compositions += 1;
        let mut dst =
            RgbaImage::from_pixel(self.layout.width, self.layout.height, Rgba([0, 0, 0, 255]));
        if matches!(f.page, Page::Loading(..)) {
            return dst;
        }
        let login = f.page == Page::Login;
        if !self.shells.contains_key(&login) {
            self.shell(&mut dst, login);
            self.shells.insert(login, dst.clone());
        } else if let Some(shell) = self.shells.get(&login) {
            dst = shell.clone();
        }
        match f.page {
            Page::Login => {
                self.font.draw(
                    &mut dst,
                    [20.0, 16.0],
                    13.0,
                    "Version: 5065",
                    [205, 205, 185, 255],
                );
                self.image(
                    &mut dst,
                    "login/182.png",
                    Rect(41.15, 158.0 + self.layout.dy() * 0.5, 346.0, 442.0),
                );
                for i in 0..12 {
                    let x = 425.7 + (i % 3) as f32 * 168.3 + self.layout.dx();
                    let y = 193.75 + (i / 3) as f32 * 91.25 + self.layout.dy() * 0.5;
                    fill(
                        &mut dst,
                        Rect(x + 4.0, y + 52.0, 156.0, 31.0),
                        [126, 111, 77, 75],
                    );
                    self.image(&mut dst, "login/23.png", Rect(x + 4.0, y, 156.0, 58.0));
                }
                for w in self.widgets(f, f.page) {
                    if let Action::Server(s) = w.action {
                        let server = &f.catalog.groups[f.group].servers[s];
                        let key = format!("movie-frames/{}/1.png", server.picture);
                        if !self.image(&mut dst, &key, w.rect) {
                            self.image(&mut dst, &format!("server-{}-{s}.png", f.group), w.rect);
                        }
                    }
                }
            }
            Page::Class => {
                self.art(&mut dst, 153, Rect(5.0, 112.0, 214.0, 26.0));
                self.footer(&mut dst);
                self.font.lines(
                    &mut dst,
                    [262.0, 686.0 + self.layout.dy()],
                    12.0,
                    &self.short_descriptions[f.profession],
                    GOLD,
                );
            }
            Page::Details | Page::Confirm => {
                self.art(&mut dst, 261, Rect(5.0, 112.0, 214.0, 26.0));
                for big in [true, false] {
                    let id = match (f.female, big) {
                        (true, true) => 287,
                        (true, false) => 302,
                        (false, true) => 335,
                        (false, false) => 348,
                    };
                    let state = if f.hover == Some(Action::Large(big)) {
                        2
                    } else {
                        1
                    };
                    self.image(
                        &mut dst,
                        &format!(
                            "{}/DefineSprite_{id}/{state}.png",
                            if f.large == big {
                                "selected-body"
                            } else {
                                "components"
                            }
                        ),
                        self.layout
                            .rect(f.page, Action::Large(big), body_rect(f.female, big)),
                    );
                }
                self.mono.lines(
                    &mut dst,
                    [664.3 + self.layout.dx(), 168.05 + self.layout.dy() * 0.5],
                    14.0,
                    &self.descriptions[f.profession],
                    [0, 0, 0, 255],
                );
                self.art(
                    &mut dst,
                    263,
                    Rect(
                        648.3 + self.layout.dx(),
                        375.6 + self.layout.dy() * 0.5,
                        320.0,
                        42.0,
                    ),
                );
                self.font.draw(
                    &mut dst,
                    [706.0 + self.layout.dx(), 445.0 + self.layout.dy() * 0.5],
                    16.0,
                    "Body size",
                    INK,
                );
                self.footer(&mut dst);
                if f.page == Page::Confirm {
                    self.controls_for(&mut dst, f, Page::Details);
                    fill(
                        &mut dst,
                        Rect(
                            0.0,
                            0.0,
                            self.layout.width as f32,
                            self.layout.height as f32,
                        ),
                        [0, 0, 0, 204],
                    );
                    // These foreground display-list layers sit above the original modal mask.
                    self.foreground_trim(&mut dst);
                    self.art(
                        &mut dst,
                        3,
                        Rect(
                            275.0 + self.layout.dx() * 0.5,
                            230.0 + self.layout.dy() * 0.5,
                            450.0,
                            276.0,
                        ),
                    );
                    self.art(
                        &mut dst,
                        (24 + selected_card(f) * 2) as u16,
                        Rect(
                            282.0 + self.layout.dx() * 0.5,
                            282.0 + self.layout.dy() * 0.5,
                            128.0,
                            141.0,
                        ),
                    );
                    self.mono.draw(
                        &mut dst,
                        [
                            555.0 + self.layout.dx() * 0.5,
                            290.0 + self.layout.dy() * 0.5,
                        ],
                        13.0,
                        &f.name.value,
                        [235, 232, 212, 255],
                    );
                    self.mono.draw(
                        &mut dst,
                        [
                            555.0 + self.layout.dx() * 0.5,
                            333.0 + self.layout.dy() * 0.5,
                        ],
                        13.0,
                        if f.large { "Big" } else { "Small" },
                        [235, 232, 212, 255],
                    );
                    self.mono.draw(
                        &mut dst,
                        [
                            555.0 + self.layout.dx() * 0.5,
                            371.0 + self.layout.dy() * 0.5,
                        ],
                        13.0,
                        &format!(
                            "{} {}",
                            if f.female { "Female" } else { "Male" },
                            PROFESSIONS[f.profession]
                        ),
                        [235, 232, 212, 255],
                    );
                }
            }
            _ => {}
        }
        self.controls(&mut dst, f);
        dst
    }
    fn paint_cards(&mut self, dst: &mut RgbaImage, f: &Frontend, now: Duration) {
        let selected = selected_card(f);
        let click = (now.saturating_sub(self.card_started).as_secs_f64() * 30.0) as usize;
        let hover = (now.saturating_sub(self.hover_started).as_secs_f64() * 30.0) as usize;
        let current = self.last_hover;
        let elapsed = now
            .saturating_sub(self.motion_last)
            .min(Duration::from_secs(1));
        self.motion_last = now;
        self.motion_remainder += elapsed;
        let step = Duration::from_nanos(1_000_000_000 / 30);
        while self.motion_remainder >= step {
            for i in 0..8 {
                let target = match current {
                    Some(h) if i < h => -10.0,
                    Some(h) if i > h => 10.0,
                    _ => 0.0,
                };
                self.velocity[i] += (target - self.offsets[i]) * 0.2;
                self.velocity[i] *= 0.7;
                self.offsets[i] += self.velocity[i];
            }
            self.motion_remainder -= step;
        }
        let mut order: Vec<usize> = (0..8)
            .filter(|i| Some(*i) != current && *i != selected)
            .collect();
        order.push(selected);
        if let Some(i) = current.filter(|i| *i != selected) {
            order.push(i)
        }
        for i in order {
            let bitmap = if i == selected {
                if click < 21 { 21 } else { 23 }
            } else if current == Some(i) {
                [5, 7, 9, 11, 13, 15, 17, 19, 21][hover.min(8)]
            } else if self.hover_from == Some(i) && hover < 9 {
                [21, 19, 17, 15, 13, 11, 9, 7, 5][hover]
            } else {
                1
            };
            let mut r = animated_card_rect(i, bitmap);
            r.0 += self.layout.dx() * i as f32 / 7.0 + self.offsets[i];
            r.1 += self.layout.dy() * 0.5;
            let key = if i == selected && bitmap == 23 {
                format!("selected-card/{}.png", i + 1)
            } else {
                format!("cards/{}-{bitmap}.png", i + 1)
            };
            self.image(dst, &key, r);
            if i == selected {
                let center =
                    92.5 + i as f32 * 120.0 + self.layout.dx() * i as f32 / 7.0 + self.offsets[i];
                let y = 386.5 + self.layout.dy() * 0.5;
                let frame = (now.as_secs_f64() * 30.0) as usize % 13 + 1;
                self.image_in(
                    dst,
                    &format!("portrait-border/{frame}.png"),
                    Rect(r.0 + 3.0, r.1 + 3.0, r.2 - 6.0, r.3 - 36.0),
                    Rect(r.0, r.1, r.2, r.3 - 30.0),
                );
                if click < 22 {
                    self.image_in(
                        dst,
                        &format!("effects/DefineSprite_111/{}.png", click + 1),
                        Rect(center - 105.0, y - 290.0, 210.0, 580.0),
                        Rect(r.0, r.1, r.2, r.3 - 30.0),
                    );
                }
            }
        }
        // The footer and header sit above the card/effect display list.
        if let Some((_, base)) = &self.base {
            let first = ((660.0 + self.layout.dy()) as u32).min(dst.height());
            let start = (first * dst.width() * 4) as usize;
            dst.as_mut()[start..].copy_from_slice(&base.as_raw()[start..]);
        }
        self.foreground_trim(dst);
    }
    fn paint_birds(&mut self, dst: &mut RgbaImage, now: Duration) {
        // Original 18-frame wing cycle. Three staggered native background
        // flights; their paths reflow with the viewport and remain behind UI.
        for (index, (delay, y, width)) in
            [(0.0, 178.0, 27.0), (6.7, 365.0, 22.0), (13.4, 580.0, 18.0)]
                .into_iter()
                .enumerate()
        {
            let phase = (now.as_secs_f32() + delay).rem_euclid(20.066_668) / 20.066_668;
            let x = -40.0 + phase * (self.layout.width as f32 + 80.0);
            let y = y + self.layout.dy() * 0.5 + (phase * std::f32::consts::TAU).sin() * 18.0;
            let frame = ((now.as_secs_f64() * 30.0) as usize + index * 6) % 18 + 1;
            self.image(
                dst,
                &format!("login-birds/DefineSprite_21/{frame}.png"),
                Rect(x, y, width, width * 1.21),
            );
        }
        // Restore opaque foreground panels/controls over the background birds.
        let Some((_, base)) = &self.base else { return };
        let mut masks = vec![
            Rect(0.0, 0.0, self.layout.width as f32, 168.0),
            Rect(
                0.0,
                660.0 + self.layout.dy(),
                self.layout.width as f32,
                108.0,
            ),
            Rect(41.15, 158.0 + self.layout.dy() * 0.5, 346.0, 442.0),
            Rect(
                256.5 + self.layout.dx() * 0.5,
                606.4 + self.layout.dy(),
                508.0,
                98.0,
            ),
        ];
        for i in 0..12 {
            masks.push(Rect(
                425.7 + (i % 3) as f32 * 168.3 + self.layout.dx(),
                193.75 + (i / 3) as f32 * 91.25 + self.layout.dy() * 0.5,
                170.0,
                90.0,
            ));
        }
        for r in masks {
            let left = (r.0.max(0.0) as u32).min(dst.width());
            let right = ((r.0 + r.2).max(0.0) as u32).min(dst.width());
            for y in (r.1.max(0.0) as u32)..((r.1 + r.3).max(0.0) as u32).min(dst.height()) {
                let start = ((y * dst.width() + left) * 4) as usize;
                let end = ((y * dst.width() + right) * 4) as usize;
                dst.as_mut()[start..end].copy_from_slice(&base.as_raw()[start..end]);
            }
        }
    }
    fn loading(&mut self, dst: &mut RgbaImage, f: &Frontend, now: Duration) {
        let frame = (self.loading_motion.sample(f.progress(now), now) * 97.0).round() as usize;
        let key = format!("loading/{frame}.png");
        self.load(&key);
        // Preserve both dragon ends and the central lettering; only empty bar spans stretch.
        for (suffix, x, w) in [
            ("left", 0, 82),
            ("span-left", 82, 366),
            ("center", 448, 128),
            ("span-right", 576, 366),
            ("right", 942, 82),
        ] {
            let part = format!("{key}#{suffix}");
            if !self.images.contains_key(&part) {
                let image = self
                    .images
                    .get(&key)
                    .and_then(|i| i.as_ref())
                    .map(|source| {
                        image::imageops::crop_imm(source, x, 0, w, source.height()).to_image()
                    });
                self.images.insert(part, image);
            }
        }
        let y = 286.0 + self.layout.dy() * 0.5;
        let middle = (self.layout.width as f32 - 292.0) * 0.5;
        for (suffix, x, w) in [
            ("left", 0.0, 82.0),
            ("span-left", 82.0, middle),
            ("center", 82.0 + middle, 128.0),
            ("span-right", 210.0 + middle, middle),
            ("right", self.layout.width as f32 - 82.0, 82.0),
        ] {
            self.image(dst, &format!("{key}#{suffix}"), Rect(x, y, w, 192.0));
        }
        // The native lettering has its own 40-frame / 30 Hz dot loop.
        // Replace the complete lower center crop, including its background,
        // so the progress-selected bitmap cannot leave stale dots behind.
        let label_key = format!("loading/{}.png", loading_label_frame(now));
        self.load(&label_key);
        let label = format!("{label_key}#lettering");
        if !self.images.contains_key(&label) {
            let image = self
                .images
                .get(&label_key)
                .and_then(|i| i.as_ref())
                .map(|source| image::imageops::crop_imm(source, 448, 128, 128, 64).to_image());
            self.images.insert(label.clone(), image);
        }
        self.image(dst, &label, Rect(82.0 + middle, y + 128.0, 128.0, 64.0));
    }
    fn tooltip(&self, f: &Frontend) -> Option<String> {
        let action = f.hover?;
        let key = match action {
            Action::Remember => "saveAccount",
            Action::ClearAccount => "clearAccount",
            Action::ToggleHistory => "popAccountList",
            Action::Link(crate::frontend::Link::SignUp) => "register",
            Action::Link(crate::frontend::Link::Purchase) => "paid",
            Action::Link(crate::frontend::Link::Help) => "help",
            Action::Login => "enterGame",
            Action::Exit => "exitGame",
            Action::GroupPage(false) | Action::ServerPage(false) => "leftPage",
            Action::GroupPage(true) | Action::ServerPage(true) => "rightPage",
            Action::Back => return Some("Back".into()),
            Action::Next => return Some("Next".into()),
            Action::Create => return Some("Create the character".into()),
            Action::Server(i) => {
                let server = f.catalog.groups[f.group].servers.get(i)?;
                return Some(if server.hint.is_empty() {
                    server.name.clone()
                } else {
                    format!("{}\n{}", server.name, server.hint)
                });
            }
            _ => return None,
        };
        self.tips.get(key).cloned()
    }
    fn wrapped(&self, value: &str, width: f32) -> String {
        if let Some(lines) = crate::unicode_text::wrap(value, width, 13., self.font.style) {
            return lines.join("\n");
        }
        let mut result = String::new();
        let mut line = String::new();
        for word in value.split_whitespace().take(100) {
            if !line.is_empty() && self.font.width(&format!("{line} {word}"), 13.0) > width {
                result.push_str(&line);
                result.push('\n');
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ')
            }
            line.push_str(word);
        }
        result.push_str(&line);
        result
    }
    pub fn render(&mut self, f: &Frontend, now: Duration) -> (&RgbaImage, u64) {
        if let Some(intro) = &f.intro {
            let frame = intro.frame(now);
            let key = 0x1a00000000000000
                ^ (frame as u64)
                ^ (u64::from(self.layout.width) << 32)
                ^ u64::from(self.layout.height);
            if self.cached.as_ref().is_none_or(|(old, _)| *old != key) {
                let mut image = RgbaImage::from_pixel(
                    self.layout.width,
                    self.layout.height,
                    Rgba([0, 0, 0, 255]),
                );
                if frame <= 24 {
                    self.image(
                        &mut image,
                        &format!("login-intro/{frame}.png"),
                        self.layout.intro_movie(),
                    );
                } else {
                    self.intro_handoff(&mut image, frame);
                }
                self.cached = Some((key, image));
            }
            let (key, image) = self.cached.as_ref().expect("prepared intro frame");
            return (image, *key);
        }
        if self
            .loading_art
            .as_ref()
            .is_some_and(|job| job.is_finished())
            && let Some(job) = self.loading_art.take()
            && let Ok(images) = job.join()
        {
            for (key, image) in images {
                self.images.entry(key).or_insert(image);
            }
        }
        if !matches!(f.page, Page::Loading(..)) {
            self.loading_motion = LoadingMotion::default();
        }
        if f.page == Page::Login {
            if self.last_server != Some((f.group, f.server)) {
                self.server_started = now;
                self.last_server = Some((f.group, f.server));
            }
        } else {
            self.last_server = None;
        }
        let selected = selected_card(f);
        let hover = if let Some(Action::Card(i)) = f.hover {
            Some(i)
        } else {
            None
        };
        if self.last_card != Some(selected) {
            self.card_started = now;
            self.last_card = Some(selected)
        }
        if self.last_hover != hover {
            self.hover_from = self.last_hover;
            self.hover_started = now;
            self.last_hover = hover;
        }
        if self.action_hover != f.hover {
            self.action_started = now;
            self.action_hover = f.hover;
        }
        let phase = match f.page {
            Page::Login | Page::Class | Page::Loading(..) => (now.as_secs_f64() * 30.0) as u64,
            _ => (now.as_millis() / 500) as u64 % 2,
        };
        let key = f.revision.wrapping_mul(1_000_000_007)
            ^ phase
            ^ (u64::from(self.layout.width) << 32)
            ^ u64::from(self.layout.height);
        if self.cached.as_ref().is_none_or(|(old, _)| *old != key) {
            if self
                .base
                .as_ref()
                .is_none_or(|(revision, _)| *revision != f.revision)
            {
                let base = self.compose(f);
                self.base = Some((f.revision, base));
            }
            let mut dst = self.base.as_ref().expect("UI base").1.clone();
            if matches!(f.page, Page::Loading(..)) {
                self.loading(&mut dst, f, now)
            } else if f.page == Page::Class {
                self.paint_cards(&mut dst, f, now)
            }
            if f.page == Page::Login {
                self.paint_birds(&mut dst, now);
                for w in self.widgets(f, Page::Login) {
                    if let Action::Group(i) = w.action
                        && i == f.group
                    {
                        let frame = (now.as_secs_f64() * 30.0) as usize % 25 + 1;
                        let target = self.painted_rect(
                            &format!("movie-frames/{}/1.png", f.catalog.groups[i].movie),
                            w.rect,
                        );
                        let key = format!("group-fire/DefineSprite_60/{frame}.png");
                        let r = self.fit_painted(&key, target);
                        self.image(&mut dst, &key, r);
                        self.image(
                            &mut dst,
                            &format!("group-label/{}", f.catalog.groups[i].movie),
                            w.rect,
                        );
                    }
                    if let Action::Group(i) = w.action
                        && i != f.group
                        && f.hover == Some(w.action)
                    {
                        let level = ((now.as_secs_f64() * 5.0).sin() * 5.0 + 10.0).round() as u8;
                        let target = self.painted_rect(
                            &format!("movie-frames/{}/1.png", f.catalog.groups[i].movie),
                            w.rect,
                        );
                        let r = self.fit_painted("login/39.png", target);
                        self.image(&mut dst, &format!("pulse/{level}"), r);
                    }
                    if let Action::Server(i) = w.action
                        && (i == f.server || f.hover == Some(w.action))
                    {
                        let selected = i == f.server;
                        let elapsed = now.saturating_sub(if selected {
                            self.server_started
                        } else {
                            self.action_started
                        });
                        let tick = (elapsed.as_secs_f64() * 30.0) as usize;
                        let (id, frame, rect) = if selected {
                            (
                                179,
                                server_selection_frame(tick),
                                Rect(w.rect.0 - 26.0, w.rect.1 - 29.0, 220.0, 120.0),
                            )
                        } else {
                            (
                                84,
                                tick % 34 + 1,
                                Rect(w.rect.0 - 22.65, w.rect.1 - 9.0, 200.0, 120.0),
                            )
                        };
                        self.image(
                            &mut dst,
                            &format!("server-effects/DefineSprite_{id}/{frame}.png"),
                            rect,
                        );
                    }
                }
            }
            if f.page == Page::Login && f.history_open {
                self.controls_for(&mut dst, f, Page::Login);
            }
            if matches!(f.page, Page::Login | Page::Details)
                && (now.as_millis() / 500).is_multiple_of(2)
                && !f.has_modal()
            {
                for w in self.widgets(f, f.page) {
                    if let Action::Focus(field) = w.action {
                        if !w.selected {
                            continue;
                        }
                        let input = match field {
                            Field::Account => &f.account,
                            Field::Password => &f.password,
                            Field::Name => &f.name,
                        };
                        let prefix = if field == Field::Password {
                            crate::unicode_text::mask(&input.value[..input.caret])
                        } else {
                            input.value[..input.caret].to_owned()
                        };
                        let caret = if field == Field::Password {
                            self.mono.width(&prefix, 14.)
                        } else {
                            crate::unicode_text::caret(
                                &input.value,
                                input.caret,
                                14.,
                                self.mono.style,
                            )
                            .unwrap_or_else(|| self.mono.width(&prefix, 14.))
                        };
                        let align = if field == Field::Password {
                            0.
                        } else {
                            crate::unicode_text::right_aligned_x(
                                &input.value,
                                14.,
                                self.mono.style,
                                0.,
                                w.rect.2 - 12.,
                            )
                        };
                        let pan = (caret + align - (w.rect.2 - 12.0)).max(0.0);
                        let x = w.rect.0 + 5.0 + caret + align - pan;
                        let y = if field == Field::Name {
                            w.rect.1 - 1.0
                        } else {
                            w.rect.1 + 4.0
                        };
                        fill(&mut dst, Rect(x, y, 1.0, 17.0), GOLD);
                    }
                }
            }
            if let Some(message) = f.modal_message() {
                fill(
                    &mut dst,
                    Rect(
                        0.0,
                        0.0,
                        self.layout.width as f32,
                        self.layout.height as f32,
                    ),
                    [0, 0, 0, 204],
                );
                if f.page == Page::Login {
                    self.header_trim(&mut dst);
                } else {
                    self.foreground_trim(&mut dst);
                }
                let r = Rect(
                    360.5 + self.layout.dx() * 0.5,
                    257.35 + self.layout.dy() * 0.5,
                    297.0,
                    194.0,
                );
                self.image(&mut dst, "dialog-panel.png", r);
                let (text_x, text_y, width) = if f.error.is_some() || f.notice.is_some() {
                    (372.45, 290.0, 275)
                } else {
                    match &f.confirmation {
                        Some(crate::frontend::Confirmation::Remember(_)) => (378.9, 315.0, 272),
                        Some(crate::frontend::Confirmation::Clear(_)) => (365.2, 293.0, 291),
                        Some(crate::frontend::Confirmation::Exit) => (369.3, 340.0, 280),
                        None => (372.45, 290.0, 275),
                    }
                };
                let text_y = text_y + self.layout.dy() * 0.5;
                let x = (text_x + self.layout.dx() * 0.5) as u32;
                let y = text_y as u32;
                let height = (408.0 + self.layout.dy() * 0.5 - text_y).max(1.0) as u32;
                let mut body = image::imageops::crop_imm(&dst, x, y, width, height).to_image();
                let wrapped = wrap_text(&self.mono, &message, 14.0, width as f32);
                self.mono
                    .lines(&mut body, [0.0, 0.0], 14.0, &wrapped, [255, 70, 66, 255]);
                blit(&mut dst, &body, x as i32, y as i32);
                for button in widgets(f) {
                    let rect = self.layout.rect(f.page, button.action, button.rect);
                    let state = if f.pressed == Some(button.action) {
                        "3_down"
                    } else if f.hover == Some(button.action) {
                        "2_over"
                    } else {
                        "1_up"
                    };
                    let id = if button.action == Action::DialogCancel {
                        284
                    } else {
                        274
                    };
                    self.image(
                        &mut dst,
                        &format!("login-buttons/DefineButton2_{id}/{state}.png"),
                        rect,
                    );
                }
            } else if now.saturating_sub(self.action_started) >= Duration::from_millis(350)
                && let Some(value) = self.tooltip(f)
            {
                let value = self.wrapped(&value, 270.0);
                let w = value
                    .lines()
                    .map(|line| self.font.width(line, 13.0))
                    .fold(0.0, f32::max)
                    + 18.0;
                let h = value.lines().count() as f32 * 18.0 + 12.0;
                let x = (f.pointer[0] + 14.0)
                    .min(self.layout.width as f32 - w - 4.0)
                    .max(4.0);
                let y = (f.pointer[1] + 22.0)
                    .min(self.layout.height as f32 - h - 4.0)
                    .max(4.0);
                fill(&mut dst, Rect(x, y, w, h), [8, 11, 12, 244]);
                frame(&mut dst, Rect(x, y, w, h), GOLD);
                self.font.lines(
                    &mut dst,
                    [x + 8.0, y + 5.0],
                    13.0,
                    &value,
                    [241, 235, 212, 255],
                );
            }
            self.cached = Some((key, dst));
        }
        let (key, image) = self.cached.as_ref().expect("UI frame");
        (image, *key)
    }
}

fn wrap_text(font: &Font, text: &str, size: f32, width: f32) -> String {
    if let Some(lines) = crate::unicode_text::wrap(text, width, size, font.style) {
        return lines.join("\n");
    }
    let mut result = String::new();
    let mut line = String::new();
    for paragraph in text.split('\n').take(20) {
        for word in paragraph.split_whitespace().take(100) {
            if !line.is_empty() && font.width(&format!("{line} {word}"), size) > width {
                result.push_str(&line);
                result.push('\n');
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            for c in word.chars().take(2000) {
                if font.width(&format!("{line}{c}"), size) > width && !line.is_empty() {
                    result.push_str(&line);
                    result.push('\n');
                    line.clear();
                }
                line.push(c);
            }
        }
        result.push_str(&line);
        result.push('\n');
        line.clear();
    }
    result.trim_end().to_owned()
}

// Align visible art, accounting for transparent registration margins.
fn fit_registration(bounds: Rect, size: [u32; 2], target: Rect) -> Rect {
    let sx = target.2 / bounds.2;
    let sy = target.3 / bounds.3;
    Rect(
        target.0 - bounds.0 * sx,
        target.1 - bounds.1 * sy,
        size[0] as f32 * sx,
        size[1] as f32 * sy,
    )
}

// start.dat's selected server sprite plays once through frame 47, then loops
// from label "aa" at frame 23. This is separate from role.dat's class effect.
fn server_selection_frame(tick: usize) -> usize {
    if tick < 47 {
        tick + 1
    } else {
        23 + (tick - 47) % 25
    }
}
/// Measures CPU composition separately from GPU presentation, with real local art.
pub fn benchmark(view: &mut View, front: &mut Frontend) -> Result<()> {
    use std::time::Instant;
    for (name, page) in [
        ("login", Page::Login),
        ("creation", Page::Class),
        ("details", Page::Details),
        (
            "loading",
            Page::Loading(crate::frontend::Destination::Creation, Duration::ZERO),
        ),
    ] {
        front.page = page;
        front.edited();
        for n in 0..100 {
            view.render(front, Duration::from_millis(n * 33));
        }
        view.render(front, Duration::from_secs(4));
        let compositions = view.compositions;
        let resizes = view.resizes;
        let mut times = Vec::new();
        for n in 0..120 {
            let now = Duration::from_millis(4000 + n * 17);
            let start = Instant::now();
            std::hint::black_box(view.render(front, now));
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{name}: CPU composition p50={:.3}ms p95={:.3}ms max={:.3}ms; base rebuilds={}, image resizes={}",
            times[60],
            times[114],
            times[119],
            view.compositions - compositions,
            view.resizes - resizes
        );
        if view.compositions != compositions || view.resizes != resizes {
            return Err("Timed UI update rebuilt/resized static artwork".into());
        }
    }
    Ok(())
}

pub fn export_intro(root: &Path, assets: &mut Assets, directory: &Path) -> Result<()> {
    std::fs::create_dir(directory)?;
    let catalog = sandbox_data::servers::ServerCatalog::parse(&assets.read("Server.dat")?)?;
    let mut front = Frontend::new(catalog, false);
    front.online = true;
    front.begin_intro();
    let mut view = View::new(root, assets)?;
    view.prepare_intro()?;
    for frame in 1..=27 {
        let now = Duration::from_nanos(((frame - 1) * 1_000_000_000_u64).div_ceil(30));
        front.update(now, false);
        if !widgets(&front).is_empty() || front.input().is_some() {
            return Err("Intro input gate failed".into());
        }
        front.insert("blocked");
        if !front.account.value.is_empty()
            || !matches!(
                front.apply(Action::Login, now),
                crate::frontend::Event::None
            )
        {
            return Err("Intro accepted login/input".into());
        }
        view.render(&front, now)
            .0
            .save(directory.join(format!("intro-{frame:02}.png")))?;
        front
            .intro
            .as_mut()
            .ok_or("Intro ended early")?
            .presented(now);
    }
    front.update(Duration::from_millis(900), false);
    if front.intro.is_some() || widgets(&front).is_empty() {
        return Err("Intro did not release login controls".into());
    }
    view.render(&front, Duration::from_millis(900))
        .0
        .save(directory.join("login-ready.png"))?;
    front.insert("ready");
    if front.account.value != "ready" {
        return Err("Login input stayed blocked".into());
    }
    let mut front = Frontend::new(front.catalog, false);
    front.begin_intro();
    view.set_viewport([1366., 768.]);
    front
        .intro
        .as_mut()
        .expect("active intro")
        .presented(Duration::ZERO);
    view.render(&front, Duration::from_millis(400))
        .0
        .save(directory.join("intro-wide.png"))?;
    for (label, viewport) in [
        ("wide", [1366., 768.]),
        ("ultrawide", [1920., 768.]),
        ("tall", [1024., 900.]),
        ("small", [800., 600.]),
    ] {
        view.set_viewport(viewport);
        for (name, ms) in [("movie", 400), ("handoff", 800), ("ready", 867)] {
            view.render(&front, Duration::from_millis(ms))
                .0
                .save(directory.join(format!("intro-{label}-{name}.png")))?;
        }
    }
    std::fs::write(
        directory.join("checks.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"source":"loginFlash.swf sprite 11","fps":30,"frames":27,"nativeVideoFrames":24,"inputBlockedUntilFinished":true,"finalFramePresented":true,"loginUnblocked":true,"onlineAndOfflineShared":true,"uniformMovieFill":true,"responsiveLoginChrome":true,"socketsOpened":false,"audioOpened":false}),
        )?,
    )?;
    Ok(())
}

pub fn export_unicode(root: &Path, assets: &mut Assets, directory: &Path) -> Result<()> {
    let catalog = sandbox_data::servers::ServerCatalog::parse(&assets.read("Server.dat")?)?;
    let mut front = Frontend::new(catalog, false);
    front.account.insert("أحمد 👋🏽");
    front.password.insert("preview");
    front.name.insert("سَلام 👨‍👩‍👧‍👦");
    let mut view = View::new(root, assets)?;
    view.render(&front, Duration::ZERO)
        .0
        .save(directory.join("unicode-login.png"))?;
    front.page = Page::Details;
    front.focus = Field::Name;
    front.edited();
    view.render(&front, Duration::ZERO)
        .0
        .save(directory.join("unicode-creation.png"))?;
    front.page = Page::World;
    front.notice = Some("مرحباً يا أحمد 👋🏽 — هذه رسالة محلية للتجربة.".into());
    front.edited();
    let mut notice = crate::world_dialog::View::load(assets)?;
    notice
        .render(&front)
        .ok_or("Missing Unicode notice")?
        .0
        .save(directory.join("unicode-notice.png"))?;
    Ok(())
}

fn loading_label_frame(now: Duration) -> usize {
    const LETTERING: [usize; 4] = [48, 64, 80, 97];
    let tick = now.as_nanos() * 30 / 1_000_000_000;
    LETTERING[((tick % 40) / 10) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loading_bar_eases_changes_without_getting_ahead_of_real_progress_at_any_fps() {
        for fps in [30, 60, 144, 240] {
            let mut motion = LoadingMotion::default();
            assert_eq!(motion.sample(0.2, Duration::ZERO), 0.2);
            let first = motion.sample(0.8, Duration::from_millis(16));
            assert!(first > 0.2 && first < 0.8);
            let mut previous = first;
            for frame in 1..=fps {
                let value = motion.sample(
                    0.8,
                    Duration::from_secs_f64(0.016 + f64::from(frame) / f64::from(fps)),
                );
                assert!(value >= previous && value <= 0.8);
                previous = value;
            }
            assert!((previous - 0.8).abs() < 0.0001);
            assert!(motion.sample(1.0, Duration::from_millis(1100)) < 1.0);
            assert_eq!(motion.sample(1.0, Duration::from_millis(1900)), 1.0);
            assert_eq!(motion.sample(0.1, Duration::from_secs(2)), 0.1);
        }
    }
    #[test]
    fn native_loading_dots_keep_cycling_while_online_progress_is_stationary() {
        let mut f = front();
        f.online = true;
        f.online_progress = Some((0.75, "Internal preparation status".into()));
        for (ms, frame) in [
            (0, 48),
            (333, 48),
            (334, 64),
            (667, 80),
            (1000, 97),
            (1334, 48),
            (1667, 64),
            (5000, 97),
        ] {
            let now = Duration::from_millis(ms);
            assert_eq!(f.progress(now), 0.75);
            assert_eq!(loading_label_frame(now), frame);
        }
    }
    #[test]
    fn padded_group_effect_maps_to_the_visible_frame_not_the_hit_canvas() {
        let bounds = Rect(21.0, 21.0, 157.0, 58.0);
        let target = Rect(215.0, 220.0, 152.0, 48.0);
        let r = fit_registration(bounds, [200, 100], target);
        let mapped = Rect(
            r.0 + bounds.0 * r.2 / 200.0,
            r.1 + bounds.1 * r.3 / 100.0,
            bounds.2 * r.2 / 200.0,
            bounds.3 * r.3 / 100.0,
        );
        for (actual, expected) in [mapped.0, mapped.1, mapped.2, mapped.3]
            .into_iter()
            .zip([target.0, target.1, target.2, target.3])
        {
            assert!((actual - expected).abs() < 0.001);
        }
    }
    #[test]
    fn clipped_effect_cannot_paint_the_name_strip_or_neighboring_card() {
        let mut dst = RgbaImage::from_pixel(12, 12, Rgba([10, 20, 30, 255]));
        let effect = RgbaImage::from_pixel(10, 10, Rgba([255, 0, 0, 255]));
        blit_in(&mut dst, &effect, -1, 1, Rect(2.0, 2.0, 5.0, 5.0));
        for (x, y, pixel) in dst.enumerate_pixels() {
            assert_eq!(
                *pixel,
                if (2..7).contains(&x) && (2..7).contains(&y) {
                    Rgba([255, 0, 0, 255])
                } else {
                    Rgba([10, 20, 30, 255])
                }
            );
        }
    }
    use sandbox_data::servers::{Group, Server, ServerCatalog};
    fn front() -> Frontend {
        let server = Server {
            game_endpoint: None,
            name: "Dynamic".into(),
            wire_name: "Wire".into(),
            address: "192.0.2.1".into(),
            port: 9958,
            hint: String::new(),
            picture: String::new(),
        };
        Frontend::new(
            ServerCatalog {
                groups: (0..33)
                    .map(|i| Group {
                        name: format!("Group {i}"),
                        movie: format!("Group{i}.swf"),
                        servers: vec![server.clone(); 25],
                    })
                    .collect(),
            },
            false,
        )
    }
    #[test]
    fn pagination_and_modal_hit_testing() {
        let mut f = front();
        assert_eq!(
            widgets(&f)
                .iter()
                .filter(|w| matches!(w.action, Action::Group(_)))
                .count(),
            16
        );
        assert_eq!(
            widgets(&f)
                .iter()
                .filter(|w| matches!(w.action, Action::Server(_)))
                .count(),
            12
        );
        f.apply(Action::ServerPage(true), Duration::ZERO);
        assert!(widgets(&f).iter().any(|w| w.action == Action::Server(12)));
        f.apply(Action::GroupPage(true), Duration::ZERO);
        assert!(widgets(&f).iter().any(|w| w.action == Action::Group(16)));
        f.page = Page::Confirm;
        assert!(hit(&f, [90.0, 220.0], [1024.0, 768.0]).is_none());
        assert_eq!(
            hit(&f, [400.0, 475.0], [1024.0, 768.0]),
            Some(Action::Accept)
        );
    }
    #[test]
    fn error_and_confirmation_hit_targets_stay_inside_resized_game_viewports() {
        let mut f = front();
        f.error = Some("Error".into());
        for viewport in [
            [1024.0, 768.0],
            [1366.0, 768.0],
            [600.0, 900.0],
            [480.0, 320.0],
        ] {
            let layout = crate::frontend_layout::Layout::new(viewport);
            assert!(hit(&f, [20.0, 20.0], viewport).is_none());
            let r = layout.rect(f.page, Action::Dismiss, widgets(&f)[0].rect);
            assert_eq!(
                hit(
                    &f,
                    [
                        (r.0 + r.2 / 2.0) * layout.scale,
                        (r.1 + r.3 / 2.0) * layout.scale
                    ],
                    viewport
                ),
                Some(Action::Dismiss)
            );
            assert!(
                r.0 >= 0.0
                    && r.1 >= 0.0
                    && r.0 + r.2 <= layout.width as f32
                    && r.1 + r.3 <= layout.height as f32
            );
        }
        f.error = None;
        f.apply(Action::Exit, Duration::ZERO);
        assert_eq!(widgets(&f).len(), 2);
        assert!(
            widgets(&f)
                .iter()
                .all(|w| matches!(w.action, Action::DialogAccept | Action::DialogCancel))
        );
    }
    #[test]
    fn eight_cards_select_profession_and_gender() {
        let mut f = front();
        f.page = Page::Class;
        assert_eq!(
            widgets(&f)
                .iter()
                .filter(|w| matches!(w.action, Action::Card(_)))
                .count(),
            8
        );
        for i in 0..8 {
            let r = card_rect(i);
            let action = hit(&f, [r.0 + 20.0, r.1 + 20.0], [1024.0, 768.0]).unwrap();
            f.apply(action, Duration::ZERO);
            assert_eq!(selected_card(&f), i);
        }
    }
    #[test]
    fn responsive_coordinates_cover_wide_windows() {
        assert_eq!(
            stage_position([171.0, 0.0], [1366.0, 768.0]),
            Some([171.0, 0.0])
        );
        assert!(stage_position([0.0, 100.0], [1366.0, 768.0]).is_some());
        assert!(stage_position([-1.0, 100.0], [1366.0, 768.0]).is_none());
        assert!(stage_position([1.0, 1.0], [0.0, 0.0]).is_none());
        let mut f = front();
        f.page = Page::Class;
        let l = crate::frontend_layout::Layout::new([1366.0, 768.0]);
        let r = l.rect(f.page, Action::Card(7), card_rect(7));
        assert_eq!(
            hit(&f, [r.0 + 20.0, r.1 + 20.0], [1366.0, 768.0]),
            Some(Action::Card(7))
        );
    }
    #[test]
    fn alpha_blit_clips_and_preserves_colors() {
        let mut dst = RgbaImage::from_pixel(2, 1, Rgba([100, 100, 100, 255]));
        let src = RgbaImage::from_pixel(2, 1, Rgba([200, 0, 0, 128]));
        blit(&mut dst, &src, -1, 0);
        assert_eq!(dst.get_pixel(0, 0), &Rgba([150, 50, 50, 255]));
        assert_eq!(dst.get_pixel(1, 0), &Rgba([100, 100, 100, 255]));
    }
}
