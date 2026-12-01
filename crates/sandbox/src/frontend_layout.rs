//! Responsive reference coordinates. Foreground art scales uniformly; extra space is reflowed.
use crate::frontend::{Action, Page};
use crate::frontend_view::Rect;
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            width: 1024,
            height: 768,
            scale: 1.0,
        }
    }
}
impl Layout {
    pub fn new(viewport: [f32; 2]) -> Self {
        if viewport[0] <= 0.0 || viewport[1] <= 0.0 {
            return Self::default();
        }
        let scale = (viewport[0] / 1024.0).min(viewport[1] / 768.0);
        Self {
            width: (viewport[0] / scale).round().clamp(1024.0, 4096.0) as u32,
            height: (viewport[1] / scale).round().clamp(768.0, 4096.0) as u32,
            scale,
        }
    }
    pub fn dx(self) -> f32 {
        self.width as f32 - 1024.0
    }
    pub fn dy(self) -> f32 {
        self.height as f32 - 768.0
    }
    pub fn point(self, p: [f32; 2]) -> [f32; 2] {
        [p[0] / self.scale, p[1] / self.scale]
    }
    pub fn rect(self, page: Page, action: Action, mut rect: Rect) -> Rect {
        let (dx, dy) = (self.dx(), self.dy());
        match action {
            Action::Back => rect.1 += dy,
            Action::Next | Action::Create | Action::Login | Action::Exit => {
                rect.0 += dx;
                rect.1 += dy;
            }
            Action::Link(_) => rect.1 += dy,
            Action::Focus(crate::frontend::Field::Account | crate::frontend::Field::Password)
            | Action::ToggleHistory
            | Action::ChooseAccount(_)
            | Action::Remember
            | Action::ClearAccount => {
                rect.0 += dx * 0.5;
                rect.1 += dy;
            }
            Action::Card(i) => {
                rect.0 += dx * i as f32 / 7.0;
                rect.1 += dy * 0.5;
            }
            Action::Server(_) | Action::ServerPage(_) => {
                rect.0 += dx;
                rect.1 += dy * 0.5;
            }
            Action::Group(_) | Action::GroupPage(_) => rect.1 += dy * 0.5,
            Action::Accept
            | Action::Cancel
            | Action::Dismiss
            | Action::DialogAccept
            | Action::DialogCancel => {
                rect.0 += dx * 0.5;
                rect.1 += dy * 0.5;
            }
            _ => {
                rect.0 += dx;
                rect.1 += dy * 0.5;
            }
        }
        if matches!(action, Action::Large(_)) && rect.2 > 100.0 {
            rect.0 -= dx;
        }
        let _ = page;
        rect
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_and_tall_views_use_the_whole_viewport() {
        for viewport in [[1366., 768.], [1920., 1080.], [1024., 900.], [800., 600.]] {
            let l = Layout::new(viewport);
            let p = l.point(viewport);
            assert!((p[0] - l.width as f32).abs() < 1.0);
            assert!((p[1] - l.height as f32).abs() < 1.0);
        }
    }
    #[test]
    fn reflow_preserves_foreground_dimensions_and_anchors() {
        let l = Layout::new([1366., 768.]);
        let a = l.rect(Page::Class, Action::Card(7), Rect(0., 0., 120., 410.));
        assert_eq!((a.0, a.2, a.3), (342., 120., 410.));
        let b = l.rect(Page::Login, Action::Group(0), Rect(10., 20., 158., 58.));
        assert_eq!(b.0, 10.);
    }
}
