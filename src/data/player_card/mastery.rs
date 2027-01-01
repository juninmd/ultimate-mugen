use crate::i18n::tr3;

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

pub(crate) fn title(level: u32) -> &'static str {
    match level {
        0..=3 => tr3("Novato", "Rookie", "Novato"),
        4..=6 => tr3("Brigão", "Brawler", "Peleador"),
        7..=9 => tr3("Guerreiro", "Warrior", "Guerrero"),
        10..=12 => tr3("Veterano", "Veteran", "Veterano"),
        13..=15 => tr3("Elite", "Elite", "Élite"),
        16..=19 => tr3("Mestre", "Master", "Maestro"),
        20..=24 => tr3("Grão-mestre", "Grandmaster", "Gran maestro"),
        25..=29 => tr3("Lenda", "Legend", "Leyenda"),
        _ => tr3("Mítico", "Mythic", "Mítico"),
    }
}

pub(crate) fn title_rank(level: u32) -> usize {
    match level {
        0..=3 => 0,
        4..=6 => 1,
        7..=9 => 2,
        10..=12 => 3,
        13..=15 => 4,
        16..=19 => 5,
        20..=24 => 6,
        25..=29 => 7,
        _ => 8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mastery_level_and_progress_follow_xp_curve() {
        let m = mastery(0);
        assert_eq!(m.level, 1);
        assert_eq!(m.to_next, Some(xp_for(2)));
        let m2 = mastery(xp_for(5) + 10);
        assert_eq!(m2.level, 5);
        assert!(m2.progress >= 0.0 && m2.progress < 1.0);
        let max = mastery(u32::MAX);
        assert_eq!(max.level, MAX_LEVEL);
        assert_eq!(max.to_next, None);
        assert_eq!(max.progress, 1.0);
    }

    #[test]
    fn title_changes_at_rank_thresholds() {
        assert_eq!(title_rank(1), 0);
        assert_eq!(title_rank(3), 0);
        assert_eq!(title_rank(4), 1);
        assert_eq!(title_rank(10), 3);
        assert_eq!(title_rank(16), 5);
        assert_eq!(title_rank(30), 8);
        assert_ne!(title(1), title(4));
        assert_ne!(title(16), title(25));
        assert_eq!(title(30), title(99));
    }

    #[test]
    fn title_rank_is_monotonic() {
        let mut prev = 0;
        for lvl in 1..=MAX_LEVEL {
            let r = title_rank(lvl);
            assert!(r >= prev);
            prev = r;
        }
    }
}
