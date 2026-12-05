//! Opt-in Unicode presentation. This module never encodes network packets.
use cosmic_text::{
    Align, Attrs, Buffer, Color, Cursor, Family, FontSystem, Metrics, Shaping, SwashCache, Wrap,
};
use image::{Pixel, Rgba, RgbaImage};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};
use unicode_properties::UnicodeEmoji;
use unicode_segmentation::UnicodeSegmentation;

static ENABLED: AtomicBool = AtomicBool::new(false);
static EMOJI_FONT: OnceLock<Vec<u8>> = OnceLock::new();
pub fn enable(assets: &std::path::Path) -> crate::assets::Result<()> {
    use sha2::{Digest, Sha256};
    let directory = assets
        .parent()
        .ok_or("Missing assets parent")?
        .join("fonts");
    let path = directory.join("NotoColorEmoji.ttf");
    if path.is_file() {
        if std::fs::metadata(&path)?.len() > 16 * 1024 * 1024 {
            return Err("Emoji font exceeds limit".into());
        }
        let bytes = std::fs::read(path)?;
        let manifest = include_str!("../../../tools/fonts/manifest.tsv");
        let expected = manifest
            .lines()
            .next()
            .and_then(|line| line.split('\t').nth(2))
            .ok_or("Invalid font manifest")?;
        if format!("{:x}", Sha256::digest(&bytes)) != expected {
            return Err("Emoji font fingerprint mismatch; run unicode-fonts script".into());
        }
        let _ = EMOJI_FONT.set(bytes);
    } else {
        eprintln!(
            "Experimental Unicode uses system emoji fallback; prepare assets/fonts with scripts/windows/unicode-fonts.ps1 or scripts/linux/unicode-fonts.sh for consistent flags/emoji."
        );
    }
    ENABLED.store(true, Ordering::Relaxed);
    let _ = engine(); // Scan fallback fonts at startup, before the first typed glyph.
    Ok(())
}
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}
pub fn applies(text: &str) -> bool {
    enabled() && !text.is_ascii()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Sans,
    Mono,
}
pub fn previous(text: &str, caret: usize) -> usize {
    text[..caret]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(i, _)| i)
}
pub fn next(text: &str, caret: usize) -> usize {
    caret + text[caret..].graphemes(true).next().map_or(0, str::len)
}
pub fn count(text: &str) -> usize {
    text.graphemes(true).count()
}
pub fn mask(text: &str) -> String {
    "*".repeat(if enabled() {
        count(text)
    } else {
        text.chars().count()
    })
}
pub fn pop(text: &mut String) {
    text.truncate(previous(text, text.len()));
}
pub fn valid_field(text: &str, max: usize) -> bool {
    text.len() <= 1024
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        && count(text) <= max
}

#[derive(Clone, PartialEq, Eq)]
struct Key {
    text: String,
    size: u32,
    color: [u8; 4],
    style: Style,
    colors: Vec<(usize, [u8; 4])>,
}
struct Raster {
    image: RgbaImage,
    shadow: RgbaImage,
    width: f32,
    carets: Vec<(usize, f32)>,
    rtl: bool,
    glyphs: usize,
    missing: usize,
}
struct Engine {
    fonts: FontSystem,
    swash: SwashCache,
    cache: VecDeque<(Key, Arc<Raster>)>,
    bytes: usize,
    draws: usize,
}
const PAD: i64 = 8;
impl Engine {
    fn new() -> Self {
        let mut fonts = FontSystem::new();
        if let Some(bytes) = EMOJI_FONT.get() {
            fonts.db_mut().load_font_data(bytes.clone());
        }
        Self {
            fonts,
            swash: SwashCache::new(),
            cache: VecDeque::new(),
            bytes: 0,
            draws: 0,
        }
    }
    fn buffer(&mut self, text: &str, size: f32, style: Style, width: Option<f32>) -> Buffer {
        self.buffer_colored(text, size, style, width, &[])
    }
    fn buffer_colored(
        &mut self,
        text: &str,
        size: f32,
        style: Style,
        width: Option<f32>,
        colors: &[(usize, [u8; 4])],
    ) -> Buffer {
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, size * 1.4));
        buffer.set_size(width, None);
        buffer.set_wrap(if width.is_some() {
            Wrap::WordOrGlyph
        } else {
            Wrap::None
        });
        let attrs = Attrs::new().family(if style == Style::Mono {
            Family::Monospace
        } else {
            Family::SansSerif
        });
        if EMOJI_FONT.get().is_some() || !colors.is_empty() {
            buffer.set_rich_text(
                text.grapheme_indices(true).map(|(index, g)| {
                    let emoji = EMOJI_FONT.get().is_some()
                        && !g.contains('\u{fe0e}')
                        && (g.chars().any(|c| !c.is_ascii() && c.is_emoji_char())
                            || g.contains('\u{20e3}'));
                    let mut attr = if emoji {
                        attrs.clone().family(Family::Name("Noto Color Emoji"))
                    } else {
                        attrs.clone()
                    };
                    if let Some((_, c)) = colors.iter().find(|(end, _)| index < *end) {
                        attr = attr.color(Color::rgba(c[0], c[1], c[2], c[3]));
                    }
                    (g, attr)
                }),
                &attrs,
                Shaping::Advanced,
                Some(Align::Left),
            );
        } else {
            buffer.set_text(text, &attrs, Shaping::Advanced, Some(Align::Left));
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }
    fn raster(
        &mut self,
        text: &str,
        size: f32,
        color: [u8; 4],
        style: Style,
    ) -> Option<Arc<Raster>> {
        self.raster_colored(text, size, color, style, &[])
    }
    fn raster_colored(
        &mut self,
        text: &str,
        size: f32,
        color: [u8; 4],
        style: Style,
        colors: &[(usize, [u8; 4])],
    ) -> Option<Arc<Raster>> {
        if text.len() > 8192 || !(1.0..=96.0).contains(&size) || text.contains(['\n', '\r']) {
            return None;
        }
        let key = Key {
            text: text.into(),
            size: size.to_bits(),
            color,
            style,
            colors: colors.to_vec(),
        };
        if let Some(i) = self.cache.iter().position(|(k, _)| *k == key) {
            let entry = self.cache.remove(i)?;
            let result = entry.1.clone();
            self.cache.push_back(entry);
            return Some(result);
        }
        let mut buffer = self.buffer_colored(text, size, style, None, colors);
        let width = buffer.layout_runs().map(|r| r.line_w).fold(0.0, f32::max);
        if width > 8192.0 {
            return None;
        }
        let baseline = buffer.layout_runs().next().map_or(size, |r| r.line_y);
        let mut image = RgbaImage::new(
            width.ceil() as u32 + 2 * PAD as u32 + 2,
            (size * 2.).ceil() as u32 + 2 * PAD as u32,
        );
        let mut carets = Vec::new();
        for i in text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
        {
            if let Some((x, _)) = buffer.cursor_position(&Cursor::new(0, i)) {
                carets.push((i, x));
            }
        }
        let rtl = buffer.is_rtl(0).unwrap_or(false);
        let glyphs = buffer.layout_runs().map(|r| r.glyphs.len()).sum();
        let missing = buffer
            .layout_runs()
            .flat_map(|r| r.glyphs)
            .filter(|g| g.glyph_id == 0)
            .count();
        buffer.draw(
            &mut self.fonts,
            &mut self.swash,
            Color::rgba(color[0], color[1], color[2], color[3]),
            |x, y, w, h, c| {
                for yy in 0..h {
                    for xx in 0..w {
                        let px = i64::from(x) + i64::from(xx) + PAD;
                        let py =
                            i64::from(y) + i64::from(yy) + PAD + (size - baseline).round() as i64;
                        if px >= 0
                            && py >= 0
                            && px < i64::from(image.width())
                            && py < i64::from(image.height())
                        {
                            image.get_pixel_mut(px as u32, py as u32).blend(&Rgba([
                                c.r(),
                                c.g(),
                                c.b(),
                                c.a(),
                            ]));
                        }
                    }
                }
            },
        );
        self.draws += 1;
        if self.draws.is_multiple_of(256) {
            self.swash = SwashCache::new();
        }
        let shadow = RgbaImage::from_fn(image.width(), image.height(), |x, y| {
            Rgba([0, 0, 0, image.get_pixel(x, y)[3]])
        });
        let result = Arc::new(Raster {
            image,
            shadow,
            width,
            carets,
            rtl,
            glyphs,
            missing,
        });
        while self.cache.len() >= 128
            || self.bytes + result.image.as_raw().len() * 2 > 16 * 1024 * 1024
        {
            let (_, old) = self.cache.pop_front()?;
            self.bytes -= old.image.as_raw().len() * 2;
        }
        self.bytes += result.image.as_raw().len() * 2;
        self.cache.push_back((key, result.clone()));
        Some(result)
    }
}
fn engine() -> &'static Mutex<Engine> {
    static ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();
    ENGINE.get_or_init(|| Mutex::new(Engine::new()))
}
pub fn width(text: &str, size: f32, style: Style) -> Option<f32> {
    if !applies(text) {
        return None;
    }
    Some(
        engine()
            .lock()
            .ok()?
            .raster(text, size, [255; 4], style)?
            .width,
    )
}
pub fn draw(
    image: &mut RgbaImage,
    p: [f32; 2],
    size: f32,
    text: &str,
    color: [u8; 4],
    style: Style,
) -> bool {
    if !applies(text) {
        return false;
    }
    if let Some(raster) = engine()
        .lock()
        .ok()
        .and_then(|mut e| e.raster(text, size, color, style))
    {
        image::imageops::overlay(
            image,
            &raster.image,
            p[0].round() as i64 - PAD,
            p[1].round() as i64 - PAD,
        );
    }
    true
}
pub fn draw_spans(
    image: &mut RgbaImage,
    p: [f32; 2],
    size: f32,
    spans: &[(&str, [u8; 3])],
    style: Style,
) -> bool {
    if !enabled() || spans.iter().all(|(s, _)| s.is_ascii()) {
        return false;
    }
    if spans.len() > 16 || spans.iter().map(|(s, _)| s.len()).sum::<usize>() > 8192 {
        return true;
    }
    let mut text = String::new();
    let mut colors = Vec::new();
    for &(s, c) in spans {
        text.push_str(s);
        colors.push((text.len(), [c[0], c[1], c[2], 255]));
    }
    if let Some(raster) = engine()
        .lock()
        .ok()
        .and_then(|mut e| e.raster_colored(&text, size, [255; 4], style, &colors))
    {
        let x = p[0].round() as i64 - PAD;
        let y = p[1].round() as i64 - PAD;
        image::imageops::overlay(image, &raster.shadow, x + 1, y + 1);
        image::imageops::overlay(image, &raster.image, x, y);
    }
    true
}
pub fn caret(text: &str, index: usize, size: f32, style: Style) -> Option<f32> {
    if !applies(text) {
        return None;
    }
    let r = engine().lock().ok()?.raster(text, size, [255; 4], style)?;
    r.carets.iter().find(|(i, _)| *i == index).map(|(_, x)| *x)
}
pub fn rtl(text: &str, size: f32, style: Style) -> bool {
    applies(text)
        && engine()
            .lock()
            .ok()
            .and_then(|mut e| e.raster(text, size, [255; 4], style))
            .is_some_and(|r| r.rtl)
}
pub fn right_aligned_x(text: &str, size: f32, style: Style, left: f32, width: f32) -> f32 {
    if rtl(text, size, style) {
        left + (width - self::width(text, size, style).unwrap_or(0.)).max(0.)
    } else {
        left
    }
}
pub fn visual_move(text: &str, index: usize, right: bool) -> Option<usize> {
    if !applies(text) {
        return None;
    }
    let r = engine()
        .lock()
        .ok()?
        .raster(text, 14., [255; 4], Style::Mono)?;
    let x = r.carets.iter().find(|(i, _)| *i == index)?.1;
    r.carets
        .iter()
        .filter(|(_, p)| if right { *p > x + 0.01 } else { *p < x - 0.01 })
        .min_by(|(_, a), (_, b)| (a - x).abs().total_cmp(&(b - x).abs()))
        .map(|(i, _)| *i)
        .or(Some(index))
}
pub fn wrap(text: &str, width: f32, size: f32, style: Style) -> Option<Vec<String>> {
    if !applies(text) || text.len() > 8192 || !width.is_finite() || width < 1. {
        return None;
    }
    let mut engine = engine().lock().ok()?;
    let buffer = engine.buffer(text, size, style, Some(width));
    let mut lines = Vec::new();
    for run in buffer.layout_runs() {
        let start = run.glyphs.iter().map(|g| g.start).min().unwrap_or(0);
        let end = run.glyphs.iter().map(|g| g.end).max().unwrap_or(0);
        let mut text = run.text.get(start..end)?.trim_end();
        let display = |s: &str| {
            if run.rtl {
                format!("\u{200f}{s}")
            } else {
                s.into()
            }
        };
        // Re-shaping a cropped Arabic line can change its joining forms and
        // advances. Recheck the actual raster width, never split a grapheme.
        loop {
            let mut end = text.len();
            while end > 0
                && engine
                    .raster(&display(&text[..end]), size, [255; 4], style)?
                    .width
                    > width
            {
                let cut = previous(text, end);
                if cut == 0 {
                    break;
                }
                end = cut;
            }
            lines.push(display(text[..end].trim_end()));
            if end == text.len() {
                break;
            }
            text = text[end..].trim_start();
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    Some(lines)
}

pub fn export(directory: &std::path::Path) -> crate::assets::Result<()> {
    if !enabled() {
        return Err("--check-unicode requires --experimental-unicode".into());
    }
    std::fs::create_dir(directory)?;
    let mut image = RgbaImage::from_pixel(1000, 300, Rgba([25, 35, 45, 255]));
    let mut records = Vec::new();
    for (i, text) in [
        "مرحبا بالعالم",
        "السلام عليكم — Conquer 5065 (123)",
        "العربية: سَلَامٌ 👋🏽 ❤️ 👨‍👩‍👧‍👦 🇪🇬",
        "Tooltip: سيف خارق +12 ⚔️ — 1,234 CPs",
    ]
    .iter()
    .enumerate()
    {
        let r = engine()
            .lock()
            .map_err(|_| "Text engine lock failed")?
            .raster(text, 26., [255; 4], Style::Sans)
            .ok_or("Unicode layout failed")?;
        if r.missing > 0 {
            return Err(format!("Unicode sample has {} missing glyphs; install Arabic fonts and prepare the emoji font",r.missing).into());
        }
        image::imageops::overlay(&mut image, &r.image, 20, 20 + i as i64 * 65);
        records.push(serde_json::json!({"text":text,"rtl":r.rtl,"glyphs":r.glyphs,"missingGlyphs":r.missing,"width":r.width}));
    }
    image.save(directory.join("unicode-text.png"))?;
    let mut rich = RgbaImage::from_pixel(500, 50, Rgba([25, 35, 45, 255]));
    draw_spans(
        &mut rich,
        [10., 8.],
        24.,
        &[
            ("نقابة التوأم", [255, 255, 0]),
            (" ", [255, 255, 0]),
            ("Guild Leader 👑", [145, 185, 255]),
        ],
        Style::Sans,
    );
    rich.save(directory.join("unicode-rich.png"))?;
    let arabic = "مرحبا بالعالم";
    let first = caret(arabic, 0, 26., Style::Sans).ok_or("Missing RTL caret")?;
    let last = caret(arabic, arabic.len(), 26., Style::Sans).ok_or("Missing RTL caret")?;
    if first <= last || visual_move(arabic, 0, false).is_none_or(|i| i == 0) {
        return Err("RTL caret navigation failed".into());
    }
    for line in wrap("السلام عليكم 👨‍👩‍👧‍👦 مرحبا بالعالم 🇪🇬", 120., 18., Style::Sans)
        .ok_or("Unicode wrapping failed")?
    {
        if width(&line, 18., Style::Sans).unwrap_or(0.) > 121. {
            return Err("Unicode wrap exceeds its bound".into());
        }
    }
    {
        let mut e = engine().lock().map_err(|_| "Text engine lock failed")?;
        let a = e
            .raster(arabic, 18., [255; 4], Style::Sans)
            .ok_or("Missing cached raster")?;
        let b = e
            .raster(arabic, 18., [255; 4], Style::Sans)
            .ok_or("Missing cached raster")?;
        if !Arc::ptr_eq(&a, &b) {
            return Err("Unicode raster was not reused".into());
        }
        for i in 0..140 {
            e.raster(&format!("مرحبا {i}"), 12., [255; 4], Style::Sans)
                .ok_or("Cache-bound fixture failed")?;
        }
        if e.cache.len() > 128 || e.bytes > 16 * 1024 * 1024 {
            return Err("Unicode cache exceeds bounds".into());
        }
    }
    std::fs::write(
        directory.join("unicode-text.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"experimental":true,"networkEncodingChanged":false,"localEmojiFont":EMOJI_FONT.get().is_some(),"rtlCaretChecked":true,"wrappingChecked":true,"cacheBoundChecked":true,"samples":records}),
        )?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graphemes_keep_arabic_marks_and_emoji_sequences_intact() {
        for s in ["سَ", "👋🏽", "👨‍👩‍👧‍👦", "🇪🇬", "❤️", "e\u{301}"]
        {
            assert_eq!(count(s), 1);
            assert_eq!(previous(s, s.len()), 0);
            assert_eq!(next(s, 0), s.len());
            let mut text = format!("a{s}");
            pop(&mut text);
            assert_eq!(text, "a");
        }
        assert!(valid_field("مرحبا 👨‍👩‍👧‍👦", 15));
        assert!(!valid_field("a\nb", 15));
        assert!(!valid_field(&"a".repeat(16), 15));
    }
}
