use super::progress::{streak_bonus, STREAK_CAP};
use super::{Bout, Record};

fn win(fighter: &str) -> Bout {
    Bout {
        won: true,
        fighter: fighter.into(),
        best_combo: 2,
        life_pct: 30,
        seconds: 80,
        ..Bout::default()
    }
}

#[test]
fn a_win_streak_adds_xp_up_to_a_cap() {
    assert_eq!(streak_bonus(true, 1), 0);
    assert_eq!(streak_bonus(true, 2), 3);
    assert_eq!(streak_bonus(true, 4), 9);
    assert_eq!(streak_bonus(true, 50), STREAK_CAP);
    assert_eq!(streak_bonus(false, 5), 0);
    let mut r = Record::default();
    let plain = |r: &mut Record| r.apply_bout(&win("umf:kaito"), "umf:garan", "d", 7, &[]);
    let first = plain(&mut r);
    assert_eq!((first.streak, first.streak_bonus), (0, 0));
    let second = plain(&mut r);
    assert_eq!((second.streak, second.streak_bonus), (2, 3));
}
