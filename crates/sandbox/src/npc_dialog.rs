//! Nonmodal, content-sized native NPC pages. Replies remain server-owned.
use crate::assets::{Assets, Result};
use image::{Pixel, Rgba, RgbaImage};
use sandbox_net::dialog::Snapshot;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Choice(u8),
    Input(u8),
    Close,
    Previous,
    Next,
}
struct Layout {
    size: (u32, u32),
    text: Vec<(String, [f32; 2], Option<Hit>)>,
    choices: Vec<(Hit, String, [f32; 4])>,
    pages: usize,
}
const MAX_ROWS: usize = 6;
fn layout(
    page: &Snapshot,
    input: &str,
    width: u32,
    portrait: Option<(u32, u32, [u32; 2])>,
    index: usize,
    measure: impl Fn(char) -> f32,
) -> Layout {
    let mut text = Vec::new();
    let mut choices = Vec::new();
    let start = portrait.map_or(18., |(w, _, p)| p[0] as f32 + w as f32 + 12.);
    let description = if page.awaiting {
        "Waiting for the server…".to_owned()
    } else {
        page.text.replace('~', " ")
    };
    let right = if crate::unicode_text::rtl(&description, 14., crate::unicode_text::Style::Sans) {
        42.
    } else {
        18.
    };
    let lines = wrap(
        &description,
        (width as f32 - start - right).max(80.),
        &measure,
    );
    let text_pages = lines.len().div_ceil(10).max(1);
    let mut offered: Vec<_> = if page.awaiting {
        Vec::new()
    } else {
        page.options
            .iter()
            .map(|(id, s)| (Hit::Choice(*id), s.replace('~', " ")))
            .collect()
    };
    if offered.is_empty() && !page.awaiting {
        offered.push((Hit::Close, "See you later".into()));
    }
    let per_page = if offered.len() > MAX_ROWS * 2 || text_pages > 1 {
        (MAX_ROWS - 1) * 2
    } else {
        MAX_ROWS * 2
    };
    let option_pages = offered.len().div_ceil(per_page).max(1);
    let pages = option_pages.max(text_pages);
    let index = index.min(pages - 1);
    let from = index.min(text_pages - 1) * 10;
    for (i, line) in lines[from..(from + 10).min(lines.len())].iter().enumerate() {
        text.push((line.clone(), [start, 16. + i as f32 * 20.], None));
    }
    let text_bottom = 16. + (lines.len() - from).min(10) as f32 * 20.;
    let mut y = portrait.map_or(text_bottom, |(_, h, p)| {
        text_bottom.max(p[1] as f32 + h as f32)
    }) + 10.;
    if !page.awaiting
        && let Some((id, _, prompt)) = &page.input
    {
        for line in wrap(
            &format!("{} {}_", prompt.replace('~', " "), input),
            width as f32 - 36.,
            &measure,
        ) {
            text.push((line, [18., y], Some(Hit::Input(*id))));
            y += 20.;
        }
        y += 6.;
    }
    let from = index.min(option_pages - 1) * per_page;
    let shown = &offered[from..(from + per_page).min(offered.len())];
    let col_width = (width as f32 - 36.) / 2.;
    for row in shown.chunks(2) {
        let wrapped: Vec<_> = row
            .iter()
            .map(|(_, s)| wrap(s, col_width - 12., &measure))
            .collect();
        let height = wrapped.iter().map(Vec::len).max().unwrap_or(1).max(1) as f32 * 20.;
        for (col, ((action, _), lines)) in row.iter().zip(wrapped).enumerate() {
            let x = 18. + col as f32 * col_width;
            choices.push((*action, lines.join("\n"), [x, y, col_width - 10., height]));
        }
        y += height + 2.;
    }
    if pages > 1 {
        if index > 0 {
            choices.push((
                Hit::Previous,
                "Previous".into(),
                [18., y, col_width - 10., 20.],
            ));
        }
        if index + 1 < pages {
            choices.push((
                Hit::Next,
                "Next".into(),
                [18. + col_width, y, col_width - 10., 20.],
            ));
        }
        y += 22.;
    }
    Layout {
        size: (width, (y + 14.).ceil().max(80.) as u32),
        text,
        choices,
        pages,
    }
}
pub struct View {
    background: RgbaImage,
    close: [RgbaImage; 2],
    font: std::sync::Arc<fontdue::Font>,
    pub page: Snapshot,
    pub input: String,
    pub input_focused: bool,
    pub revision: u64,
    image: RgbaImage,
    size: (u32, u32),
    portrait: Option<RgbaImage>,
    rows: Vec<(Hit, [f32; 4])>,
    hover: Option<Hit>,
    pointer: Option<([f32; 2], [f32; 2])>,
    local_page: usize,
    pages: usize,
}
impl View {
    pub fn export_unicode(assets: &mut Assets, directory: &std::path::Path) -> Result<()> {
        let mut view = Self::load(assets)?;
        view.replace(
            assets,
            Snapshot {
                revision: 1,
                visible: true,
                text: "مرحباً بك في مدينة التوأم! Conquer 5065 — السلام عليكم 👋🏽 ❤️".into(),
                options: vec![
                    (1, "السوق 🛒".into()),
                    (2, "المستودع 📦".into()),
                    (255, "إلى اللقاء 👨‍👩‍👧‍👦".into()),
                ],
                input: Some((3, 127, "رسالتك:".into())),
                ..Default::default()
            },
        );
        view.insert("مرحباً بالعالم 🇪🇬");
        view.overlay([1024., 768.])
            .ok_or("Missing Unicode NPC preview")?
            .0
            .save(directory.join("unicode-npc.png"))?;
        let mut input = crate::frontend::Input::default();
        input.insert("سَلام 👨‍👩‍👧‍👦");
        input.backspace();
        if input.value != "سَلام " {
            return Err("Grapheme textbox deletion failed".into());
        }
        Ok(())
    }
    pub fn export_checks(assets: &mut Assets, directory: &std::path::Path) -> Result<()> {
        let mut view = Self::load(assets)?;
        for (revision, name, count) in [
            (1, "short", 2),
            (2, "six-rows", 12),
            (3, "paged", 32),
            (4, "fallback", 0),
        ] {
            view.replace(
                assets,
                Snapshot {
                    revision,
                    visible: true,
                    text: "If you want a haircut, you can change it until you're satisfied.".into(),
                    portrait: Some((1, 10 | (10 << 16))),
                    options: (0..count)
                        .map(|i| (i, format!("Nostalgia {:02}", i + 1)))
                        .collect(),
                    ..Default::default()
                },
            );
            view.image.save(directory.join(format!("npc-{name}.png")))?;
            if count == 32 {
                let mut ids = Vec::new();
                loop {
                    ids.extend(view.rows.iter().filter_map(|(a, _)| {
                        if let Hit::Choice(id) = a {
                            Some(*id)
                        } else {
                            None
                        }
                    }));
                    let rows: std::collections::BTreeSet<_> = view
                        .rows
                        .iter()
                        .filter(|(a, _)| *a != Hit::Close)
                        .map(|(_, r)| r[1] as u32)
                        .collect();
                    if rows.len() > MAX_ROWS {
                        return Err("NPC choice rows exceed six".into());
                    }
                    if view.local_page + 1 == view.pages {
                        break;
                    }
                    view.activate(Hit::Next);
                }
                if ids != (0..32).collect::<Vec<_>>() {
                    return Err("NPC paging lost server choices".into());
                }
                view.image.save(directory.join("npc-paged-last.png"))?;
            }
        }
        std::fs::write(
            directory.join("npc-layout-checks.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"synthetic":true,"socketsOpened":false,"columns":2,"maximumRows":MAX_ROWS,"preserves32Choices":true,"emptyPageCloseFallback":true,"scrollFooter":false}),
            )?,
        )?;
        Ok(())
    }
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let raw = assets.image("data/main/DialogTask.dds")?;
        let mut min = [raw.width(), raw.height()];
        let mut max = [0, 0];
        for (x, y, p) in raw.enumerate_pixels() {
            if p[3] != 0 {
                min[0] = min[0].min(x);
                min[1] = min[1].min(y);
                max[0] = max[0].max(x);
                max[1] = max[1].max(y);
            }
        }
        if min[0] > max[0] || min[1] > max[1] {
            return Err("Empty NPC dialog artwork".into());
        }
        let background = image::imageops::crop_imm(
            &raw,
            min[0],
            min[1],
            max[0] - min[0] + 1,
            max[1] - min[1] + 1,
        )
        .to_image();
        let catalog = sandbox_data::ini::SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        let close = catalog
            .section("Button5")
            .ok_or("Missing dialog Close art")?;
        let close = [
            assets.image(close.first("Frame0").ok_or("Missing Close frame")?)?,
            assets.image(close.first("Frame1").ok_or("Missing Close frame")?)?,
        ];
        let size = background.dimensions();
        let image = background.clone();
        Ok(Self {
            background,
            close,
            font: crate::labels::italic_font()?,
            page: Snapshot::default(),
            input: String::new(),
            input_focused: false,
            revision: 0,
            image,
            size,
            portrait: None,
            rows: Vec::new(),
            hover: None,
            pointer: None,
            local_page: 0,
            pages: 1,
        })
    }
    pub fn visible(&self) -> bool {
        self.page.visible || self.page.awaiting
    }
    pub fn hovered(&self) -> bool {
        self.visible() && self.hover.is_some()
    }
    pub fn text_hovered(&self) -> bool {
        self.visible() && matches!(self.hover, Some(Hit::Input(_)))
    }
    pub fn replace(&mut self, assets: &mut Assets, page: Snapshot) {
        if self.page.revision == page.revision {
            return;
        }
        self.page = page;
        self.input.clear();
        self.hover = None;
        self.input_focused = false;
        self.local_page = 0;
        self.portrait = None;
        if let Some((id, _)) = self.page.portrait {
            let catalog = sandbox_data::ini::SectionCatalog::parse(
                &assets.read("ani/NpcFace.Ani").unwrap_or_default(),
            );
            self.portrait = catalog
                .section(&format!("Face{id}"))
                .and_then(|s| s.first("Frame0"))
                .and_then(|p| assets.image(p).ok());
            if let Some(p) = self.portrait.take() {
                let mut min = [p.width(), p.height()];
                let mut max = [0, 0];
                for (x, y, pixel) in p.enumerate_pixels() {
                    if pixel[3] != 0 {
                        min[0] = min[0].min(x);
                        min[1] = min[1].min(y);
                        max[0] = max[0].max(x);
                        max[1] = max[1].max(y);
                    }
                }
                if min[0] <= max[0] && min[1] <= max[1] {
                    self.portrait = Some(
                        image::imageops::crop_imm(
                            &p,
                            min[0],
                            min[1],
                            max[0] - min[0] + 1,
                            max[1] - min[1] + 1,
                        )
                        .to_image(),
                    );
                }
            }
        }
        self.rebuild();
    }
    pub fn rect(&self, viewport: [f32; 2]) -> [f32; 4] {
        panel(self.size, viewport)
    }
    pub fn overlay(&self, viewport: [f32; 2]) -> Option<(&RgbaImage, u64, [f32; 4])> {
        self.visible().then(|| {
            (
                &self.image,
                self.revision.wrapping_mul(2) | 1,
                self.rect(viewport),
            )
        })
    }
    pub fn hit(&self, point: [f32; 2], viewport: [f32; 2]) -> Option<Hit> {
        if self.visible() {
            hit(&self.rows, self.size, point, viewport)
        } else {
            None
        }
    }
    pub fn contains(&self, point: [f32; 2], viewport: [f32; 2]) -> bool {
        self.visible() && contains(self.rect(viewport), point)
    }
    pub fn pointer(&mut self, point: [f32; 2], viewport: [f32; 2]) {
        self.pointer = Some((point, viewport));
        let hover = self.hit(point, viewport);
        if self.hover != hover {
            self.hover = hover;
            self.rebuild();
        }
    }
    pub fn activate(&mut self, action: Hit) -> Option<u8> {
        match action {
            Hit::Choice(id) | Hit::Input(id) => Some(id),
            Hit::Close => Some(255),
            Hit::Previous => {
                self.local_page = self.local_page.saturating_sub(1);
                self.rebuild();
                None
            }
            Hit::Next => {
                self.local_page = (self.local_page + 1).min(self.pages - 1);
                self.rebuild();
                None
            }
        }
    }
    pub fn insert(&mut self, text: &str) {
        if text.len() > 1024 {
            return;
        }
        if let Some((_, limit, _)) = &self.page.input {
            let next = format!("{}{text}", self.input);
            if if crate::unicode_text::enabled() {
                crate::unicode_text::valid_field(&next, (*limit).min(127))
            } else {
                sandbox_net::dialog::answer(0, &next, *limit).is_ok()
            } {
                self.input = next;
                self.rebuild();
            }
        }
    }
    pub fn backspace(&mut self) {
        if crate::unicode_text::enabled() {
            crate::unicode_text::pop(&mut self.input);
        } else {
            self.input.pop();
        }
        self.rebuild();
    }
    // Wheel input is consumed inside the panel; it never scrolls choices or world.
    pub fn scroll(&mut self, _delta: i32) {}
    pub fn rebuild(&mut self) {
        let w = self.background.width();
        let position = self.page.portrait.map_or(0, |(_, p)| p);
        let portrait = self.portrait.as_ref().map(|p| {
            (
                p.width(),
                p.height(),
                [
                    (position & 65535).min(w.saturating_sub(p.width() + 160)),
                    (position >> 16).min(80),
                ],
            )
        });
        let plan = layout(&self.page, &self.input, w, portrait, self.local_page, |c| {
            self.font.metrics(c, 14.).advance_width
        });
        self.size = plan.size;
        self.pages = plan.pages;
        self.rows = plan.choices.iter().map(|(a, _, r)| (*a, *r)).collect();
        for (_, p, a) in &plan.text {
            if let Some(action) = a {
                self.rows
                    .push((*action, [p[0], p[1], w as f32 - p[0] - 18., 20.]));
            }
        }
        self.rows
            .push((Hit::Close, [w as f32 - 30., 10., 14., 14.]));
        self.hover = self
            .pointer
            .and_then(|(p, v)| hit(&self.rows, self.size, p, v));
        let mut background = RgbaImage::new(w, self.size.1);
        let edge = 12_u32.min(self.background.height() / 3);
        image::imageops::overlay(
            &mut background,
            &image::imageops::crop_imm(&self.background, 0, 0, w, edge).to_image(),
            0,
            0,
        );
        let middle = image::imageops::crop_imm(
            &self.background,
            0,
            edge,
            w,
            self.background.height() - edge * 2,
        )
        .to_image();
        let middle = image::imageops::resize(
            &middle,
            w,
            self.size.1 - edge * 2,
            image::imageops::FilterType::Nearest,
        );
        image::imageops::overlay(&mut background, &middle, 0, i64::from(edge));
        let bottom = image::imageops::crop_imm(
            &self.background,
            0,
            self.background.height() - edge,
            w,
            edge,
        )
        .to_image();
        image::imageops::overlay(&mut background, &bottom, 0, i64::from(self.size.1 - edge));
        self.image = image::imageops::resize(
            &background,
            w * 2,
            self.size.1 * 2,
            image::imageops::FilterType::Nearest,
        );
        if let (Some(p), Some((_, _, xy))) = (&self.portrait, portrait) {
            let p = image::imageops::resize(
                p,
                p.width() * 2,
                p.height() * 2,
                image::imageops::FilterType::Nearest,
            );
            image::imageops::overlay(
                &mut self.image,
                &p,
                i64::from(xy[0]) * 2,
                i64::from(xy[1]) * 2,
            );
        }
        for (s, p, a) in plan.text {
            let right = if a.is_none() { 42. } else { 18. };
            let p = [
                crate::unicode_text::right_aligned_x(
                    &s,
                    14.,
                    crate::unicode_text::Style::Sans,
                    p[0],
                    w as f32 - p[0] - right,
                ),
                p[1],
            ];
            paint(
                &mut self.image,
                &self.font,
                &s,
                p,
                text_color(a, self.hover),
            );
        }
        for (a, s, r) in plan.choices {
            for (i, line) in s.split('\n').enumerate() {
                paint(
                    &mut self.image,
                    &self.font,
                    line,
                    [
                        crate::unicode_text::right_aligned_x(
                            line,
                            14.,
                            crate::unicode_text::Style::Sans,
                            r[0],
                            r[2],
                        ),
                        r[1] + i as f32 * 20.,
                    ],
                    text_color(Some(a), self.hover),
                );
            }
        }
        let close = &self.close[usize::from(self.hover == Some(Hit::Close))];
        let close = image::imageops::resize(
            close,
            close.width() * 2,
            close.height() * 2,
            image::imageops::FilterType::Nearest,
        );
        image::imageops::overlay(&mut self.image, &close, i64::from(w - 30) * 2, 20);
        self.revision = self.revision.wrapping_add(1);
    }
}
fn text_color(action: Option<Hit>, hover: Option<Hit>) -> [u8; 3] {
    match action {
        None => [255, 255, 0],
        Some(a) if hover == Some(a) => [255, 0, 0],
        _ => [255, 255, 255],
    }
}
fn paint(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    text: &str,
    origin: [f32; 2],
    color: [u8; 3],
) {
    if crate::unicode_text::draw(
        image,
        [origin[0] * 2., origin[1] * 2.],
        28.,
        text,
        [color[0], color[1], color[2], 255],
        crate::unicode_text::Style::Sans,
    ) {
        return;
    }
    let mut pen = origin[0] * 2.0;
    for c in text.chars() {
        let (m, mask) = font.rasterize(c, 28.0);
        for y in 0..m.height {
            for x in 0..m.width {
                let px = pen.round() as i32 + m.xmin + x as i32;
                let py = (origin[1] * 2.0) as i32 + 28 - m.ymin - m.height as i32 + y as i32;
                if px >= 0
                    && py >= 0
                    && px < (image.width() - 10) as i32
                    && py < image.height() as i32
                {
                    image.get_pixel_mut(px as u32, py as u32).blend(&Rgba([
                        color[0],
                        color[1],
                        color[2],
                        mask[y * m.width + x],
                    ]));
                }
            }
        }
        pen += m.advance_width;
    }
}

fn wrap(text: &str, width: f32, measure: impl Fn(char) -> f32) -> Vec<String> {
    if let Some(lines) =
        crate::unicode_text::wrap(text, width, 14., crate::unicode_text::Style::Sans)
    {
        return lines;
    }
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut used = 0.0;
        for word in paragraph.split_whitespace() {
            let length: f32 = word.chars().map(&measure).sum();
            let space = if line.is_empty() { 0.0 } else { measure(' ') };
            if !line.is_empty() && used + space + length > width {
                lines.push(std::mem::take(&mut line));
                used = 0.0;
            }
            if !line.is_empty() {
                line.push(' ');
                used += measure(' ');
            }
            for c in word.chars() {
                let advance = measure(c);
                if !line.is_empty() && used + advance > width {
                    lines.push(std::mem::take(&mut line));
                    used = 0.0;
                }
                line.push(c);
                used += advance;
            }
        }
        lines.push(line);
    }
    lines
}

fn contains(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3]
}
fn panel(size: (u32, u32), viewport: [f32; 2]) -> [f32; 4] {
    let scale = (viewport[0] / 1024.)
        .min(viewport[1] / 768.)
        .min((viewport[0] - 28.).max(1.) / size.0 as f32)
        .min((viewport[1] - 24.).max(1.) / size.1 as f32)
        .min(1.);
    [
        (viewport[0] - size.0 as f32 * scale) * 0.5,
        12. * scale,
        size.0 as f32 * scale,
        size.1 as f32 * scale,
    ]
}
fn hit(rows: &[(Hit, [f32; 4])], size: (u32, u32), p: [f32; 2], viewport: [f32; 2]) -> Option<Hit> {
    let r = panel(size, viewport);
    if r[2] <= 0. || r[3] <= 0. || !contains(r, p) {
        return None;
    }
    let p = [
        (p[0] - r[0]) * size.0 as f32 / r[2],
        (p[1] - r[1]) * size.1 as f32 / r[3],
    ];
    rows.iter()
        .rev()
        .find(|(_, r)| contains(*r, p))
        .map(|(a, _)| *a)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twelve_choices_use_two_columns_six_rows_without_a_scroll_footer() {
        let page = Snapshot {
            options: (0..12).map(|i| (i, format!("Option {i}"))).collect(),
            ..Default::default()
        };
        let l = layout(&page, "", 542, Some((64, 64, [10, 10])), 0, |_| 7.);
        assert_eq!(l.choices.len(), 12);
        assert_eq!(l.pages, 1);
        for (i, (_, _, r)) in l.choices.iter().enumerate() {
            assert_eq!(r[0], 18. + (i % 2) as f32 * 253.);
            assert_eq!(r[1], 84. + (i / 2) as f32 * 22.);
        }
        let short = layout(
            &Snapshot {
                text: "Hello".into(),
                options: vec![(1, "Yes".into())],
                ..Default::default()
            },
            "",
            542,
            None,
            0,
            |_| 7.,
        );
        assert!(short.size.1 < l.size.1);
    }
    #[test]
    fn fallback_closes_locally_and_no_old_options_survive_awaiting() {
        let p = Snapshot {
            text: "Hello".into(),
            ..Default::default()
        };
        let l = layout(&p, "", 542, None, 0, |_| 7.);
        assert_eq!(l.choices[0].0, Hit::Close);
        assert_eq!(l.choices[0].1, "See you later");
        let p = Snapshot {
            awaiting: true,
            options: vec![(7, "Old".into())],
            ..Default::default()
        };
        assert!(layout(&p, "", 542, None, 0, |_| 7.).choices.is_empty());
    }
    #[test]
    fn oversized_pages_preserve_all_server_links_with_at_most_six_rows() {
        let page = Snapshot {
            options: (0..32).map(|i| (i, format!("Choice {i}"))).collect(),
            ..Default::default()
        };
        let pages = layout(&page, "", 542, None, 0, |_| 7.).pages;
        let mut ids = Vec::new();
        for n in 0..pages {
            let l = layout(&page, "", 542, None, n, |_| 7.);
            assert!(l.choices.len() <= 12);
            for (a, _, _) in l.choices {
                if let Hit::Choice(id) = a {
                    ids.push(id)
                }
            }
        }
        assert_eq!(ids, (0..32).collect::<Vec<_>>());
    }
    #[test]
    fn picking_uses_both_axes_and_the_dynamic_panel_transform() {
        let rows = [
            (Hit::Choice(1), [18., 90., 240., 20.]),
            (Hit::Choice(2), [271., 90., 240., 20.]),
        ];
        for v in [[1024., 768.], [1366., 768.], [320., 240.], [600., 900.]] {
            let r = panel((542, 125), v);
            assert!(((r[0] + r[2] * 0.5) - v[0] * 0.5).abs() < 0.01);
            let p = [r[0] + 300. * r[2] / 542., r[1] + 95. * r[3] / 125.];
            assert_eq!(hit(&rows, (542, 125), p, v), Some(Hit::Choice(2)));
            assert_eq!(hit(&rows, (542, 125), [-1., -1.], v), None);
            assert!(r[1] + r[3] <= v[1]);
        }
        assert_eq!(text_color(None, None), [255, 255, 0]);
        assert_eq!(
            text_color(Some(Hit::Choice(2)), Some(Hit::Choice(1))),
            [255, 255, 255]
        );
    }
}
