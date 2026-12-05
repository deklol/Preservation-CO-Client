//! The world is not interactive until warmed GPU work and a full loading frame complete.
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
pub struct Handoff {
    pub requires_loading_frame: bool,
    pub animations_warmed: bool,
    pub passes: usize,
    pub fence: Option<Arc<AtomicBool>>,
    pub bar_presented: bool,
    pub transfer_presented: bool,
    pub revision: Option<u64>,
    pub last_draw: Option<Instant>,
    pub started: Instant,
}
impl Default for Handoff {
    fn default() -> Self {
        Self {
            requires_loading_frame: true,
            animations_warmed: false,
            passes: 0,
            fence: None,
            bar_presented: false,
            transfer_presented: false,
            revision: None,
            last_draw: None,
            started: Instant::now(),
        }
    }
}
impl Handoff {
    pub fn gpu_ready(&self) -> bool {
        self.fence
            .as_ref()
            .is_some_and(|f| f.load(Ordering::Acquire))
    }
    pub fn ready(&self) -> bool {
        self.passes >= self.required_passes()
            && self.gpu_ready()
            && if self.requires_loading_frame {
                self.bar_presented
            } else {
                self.transfer_presented
            }
    }
    pub fn required_passes(&self) -> usize {
        if self.animations_warmed {
            1
        } else {
            crate::action::Action::ALL.len()
        }
    }
    pub fn invalidate(&mut self) {
        self.passes = 0;
        self.fence = None;
        self.bar_presented = false;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_character_skips_repeated_actions_but_still_requires_destination_gpu_work() {
        let mut gate = Handoff {
            animations_warmed: true,
            requires_loading_frame: false,
            ..Default::default()
        };
        assert!(!gate.ready());
        gate.passes = 1;
        assert!(!gate.ready());
        gate.fence = Some(Arc::new(AtomicBool::new(true)));
        assert!(!gate.ready());
        gate.transfer_presented = true;
        assert!(gate.ready());
        gate.invalidate();
        assert!(!gate.ready());
        assert_eq!(
            Handoff::default().required_passes(),
            crate::action::Action::ALL.len()
        );
    }
    #[test]
    fn cpu_completion_or_a_full_bar_alone_cannot_enable_world_input() {
        let mut gate = Handoff {
            passes: crate::action::Action::ALL.len(),
            bar_presented: true,
            ..Default::default()
        };
        assert!(!gate.ready());
        let fence = Arc::new(AtomicBool::new(false));
        gate.fence = Some(fence.clone());
        assert!(!gate.ready());
        fence.store(true, Ordering::Release);
        gate.bar_presented = false;
        assert!(!gate.ready());
        gate.bar_presented = true;
        assert!(gate.ready());
        gate.invalidate();
        assert!(!gate.ready());
    }
    #[test]
    fn portal_handoff_needs_gpu_readiness_without_a_loading_page() {
        let mut gate = Handoff {
            requires_loading_frame: false,
            passes: crate::action::Action::ALL.len(),
            ..Default::default()
        };
        assert!(!gate.ready());
        gate.fence = Some(Arc::new(AtomicBool::new(true)));
        assert!(!gate.ready());
        gate.transfer_presented = true;
        assert!(gate.ready());
        gate.invalidate();
        assert!(!gate.ready());
    }
}
