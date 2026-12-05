//! Social actions named by the original Control.Ani ButtonA profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Social {
    Cool,
    Kneel,
    Sad,
    Happy,
    Angry,
    Lie,
    Dance,
    Wave,
    Bow,
    Sit,
}
impl Social {
    pub const ALL: [Self; 10] = [
        Self::Cool,
        Self::Kneel,
        Self::Sad,
        Self::Happy,
        Self::Angry,
        Self::Lie,
        Self::Dance,
        Self::Wave,
        Self::Bow,
        Self::Sit,
    ];
    pub const fn index(self) -> usize {
        match self {
            Self::Cool => 0,
            Self::Kneel => 1,
            Self::Sad => 2,
            Self::Happy => 3,
            Self::Angry => 4,
            Self::Lie => 5,
            Self::Dance => 6,
            Self::Wave => 7,
            Self::Bow => 8,
            Self::Sit => 9,
        }
    }
    pub const fn id(self) -> u32 {
        [230, 210, 170, 150, 160, 270, 1, 190, 200, 250][self.index()]
    }
    pub const fn name(self) -> &'static str {
        [
            "Cool", "Kneel", "Sad", "Happy", "Angry", "Lie", "Dance", "Wave", "Bow", "Sit",
        ][self.index()]
    }
    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == id)
    }
    pub const fn control(self) -> u32 {
        [1536, 1537, 1538, 1539, 1540, 1541, 1088, 1726, 1090, 1091][self.index()]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_actions_keep_the_ui_ids_instead_of_emulator_aliases() {
        assert_eq!(
            Social::ALL.map(Social::id),
            [230, 210, 170, 150, 160, 270, 1, 190, 200, 250]
        );
        assert_eq!(Social::from_id(220), None);
        for a in Social::ALL {
            assert_eq!(Social::from_id(a.id()), Some(a));
        }
    }
}
