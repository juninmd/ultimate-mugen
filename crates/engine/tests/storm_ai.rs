use crate::storm_form::{storm_events, storm_match, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::InputSource;
use ume_engine::matchs::OrdealEvent;

#[test]
fn a_cpu_ally_dodges_at_least_half_of_the_storm() {
    let struck = |think: bool| {
        let (mut hits, mut thrown) = (0, 0);
        for seed in 1..=6 {
            let mut m = storm_match();
            let mut ai = Ai::new(6, seed);
            for _ in 0..6000 {
                let bits = if think { ai.poll(&m, HERO) } else { 0 };
                m.tick(&[bits, 0]);
                for event in storm_events(&mut m) {
                    hits += usize::from(matches!(event, OrdealEvent::Struck { .. }));
                    thrown += usize::from(matches!(event, OrdealEvent::Loosed { .. }));
                }
            }
        }
        hits as f32 / thrown as f32
    };
    let (still, awake) = (struck(false), struck(true));
    assert!(
        awake * 2.0 <= still,
        "standing still: {still}, thinking: {awake}"
    );
}

#[test]
fn the_cpu_villain_lowers_his_guard_while_he_commands_the_ordeal() {
    let mut m = storm_match();
    let mut ai = Ai::new(8, 3);
    let mut open = 0;
    for _ in 0..3000 {
        let bits = ai.poll(&m, VILLAIN);
        if m.round_state == 2 && m.ordeal.as_ref().unwrap().rages() {
            assert_eq!(bits, 0, "he only watches the ordeal");
            open += 1;
        }
        m.tick(&[0, bits]);
        m.fighters[HERO].life = m.fighters[HERO].life_max;
    }
    assert!(open > 600, "openings are too short: {open} ticks");
}

#[test]
fn a_cpu_ally_fights_with_plain_strikes_that_do_hurt() {
    let mut m = storm_match();
    let mut ai = Ai::new(8, 5);
    let full = m.fighters[VILLAIN].life;
    let mut wasted = 0;
    for _ in 0..3000 {
        let bits = ai.poll(&m, HERO);
        m.tick(&[bits, 0]);
        wasted += storm_events(&mut m)
            .iter()
            .filter(|e| matches!(e, OrdealEvent::Immune { .. }))
            .count();
        m.fighters[HERO].life = m.fighters[HERO].life_max;
    }
    let left = m.fighters[VILLAIN].life / full;
    let landed = ((1.0 - left) / 0.04) as usize;
    assert!(
        landed >= 8 && wasted * 2 < landed,
        "landed {landed}, refused {wasted}"
    );
}
