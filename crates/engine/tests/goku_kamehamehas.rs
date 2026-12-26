use crate::support;
use support::goku::{play, Kit};
use ume_engine::input::k;

const BEAM: [f32; 4] = [0.0, -36.0, 512.0, 56.0];
const KIT: Kit = Kit {
    scripts: &[
        include_str!("../../../assets/chars/scripts/goku_ssj4_instant_kamehameha.cns"),
        include_str!("../../../assets/chars/scripts/goku_ssj4_super_kamehameha.cns"),
        include_str!("../../../assets/chars/scripts/goku_ssj4_beam_kinds.cns"),
        include_str!("../../../assets/chars/scripts/goku_ssj4_beam_muzzle.cns"),
        include_str!("../../../assets/chars/scripts/goku_ssj4_beam_stream.cns"),
    ],
    commands: &[("instant_kamehameha", "/a+b"), ("super_kamehameha", "/b+c")],
    anims: &[1405, 1430, 1431, 1480, 1482, 1486, 1490, 1492, 1496, 9999],
    strikes: &[(1482, BEAM), (1492, BEAM)],
};
const INSTANT: u32 = k::A | k::B;
const CHARGED: u32 = k::B | k::C;

#[test]
fn the_instant_kamehameha_appears_beside_the_foe_and_fires_at_once() {
    for at in [(400.0, 0.0), (-1800.0, 0.0), (600.0, -128.0)] {
        let mut m = KIT.fight(at, 1000.0);
        let damage = play(&mut m, INSTANT, 3, 32);
        let gap = (m.fighters[0].pos.x - at.0).abs();
        assert!(gap < 160.0, "he is {gap} away from the foe at {at:?}");
        assert!(damage > 0.0, "no beam at {at:?} half a second later");
    }
}

#[test]
fn the_super_kamehameha_grows_with_the_charge() {
    let damage = |hold| play(&mut KIT.fight((400.0, 0.0), 3000.0), CHARGED, hold, 160);
    let (tap, half, full) = (damage(24), damage(90), damage(200));
    assert!(
        tap > 0.0 && half > tap * 1.8 && full > half * 2.0,
        "{tap}, {half}, {full}"
    );
    let instant = play(&mut KIT.fight((400.0, 0.0), 3000.0), INSTANT, 3, 160);
    assert!(
        full > instant * 5.0,
        "the charged one is the strong one: {instant} against {full}"
    );
}

#[test]
fn he_floats_to_the_height_of_the_foe_while_he_charges() {
    let mut m = KIT.fight((600.0, -128.0), 3000.0);
    play(&mut m, CHARGED, 90, 0);
    assert!(
        (m.fighters[0].pos.y + 128.0).abs() < 12.0,
        "he is at {}",
        m.fighters[0].pos.y
    );
    assert!(play(&mut m, 0, 0, 60) > 0.0);
}

#[test]
fn a_kamehameha_needs_a_bar_of_ki() {
    for (bits, state) in [(INSTANT, 1700), (CHARGED, 1800)] {
        let mut m = KIT.fight((400.0, 0.0), 900.0);
        play(&mut m, bits, 4, 0);
        assert_ne!(m.fighters[0].state_no, state);
    }
}
