//! Native in-world map handoff presentation, separate from login loading.
use crate::assets::Result;
use image::{GenericImageView, Rgba, RgbaImage};
#[derive(Default)]
pub struct View {
    cache: Option<([u32; 2], RgbaImage)>,
}
impl View {
    pub fn render(&mut self, size: [u32; 2]) -> Result<(&RgbaImage, u64)> {
        if self.cache.as_ref().is_none_or(|(old, _)| *old != size) {
            if size.contains(&0) || size.iter().any(|v| *v > 16384) {
                return Err("Invalid map transfer viewport".into());
            }
            let font = crate::labels::italic_font()?;
            let text = "Connecting to the server... Please wait...";
            let width: f32 = text
                .chars()
                .map(|c| font.metrics(c, 12.).advance_width)
                .sum();
            let mut label = RgbaImage::new(width.ceil() as u32 + 4, 24);
            crate::labels::write_sized(&mut label, &font, text, [2., 0.], 12., [255; 3]);
            let mut min = [label.width(), label.height()];
            let mut max = [0, 0];
            for (x, y, _) in label.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
                min[0] = min[0].min(x);
                min[1] = min[1].min(y);
                max[0] = max[0].max(x);
                max[1] = max[1].max(y);
            }
            let mut image = RgbaImage::from_pixel(size[0], size[1], Rgba([0, 0, 0, 255]));
            if min[0] <= max[0] && min[1] <= max[1] {
                let label = image::imageops::crop_imm(
                    &label,
                    min[0],
                    min[1],
                    max[0] - min[0] + 1,
                    max[1] - min[1] + 1,
                );
                image::imageops::overlay(
                    &mut image,
                    &*label,
                    (i64::from(size[0]) - i64::from(label.width())) / 2,
                    (i64::from(size[1]) - i64::from(label.height())) / 2,
                );
            }
            self.cache = Some((size, image));
        }
        Ok((
            &self.cache.as_ref().expect("prepared transfer view").1,
            u64::MAX ^ (u64::from(size[0]) << 32 | u64::from(size[1])),
        ))
    }
}
