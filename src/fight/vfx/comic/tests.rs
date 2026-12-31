use super::*;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};

fn bout() -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    for side in 0..2 {
        m.add_player(Arc::new(CharDef::empty("akio")), side, 0, side as i32 + 1);
    }
    m.round_state = 2;
    m
}

fn hit(damage: f32, guarded: bool) -> Event {
    Event::Hit {
        attacker_side: 0,
        defender_side: 1,
        damage,
        guarded,
        heavy: false,
        attacker: 0,
        defender: 1,
    }
}

fn page() -> Vfx {
    let mut v = Vfx::new();
    v.comic.on = true;
    v
}

const KO: Event = Event::Ko {
    loser_side: 1,
    silent: true,
    slow: true,
};

#[test]
fn only_a_hard_hit_that_lands_makes_a_sound_in_letters() {
    let m = bout();
    let written = |ev: Event| {
        let mut v = page();
        v.event(&ev, &m);
        v.comic.words.len()
    };
    assert_eq!(written(hit(HARD_HIT, false)), 1);
    assert_eq!(written(hit(HARD_HIT - 1.0, false)), 0);
    assert_eq!(written(hit(HARD_HIT, true)), 0);
}

#[test]
fn a_long_combo_never_covers_the_fight_in_words() {
    let m = bout();
    let mut v = page();
    let mut written = 0;
    for tick in 0..120 {
        let before = v.comic.spoken;
        v.event(&hit(140.0, false), &m);
        written += v.comic.spoken - before;
        assert!(v.comic.words.len() <= MOST_WORDS, "tick {tick}");
        v.update(1.0 / 60.0);
    }
    assert!((3..=5).contains(&written), "{written} words in two seconds");
}

#[test]
fn other_modes_keep_their_own_look() {
    let m = bout();
    let mut v = Vfx::new();
    v.event(&hit(200.0, false), &m);
    v.event(&KO, &m);
    assert!(v.comic.words.is_empty() && v.inked(1.0).is_none());
    assert!(v.invert_t > 0.0 || v.flash > 0.0);
}

#[test]
fn the_deciding_blow_is_drawn_in_ink_instead_of_a_white_flash() {
    let m = bout();
    let mut v = page();
    v.event(&KO, &m);
    assert!(v.inked(1.0).is_some());
    assert!(v.inked(0.0).is_none(), "effects turned off");
    assert_eq!((v.flash, v.invert_t), (0.0, 0.0));
    for _ in 0..12 {
        v.update(1.0 / 60.0);
    }
    assert!(
        v.inked(1.0).is_none(),
        "the fight goes on after two frames of ink"
    );
}
