// Scene magnification is presentation-only; movement remains in map coordinates.
#[derive(Default)]
pub struct SceneZoom {
    steps: f32,
}

impl SceneZoom {
    pub fn scroll(&mut self, lines: f32) {
        if lines.is_finite() {
            self.steps = (self.steps + lines).clamp(0.0, 15.0);
        }
    }

    pub fn factor(&self) -> f32 {
        1.0 + self.steps * 0.1
    }

    pub fn unzoom_about(&self, point: [f32; 2], anchor: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| {
            let center = anchor[i];
            center + (point[i] - center) / self.factor()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_limits_fractional_input_and_return_to_original() {
        let mut zoom = SceneZoom::default();
        assert_eq!(zoom.factor(), 1.0);
        zoom.scroll(0.5);
        assert_eq!(zoom.factor(), 1.05);
        zoom.scroll(100.0);
        assert_eq!(zoom.factor(), 2.5);
        zoom.scroll(f32::NAN);
        zoom.scroll(f32::INFINITY);
        assert_eq!(zoom.factor(), 2.5);
        zoom.scroll(-100.0);
        assert_eq!(zoom.factor(), 1.0);
    }

    #[test]
    fn inverse_preserves_world_targets_and_center_at_each_viewport() {
        let mut zoom = SceneZoom::default();
        for lines in [0.0, 3.0, 7.0, 10.0] {
            zoom.scroll(lines);
            for viewport in [[1366.0, 768.0], [800.0, 1000.0]] {
                let center = viewport.map(|v| v * 0.5);
                assert_eq!(zoom.unzoom_about(center, center), center);
                let original = [center[0] + 123.0, center[1] - 87.0];
                let displayed =
                    std::array::from_fn(|i| center[i] + (original[i] - center[i]) * zoom.factor());
                let restored = zoom.unzoom_about(displayed, center);
                for i in 0..2 {
                    assert!((restored[i] - original[i]).abs() < 0.001);
                }
            }
        }
    }
    #[test]
    fn clamped_camera_keeps_the_off_center_player_as_zoom_anchor() {
        let mut zoom = SceneZoom::default();
        zoom.scroll(15.);
        let anchor = [40., 710.];
        let original = [240., 510.];
        let displayed =
            [0, 1].map(|axis| anchor[axis] + (original[axis] - anchor[axis]) * zoom.factor());
        assert_eq!(zoom.unzoom_about(displayed, anchor), original);
        assert_eq!(zoom.unzoom_about(anchor, anchor), anchor);
    }
}
