//! Bag cells are presentation state, independent of the server's identity map.
#[derive(Debug, Clone)]
pub struct Slots(pub [Option<u32>; 40]);
impl Default for Slots {
    fn default() -> Self {
        Self([None; 40])
    }
}
impl Slots {
    pub fn sync(&mut self, ids: impl IntoIterator<Item = u32>) {
        let ids: Vec<_> = ids.into_iter().take(512).collect();
        for index in (0..self.0.len()).rev() {
            if self.0[index].is_some_and(|id| !ids.contains(&id)) {
                self.0.copy_within(index + 1.., index);
                self.0[39] = None;
            }
        }
        for id in ids {
            if !self.0.contains(&Some(id))
                && let Some(cell) = self.0.iter_mut().find(|cell| cell.is_none())
            {
                *cell = Some(id);
            }
        }
    }
    pub fn move_to(&mut self, id: u32, target: usize) {
        if target < self.0.len()
            && let Some(source) = self.0.iter().position(|cell| *cell == Some(id))
        {
            self.0.swap(source, target);
        }
    }
    pub fn cell(cursor: [f32; 2], width: u32) -> Option<usize> {
        let [x, y] = [cursor[0] - (width as f32 - 242.0), cursor[1] - 28.0];
        if x < 0.0 || y < 0.0 || x >= 5.0 * 43.0 || y >= 8.0 * 43.0 {
            return None;
        }
        Some((y / 43.0) as usize * 5 + (x / 43.0) as usize)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removal_shifts_later_cells_without_sorting_the_survivors() {
        let mut slots = Slots::default();
        slots.sync([30, 40, 50]);
        slots.sync([10, 30, 50]);
        assert_eq!(&slots.0[..4], &[Some(30), Some(50), Some(10), None]);
        slots.move_to(30, 7);
        slots.sync([50, 30, 10]);
        assert_eq!(slots.0[7], Some(30));
        assert_eq!(slots.0[0], None);
        slots.move_to(50, 2);
        assert_eq!(&slots.0[1..3], &[Some(10), Some(50)]);
    }
    #[test]
    fn bag_coordinates_follow_right_edge() {
        assert_eq!(Slots::cell([1124.0, 28.0], 1366), Some(0));
        assert_eq!(Slots::cell([1338.0, 371.0], 1366), Some(39));
        assert_eq!(Slots::cell([1123.0, 28.0], 1366), None);
    }
}
