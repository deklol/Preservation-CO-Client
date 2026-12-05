// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::{assets::Result, character::Character};
use image::{Pixel, Rgba, RgbaImage};
use std::sync::{Arc, OnceLock};

const FONT_SIZE: f32 = 12.0;
const GUILD_COLOUR: [u8; 3] = [255, 255, 0];
const RANK_COLOUR: [u8; 3] = [145, 185, 255];

type CachedFont = OnceLock<std::result::Result<Arc<fontdue::Font>, String>>;
fn cached_font(
    cache: &CachedFont,
    load: impl FnOnce() -> Result<fontdue::Font>,
) -> Result<Arc<fontdue::Font>> {
    cache
        .get_or_init(|| load().map(Arc::new).map_err(|e| e.to_string()))
        .clone()
        .map_err(Into::into)
}
pub(crate) fn font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font(&[fontdb::Family::Name("Arial"), fontdb::Family::SansSerif])
    })
}
pub(crate) fn monospace_font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font(&[
            fontdb::Family::Name("Courier New"),
            fontdb::Family::Monospace,
        ])
    })
}
fn system_font(families: &[fontdb::Family<'_>]) -> Result<fontdue::Font> {
    system_font_style(families, fontdb::Style::Normal)
}
pub(crate) fn italic_font() -> Result<Arc<fontdue::Font>> {
    static FONT: CachedFont = OnceLock::new();
    cached_font(&FONT, || {
        system_font_style(
            &[fontdb::Family::Name("Arial"), fontdb::Family::SansSerif],
            fontdb::Style::Italic,
        )
    })
}
fn system_font_style(
    families: &[fontdb::Family<'_>],
    style: fontdb::Style,
) -> Result<fontdue::Font> {
    let mut database = fontdb::Database::new();
    database.load_system_fonts();
    let id = database
        .query(&fontdb::Query {
            families,
            style,
            ..Default::default()
        })
        .ok_or("No system sans-serif font available")?;
    Ok(database
        .with_face_data(id, |bytes, index| {
            fontdue::Font::from_bytes(
                bytes,
                fontdue::FontSettings {
                    collection_index: index,
                    ..Default::default()
                },
            )
        })
        .ok_or("Font unavailable")??)
}

fn width(font: &fontdue::Font, text: &str) -> f32 {
    if let Some(width) =
        crate::unicode_text::width(text, FONT_SIZE, crate::unicode_text::Style::Sans)
    {
        return width;
    }
    text.chars()
        .map(|c| font.metrics(c, FONT_SIZE).advance_width)
        .sum()
}

fn text(image: &mut RgbaImage, font: &fontdue::Font, spans: &[(&str, [u8; 3])], origin: [f32; 2]) {
    text_sized(image, font, spans, origin, FONT_SIZE);
}
fn text_sized(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    spans: &[(&str, [u8; 3])],
    origin: [f32; 2],
    size: f32,
) {
    if crate::unicode_text::draw_spans(image, origin, size, spans, crate::unicode_text::Style::Sans)
    {
        return;
    }
    for shadow in [true, false] {
        let mut cursor = origin[0].round();
        for &(text, colour) in spans {
            let colour = if shadow { [0, 0, 0] } else { colour };
            let offset = i32::from(shadow);
            for character in text.chars() {
                let (metrics, bitmap) = font.rasterize(character, size);
                for row in 0..metrics.height {
                    for column in 0..metrics.width {
                        let x = cursor.round() as i32 + metrics.xmin + column as i32 + offset;
                        let y = origin[1].round() as i32 + size.round() as i32
                            - metrics.ymin
                            - metrics.height as i32
                            + row as i32
                            + offset;
                        if x < 0 || y < 0 || x >= image.width() as i32 || y >= image.height() as i32
                        {
                            continue;
                        }
                        let alpha = bitmap[row * metrics.width + column];
                        let source = Rgba([colour[0], colour[1], colour[2], alpha]);
                        image.get_pixel_mut(x as u32, y as u32).blend(&source);
                    }
                }
                cursor += metrics.advance_width;
            }
        }
    }
}
pub(crate) fn write(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    value: &str,
    origin: [f32; 2],
    color: [u8; 3],
) {
    text(image, font, &[(value, color)], origin);
}
pub(crate) fn write_sized(
    image: &mut RgbaImage,
    font: &fontdue::Font,
    value: &str,
    origin: [f32; 2],
    size: f32,
    color: [u8; 3],
) {
    text_sized(image, font, &[(value, color)], origin, size);
}

pub fn image(character: &Character) -> Result<RgbaImage> {
    let font = font()?;
    let mut image = RgbaImage::new(256, 40);
    let separator = if character.guild.is_empty() || character.guild_rank.is_empty() {
        ""
    } else {
        " "
    };
    let guild_width = width(&font, &character.guild)
        + width(&font, separator)
        + width(&font, &character.guild_rank);
    text(
        &mut image,
        &font,
        &[
            (&character.guild, GUILD_COLOUR),
            (separator, GUILD_COLOUR),
            (&character.guild_rank, RANK_COLOUR),
        ],
        [(256.0 - guild_width) * 0.5, 0.0],
    );
    text(
        &mut image,
        &font,
        &[(&character.name, [255, 255, 255])],
        [(256.0 - width(&font, &character.name)) * 0.5, 13.0],
    );
    if character.maximum_health == 0 {
        return Ok(image);
    }
    for y in 28..34 {
        for x in 102..154 {
            image.put_pixel(x, y, Rgba([0, 0, 0, 255]));
        }
    }
    let fraction =
        character.health as f32 / character.maximum_health.max(character.health).max(1) as f32;
    let filled_width = (50.0 * fraction).round() as u32;
    for y in 29..33 {
        for x in 103..103 + filled_width {
            image.put_pixel(x, y, Rgba([34, 190, 62, 255]));
        }
    }
    Ok(image)
}

pub fn build_banner(server: &str) -> Result<RgbaImage> {
    status_banner(&crate::world_info::line(server, None, None, None, None))
}
pub fn status_banner(banner: &str) -> Result<RgbaImage> {
    let font = italic_font()?;
    let mut image = RgbaImage::new(width(&font, banner).ceil() as u32 + 2, 16);
    text(&mut image, &font, &[(banner, GUILD_COLOUR)], [0.0, 0.0]);
    Ok(image)
}

pub fn npc_name(name: &str) -> Result<RgbaImage> {
    let font = font()?;
    let mut image = RgbaImage::new(256, 18);
    text(
        &mut image,
        &font,
        &[(name, [70, 220, 70])],
        [(256.0 - width(&font, name)) * 0.5, 0.0],
    );
    Ok(image)
}
pub fn actor_name(name: &str, health: u64, maximum: u32) -> Result<RgbaImage> {
    let font = font()?;
    let mut image = RgbaImage::new(256, 34);
    text(
        &mut image,
        &font,
        &[(name, [255, 255, 255])],
        [(256. - width(&font, name)) * 0.5, 0.],
    );
    actor_bar(&mut image, health, maximum);
    Ok(image)
}
fn actor_bar(image: &mut RgbaImage, health: u64, maximum: u32) {
    // The initial spawn is already an HP observation. No later attribute
    // update is needed to show its bar. Unknown capacities stay unknown;
    // an alive actor with missing catalog metadata has an unquantified full bar.
    if health > 0 {
        for y in 20..26 {
            for x in 102..154 {
                image.put_pixel(x, y, Rgba([0, 0, 0, 255]));
            }
        }
        let fill = if maximum == 0 {
            50
        } else {
            (50. * (health as f64 / f64::from(maximum)).clamp(0., 1.)).round() as u32
        };
        for y in 21..25 {
            for x in 103..103 + fill {
                image.put_pixel(x, y, Rgba([230, 0, 0, 255]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn living_actor_bar_is_red_and_dead_actor_has_no_empty_black_bar() {
        let mut alive = RgbaImage::new(256, 34);
        actor_bar(&mut alive, 33, 33);
        assert_eq!(alive.get_pixel(103, 21).0, [230, 0, 0, 255]);
        let mut dead = RgbaImage::new(256, 34);
        actor_bar(&mut dead, 0, 33);
        assert_eq!(dead.get_pixel(103, 21).0, [0, 0, 0, 0]);
        let mut unknown = RgbaImage::new(256, 34);
        actor_bar(&mut unknown, 50000, 0);
        assert_eq!(unknown.get_pixel(103, 21).0, [230, 0, 0, 255]);
    }

    #[test]
    fn unavailable_fonts_are_not_rescanned_for_every_new_label() {
        let cache = OnceLock::new();
        assert!(cached_font(&cache, || Err("Unavailable test font".into())).is_err());
        assert!(cached_font(&cache, || panic!("font scan repeated")).is_err());
    }

    #[test]
    fn translucent_text_preserves_the_shadow_under_it() {
        let mut pixel = Rgba([0_u8, 0, 0, 255]);
        pixel.blend(&Rgba([255, 255, 255, 128]));
        assert!(pixel[3] >= 254);
        assert!((127..=129).contains(&pixel[0]));
    }

    #[test]
    fn guild_and_rank_use_different_client_colours() {
        assert_eq!(GUILD_COLOUR, [255, 255, 0]);
        assert_eq!(RANK_COLOUR, [145, 185, 255]);
    }
}
