use crate::support;
use support::goku::{play, Kit, HALF};
use ume_engine::input::k;

const HANDS: [f32; 4] = [0.0, -60.0, 60.0, 0.0];
const KIT: Kit = Kit {
    scripts: &[
        include_str!("../../../assets/chars/scripts/goku_ssj4_giant_swing.cns"),
        include_str!("../../../assets/chars/scripts/goku_ssj4_flight.cns"),
    ],
    commands: &[
        ("giant_swing", "y"),
        ("flight", "/$D,y"),
        ("holdfwd", "/$F"),
        ("holdback", "/$B"),
        ("holdup", "/$U"),
        ("holddown", "/$D"),
    ],
    anims: &[3700, 3701, 3800, 3801, 3802],
    strikes: &[(3800, HANDS), (3802, [0.0, -90.0, 110.0, 10.0])],
};

#[test]
fn the_giant_swing_grabs_a_guarding_foe_whirls_it_and_lets_it_go() {
    let mut m = KIT.fight((70.0, 0.0), 0.0);
    let (mut held, mut sides, mut far) = (0, vec![], 0.0f32);
    for tick in 0..260 {
        m.tick(&[
            if tick < 2 { k::Y } else { 0 },
            if tick < 12 { k::R } else { 0 },
        ]);
        held += usize::from(m.fighters[1].state_no == 3850);
        if m.fighters[0].state_no == 3801 {
            sides.push(m.fighters[1].pos.x > m.fighters[0].pos.x);
        }
        far = far.max(m.fighters[1].pos.x);
    }
    assert!(held > 40, "held for {held} ticks");
    assert!(
        sides.windows(2).filter(|w| w[0] != w[1]).count() >= 3,
        "the foe goes round him"
    );
    assert!(far > 250.0, "thrown to {far}");
    assert!(
        m.fighters[1].state_no < 3800,
        "the foe is stuck in state {}",
        m.fighters[1].state_no
    );
    assert!(
        m.fighters[0].ctrl,
        "he is stuck in state {}",
        m.fighters[0].state_no
    );
}

#[test]
fn a_boss_is_too_heavy_to_lift_but_takes_the_blow() {
    let mut m = KIT.fight((70.0, 0.0), 0.0);
    assert!(m.enable_boss());
    let at = m.fighters[0].pos.x;
    let ground = m.fighters[0].pos.y;
    let boss = &mut m.fighters[1];
    (boss.pos.x, boss.pos.y, boss.ground_level, boss.ai_level) = (at + 70.0, ground, ground, 0);
    m.fighters[0].facing = 1.0;
    let before = m.fighters[1].life;
    let mut grabbed = false;
    for tick in 0..60 {
        m.tick(&[if tick < 2 { k::Y } else { 0 }, 0]);
        grabbed |= m.fighters[1].state_no == 3850;
    }
    assert!(!grabbed);
    assert!(
        before - m.fighters[1].life >= 150.0,
        "only {}",
        before - m.fighters[1].life
    );
}

#[test]
fn he_flies_in_every_direction_and_stays_up_until_he_wants_to_land() {
    for (bits, x, y) in [
        (k::U, 0.0, -1.0),
        (k::R | k::U, 1.0, -1.0),
        (k::L, -1.0, 0.0),
    ] {
        let mut m = KIT.fight((HALF, 0.0), 0.0);
        play(&mut m, k::D | k::Y, 2, 20);
        assert_eq!(m.fighters[0].state_no, 3700);
        let from = m.fighters[0].pos;
        play(&mut m, bits, 30, 0);
        let to = m.fighters[0].pos;
        let went = |by: f32, sign: f32| {
            if sign == 0.0 {
                by.abs() < 20.0
            } else {
                by * sign > 60.0
            }
        };
        assert!(
            went(to.x - from.x, x) && went(to.y - from.y, y),
            "{bits}: {from:?} to {to:?}"
        );
        play(&mut m, 0, 0, 200);
        assert_eq!(m.fighters[0].state_no, 3700, "he does not fall by himself");
        play(&mut m, k::D | k::Y, 2, 0);
        play(&mut m, 0, 0, 90);
        let f = &m.fighters[0];
        assert!(
            f.pos.y >= f.ground_level && f.ctrl && f.state_no != 3700,
            "{} at {}",
            f.state_no,
            f.pos.y
        );
    }
}

#[test]
fn a_blow_ends_the_flight() {
    let mut m = KIT.fight((HALF, 0.0), 0.0);
    play(&mut m, k::D | k::Y, 2, 20);
    play(&mut m, k::U, 20, 0);
    support::enter(&mut m, 0, 5050);
    play(&mut m, 0, 0, 200);
    assert_ne!(m.fighters[0].state_no, 3700);
}
