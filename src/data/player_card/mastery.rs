pub(crate) const MAX_LEVEL: u32 = 30;
pub(crate) const XP_BOUT_WIN: u32 = 12;
pub(crate) const XP_BOUT_LOSS: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mastery {
    pub level: u32,
    pub progress: f32,
    pub to_next: Option<u32>,
}

pub(crate) fn xp_for(level: u32) -> u32 {
    let level = level.clamp(1, MAX_LEVEL);
    20 * level * (level - 1)
}

pub(crate) fn mastery(xp: u32) -> Mastery {
    let level = (1..=MAX_LEVEL)
        .rev()
        .find(|&l| xp >= xp_for(l))
        .unwrap_or(1);
    if level == MAX_LEVEL {
        return Mastery {
            level,
            progress: 1.0,
            to_next: None,
        };
    }
    let (floor, next) = (xp_for(level), xp_for(level + 1));
    Mastery {
        level,
        progress: (xp - floor) as f32 / (next - floor) as f32,
        to_next: Some(next - xp),
    }
}
