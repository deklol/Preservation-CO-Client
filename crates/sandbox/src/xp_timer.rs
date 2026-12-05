//! Native XP-ready bar: Conquer 0x4a8a52 / 0x4db40c, twenty seconds.
use std::time::Duration;

pub const WINDOW: Duration = Duration::from_secs(20);

pub fn bar(elapsed: Duration, viewport: [u32; 2]) -> Option<([f32; 4], usize)> {
    // Owner-requested lift above the taller, full-width rewrite HUD.
    const BOTTOM: u32 = 95;
    if elapsed >= WINDOW || viewport[0] <= 110 || viewport[1] < BOTTOM {
        return None;
    }
    let remaining = (20_000 - elapsed.as_millis() as u32).max(50);
    let left = 100 + (viewport[0] - 110) * (20_000 - remaining) / 20_000;
    let index = ((20_000 - remaining) * 510 / 20_000) as usize;
    Some((
        [
            left as f32,
            (viewport[1] - BOTTOM) as f32,
            (viewport[0] - 10 - left) as f32,
            10.,
        ],
        index,
    ))
}

pub fn palette(index: usize) -> [u8; 4] {
    let index = index.min(510);
    if index <= 255 {
        [index as u8, 255, 0, 255]
    } else {
        [255, (510 - index) as u8, 0, 255]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn countdown_shrinks_from_left_and_changes_green_yellow_red() {
        assert_eq!(
            bar(Duration::ZERO, [1024, 768]),
            Some(([100., 673., 914., 10.], 0))
        );
        assert_eq!(
            bar(Duration::from_secs(10), [1024, 768]),
            Some(([557., 673., 457., 10.], 255))
        );
        assert!(bar(WINDOW, [1024, 768]).is_none());
        assert_eq!(palette(0), [0, 255, 0, 255]);
        assert_eq!(palette(255), [255, 255, 0, 255]);
        assert_eq!(palette(510), [255, 0, 0, 255]);
        assert_eq!(
            bar(Duration::ZERO, [1366, 900]).unwrap().0,
            [100., 805., 1256., 10.]
        );
    }
}
