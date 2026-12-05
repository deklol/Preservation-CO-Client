// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    Idle,
    WalkLeft,
    WalkRight,
    RunLeft,
    RunRight,
    Jump,
    Social(sandbox_net::social::Social),
}

impl Action {
    /// Cool, Lie and Sit finish their transition and retain the final pose.
    pub fn presentation(self, elapsed: f32, duration: f32) -> (Self, Option<f32>) {
        let progress = elapsed.max(0.0) / duration.max(0.001);
        match self {
            Self::Social(
                sandbox_net::social::Social::Cool
                | sandbox_net::social::Social::Lie
                | sandbox_net::social::Social::Sit,
            ) => (self, Some(progress.min(1.0))),
            _ => (self, Some(progress.fract())),
        }
    }
    pub const ALL: [Self; 16] = [
        Self::Idle,
        Self::WalkLeft,
        Self::WalkRight,
        Self::RunLeft,
        Self::RunRight,
        Self::Jump,
        Self::Social(sandbox_net::social::Social::Cool),
        Self::Social(sandbox_net::social::Social::Kneel),
        Self::Social(sandbox_net::social::Social::Sad),
        Self::Social(sandbox_net::social::Social::Happy),
        Self::Social(sandbox_net::social::Social::Angry),
        Self::Social(sandbox_net::social::Social::Lie),
        Self::Social(sandbox_net::social::Social::Dance),
        Self::Social(sandbox_net::social::Social::Wave),
        Self::Social(sandbox_net::social::Social::Bow),
        Self::Social(sandbox_net::social::Social::Sit),
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Idle => 0,
            Self::WalkLeft => 1,
            Self::WalkRight => 2,
            Self::RunLeft => 3,
            Self::RunRight => 4,
            Self::Jump => 5,
            Self::Social(action) => 6 + action.index(),
        }
    }

    pub const fn catalog_id(self) -> u32 {
        match self {
            Self::Idle => 100,
            Self::WalkLeft => 110,
            Self::WalkRight => 111,
            Self::RunLeft => 120,
            Self::RunRight => 121,
            Self::Jump => 130,
            Self::Social(action) => action.id(),
        }
    }

    pub const fn paired_action(self) -> Option<Self> {
        match self {
            Self::WalkRight => Some(Self::WalkLeft),
            Self::RunRight => Some(Self::RunLeft),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Action;

    #[test]
    fn cool_lie_and_sit_hold_without_wrapping() {
        use sandbox_net::social::Social;
        let cool = Action::Social(Social::Cool);
        let lie = Action::Social(Social::Lie);
        assert_eq!(cool.presentation(0.5, 1.0), (cool, Some(0.5)));
        assert_eq!(cool.presentation(1.0, 1.0), (cool, Some(1.0)));
        assert_eq!(cool.presentation(5.0, 1.0), (cool, Some(1.0)));
        assert_eq!(lie.presentation(5.0, 1.0), (lie, Some(1.0)));
        let sit = Action::Social(Social::Sit);
        assert_eq!(sit.presentation(5.0, 1.0), (sit, Some(1.0)));
        let dance = Action::Social(Social::Dance);
        assert_eq!(dance.presentation(5.5, 1.0), (dance, Some(0.5)));
    }

    #[test]
    fn actions_keep_their_catalog_and_storage_order() {
        assert_eq!(Action::ALL.map(Action::index), std::array::from_fn(|i| i));
        assert_eq!(
            Action::ALL.map(Action::catalog_id),
            [
                100, 110, 111, 120, 121, 130, 230, 210, 170, 150, 160, 270, 1, 190, 200, 250
            ]
        );
    }
}
