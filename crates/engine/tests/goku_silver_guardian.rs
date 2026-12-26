use crate::support;
use support::goku::{play, Kit, LIFE};
use support::mugen_char;
use ume_engine::input::k;
use ume_engine::matchs::Match;

const PUNCH: &str = "
[Statedef 200]
type = S
movetype = A
physics = S
velset = 0,0
anim = 200

[State 200, Punch]
type = HitDef
trigger1 = Time = 1
attr = S, NA
damage = 100
hitflag = MAF
guardflag = MA

[State 200, End]
type = ChangeState
trigger1 = Time > 20
value = 0
ctrl = 1
";
const KIT: Kit = Kit {
    scripts: &[
        include_str!("../../../assets/chars/scripts/goku_ssj4_silver_guardian.cns"),
        PUNCH,
    ],
    commands: &[("silver_guardian", "/a+c")],
    anims: &[200, 560, 3110, 3900, 3910, 9999],
    strikes: &[
        (200, [0.0, -60.0, 60.0, -30.0]),
        (3110, [-400.0, -400.0, 400.0, 400.0]),
    ],
};
const GUARDIAN: u32 = k::A | k::C;

fn called(at: f32) -> Match {
    let mut m = KIT.against(mugen_char("foe", PUNCH), (at, 0.0), 3000.0);
    m.fighters[0].form = 2;
    play(&mut m, GUARDIAN, 3, 90);
    m
}

fn guardians(m: &Match) -> usize {
    m.fighters
        .iter()
        .filter(|f| f.is_helper && f.helper_id == 3950)
        .count()
}

#[test]
fn only_the_super_saiyan_five_calls_the_guardian() {
    for form in [0, 1] {
        let mut m = KIT.fight((300.0, 0.0), 3000.0);
        m.fighters[0].form = form;
        play(&mut m, GUARDIAN, 3, 60);
        assert_eq!(guardians(&m), 0, "form {form}");
    }
    let m = called(300.0);
    assert_eq!((guardians(&m), m.fighters[0].power < 1700.0), (1, true));
}

#[test]
fn the_guardian_repeats_his_blows_with_a_longer_reach() {
    let far = 90.0;
    let mut alone = KIT.fight((far, 0.0), 0.0);
    support::enter(&mut alone, 0, 200);
    assert_eq!(
        play(&mut alone, 0, 0, 20),
        0.0,
        "his own fist does not get there"
    );
    let mut m = called(far);
    let at = m.fighters[0].pos.x;
    (m.fighters[1].pos.x, m.fighters[1].life) = (at + far, LIFE);
    support::enter(&mut m, 0, 200);
    assert!(play(&mut m, 0, 0, 20) > 0.0);
}

#[test]
fn the_guardian_takes_most_of_a_blow_and_he_does_not_flinch() {
    let hit = |mut m: Match| {
        let at = m.fighters[0].pos.x;
        m.fighters[1].pos.x = at + 45.0;
        support::enter(&mut m, 1, 200);
        let before = m.fighters[0].life;
        let mut flinched = false;
        for _ in 0..20 {
            m.tick(&[0, 0]);
            flinched |= m.fighters[0].move_type == 'H';
        }
        (before - m.fighters[0].life, flinched)
    };
    let (bare, down) = hit(KIT.against(mugen_char("foe", PUNCH), (300.0, 0.0), 0.0));
    let (guarded, moved) = hit(called(300.0));
    assert!(down && !moved);
    assert!(
        guarded > 0.0 && guarded < bare * 0.5,
        "{guarded} against {bare}"
    );
}

#[test]
fn the_guardian_leaves_after_ten_seconds_or_with_a_hammer_blow() {
    let mut m = called(300.0);
    play(&mut m, 0, 0, 480);
    assert_eq!(guardians(&m), 1);
    play(&mut m, 0, 0, 120);
    assert_eq!(guardians(&m), 0);
    let mut m = called(900.0);
    let before = m.fighters[1].life;
    play(&mut m, GUARDIAN, 3, 80);
    assert!(
        before - m.fighters[1].life >= 1000.0,
        "it leaps at a far foe"
    );
    assert_eq!(guardians(&m), 0);
}
