pub(crate) const BOSS_INTRO: u8 = 24;

pub(crate) fn is(kind: u8) -> bool {
    kind == BOSS_INTRO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_intro_kind_is_distinct() {
        assert_eq!(BOSS_INTRO, 24);
        assert!(is(BOSS_INTRO));
        for kind in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 21, 22, 23] {
            assert!(!is(kind));
        }
    }
}
