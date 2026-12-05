//! Native in-world exit art from Control.Ani; no OS dialog or Flash runtime.
use crate::{
    assets::{Assets, Result},
    frontend::{Action, Confirmation, Frontend, Page},
};
use image::{Pixel, Rgba, RgbaImage};
use sandbox_data::ini::SectionCatalog;

const SIZE: [f32; 2] = [290.0, 110.0];
pub fn panel(viewport: [f32; 2]) -> [f32; 4] {
    let scale = (viewport[0] / 1024.0).min(viewport[1] / 768.0).max(0.0);
    let size = [SIZE[0] * scale, SIZE[1] * scale];
    [
        (viewport[0] - size[0]) * 0.5 + 28.0 * scale,
        (viewport[1] - size[1]) * 0.5 - 34.0 * scale,
        size[0],
        size[1],
    ]
}
fn buttons(f: &Frontend) -> Vec<(Action, [f32; 4])> {
    if f.confirmation == Some(Confirmation::Exit) {
        vec![
            (Action::OfflineTraining, [35.0, 72.0, 78.0, 25.0]),
            (Action::DialogAccept, [150.0, 72.0, 40.0, 23.0]),
            (Action::DialogCancel, [220.0, 72.0, 40.0, 23.0]),
        ]
    } else {
        vec![(Action::Dismiss, [125.0, 72.0, 40.0, 23.0])]
    }
}
pub fn hit(f: &Frontend, cursor: [f32; 2], viewport: [f32; 2]) -> Option<Action> {
    if f.page != Page::World || !f.has_modal() || viewport[0] <= 0.0 || viewport[1] <= 0.0 {
        return None;
    }
    let p = panel(viewport);
    let point = [
        (cursor[0] - p[0]) * SIZE[0] / p[2],
        (cursor[1] - p[1]) * SIZE[1] / p[3],
    ];
    buttons(f)
        .into_iter()
        .find(|(_, r)| {
            point[0] >= r[0] && point[1] >= r[1] && point[0] < r[0] + r[2] && point[1] < r[1] + r[3]
        })
        .map(|(a, _)| a)
}
pub struct View {
    background: RgbaImage,
    buttons: Vec<Vec<RgbaImage>>,
    font: std::sync::Arc<fontdue::Font>,
    cache: Option<(u64, RgbaImage)>,
}
impl View {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let catalog = SectionCatalog::parse(&assets.read("ani/Control.Ani")?);
        let mut load = |name: &str| -> Result<Vec<RgbaImage>> {
            let section = catalog
                .section(name)
                .ok_or("Missing world dialog art section")?;
            let count: usize = section
                .first("FrameAmount")
                .ok_or("Missing world dialog frame count")?
                .parse()?;
            if !(1..=3).contains(&count) {
                return Err("Invalid world dialog frame count".into());
            }
            (0..count)
                .map(|i| {
                    let image = assets.image(
                        section
                            .first(&format!("Frame{i}"))
                            .ok_or("Missing world dialog image")?,
                    )?;
                    if image.width() > 1024 || image.height() > 1024 {
                        return Err("Oversized world dialog image".into());
                    }
                    Ok(image)
                })
                .collect()
        };
        let background = load("Dialog15")?.remove(0);
        let buttons = ["Exercise", "Button0", "Button7"]
            .into_iter()
            .map(&mut load)
            .collect::<Result<_>>()?;
        Ok(Self {
            background,
            buttons,
            font: crate::labels::italic_font()?,
            cache: None,
        })
    }
    pub fn render(&mut self, f: &Frontend) -> Option<(&RgbaImage, u64)> {
        if f.page != Page::World || !f.has_modal() {
            return None;
        }
        if self
            .cache
            .as_ref()
            .is_none_or(|(rev, _)| *rev != f.revision)
        {
            let mut image = RgbaImage::new(SIZE[0] as u32, SIZE[1] as u32);
            image::imageops::overlay(&mut image, &self.background, 0, 0);
            let text = f.modal_message().unwrap_or_default();
            if let Some(lines) =
                crate::unicode_text::wrap(&text, 270., 12., crate::unicode_text::Style::Sans)
            {
                let mut label = RgbaImage::new(image.width(), 65);
                for (i, line) in lines.iter().take(3).enumerate() {
                    let x = crate::unicode_text::right_aligned_x(
                        line,
                        12.,
                        crate::unicode_text::Style::Sans,
                        10.,
                        270.,
                    );
                    if !crate::unicode_text::draw(
                        &mut label,
                        [x, 14. + i as f32 * 15.],
                        12.,
                        line,
                        [255, 255, 0, 255],
                        crate::unicode_text::Style::Sans,
                    ) {
                        crate::labels::write_sized(
                            &mut label,
                            &self.font,
                            line,
                            [x, 14. + i as f32 * 15.],
                            12.,
                            [255, 255, 0],
                        );
                    }
                }
                image::imageops::overlay(&mut image, &label, 0, 0);
            } else {
                let mut pen = [10.0, 14.0];
                for word in text.split_whitespace() {
                    let width: f32 = word
                        .chars()
                        .map(|c| self.font.metrics(c, 12.0).advance_width)
                        .sum();
                    if pen[0] + width > 280.0 {
                        pen = [10.0, pen[1] + 15.0]
                    }
                    for c in word.chars().chain(std::iter::once(' ')) {
                        let (m, mask) = self.font.rasterize(c, 12.0);
                        for y in 0..m.height {
                            for x in 0..m.width {
                                let px = pen[0].round() as i32 + m.xmin + x as i32;
                                let py = pen[1] as i32 + 12 - m.ymin - m.height as i32 + y as i32;
                                if px >= 0 && py >= 0 && px < image.width() as i32 && py < 65 {
                                    image.get_pixel_mut(px as u32, py as u32).blend(&Rgba([
                                        255,
                                        255,
                                        0,
                                        mask[y * m.width + x],
                                    ]));
                                }
                            }
                        }
                        pen[0] += m.advance_width;
                    }
                }
            }
            for (action, rect) in buttons(f) {
                let i = match action {
                    Action::OfflineTraining => 0,
                    Action::DialogCancel => 2,
                    _ => 1,
                };
                let state = if f.pressed == Some(action) {
                    1
                } else if f.hover == Some(action) && self.buttons[i].len() > 2 {
                    2
                } else {
                    0
                };
                let frame = &self.buttons[i][state];
                image::imageops::overlay(&mut image, frame, rect[0] as i64, rect[1] as i64);
            }
            self.cache = Some((f.revision, image));
        }
        self.cache
            .as_ref()
            .map(|(revision, image)| (image, *revision))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn world_buttons_scale_and_stay_in_the_game_viewport() {
        let catalog = sandbox_data::servers::ServerCatalog { groups: Vec::new() };
        let mut f = Frontend::new(catalog, true);
        f.apply(Action::Exit, std::time::Duration::ZERO);
        for viewport in [
            [1024.0, 768.0],
            [1366.0, 768.0],
            [600.0, 900.0],
            [320.0, 240.0],
        ] {
            let p = panel(viewport);
            assert!(
                p[0] >= 0.0
                    && p[1] >= 0.0
                    && p[0] + p[2] <= viewport[0]
                    && p[1] + p[3] <= viewport[1]
            );
            for (action, r) in buttons(&f) {
                let point = [
                    p[0] + (r[0] + r[2] * 0.5) * p[2] / SIZE[0],
                    p[1] + (r[1] + r[3] * 0.5) * p[3] / SIZE[1],
                ];
                assert_eq!(hit(&f, point, viewport), Some(action));
            }
            assert_eq!(hit(&f, [0.0, 0.0], viewport), None);
        }
    }
}
