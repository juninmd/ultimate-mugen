use crate::support;
use support::goku::{Kit, LIFE};
use support::mugen_char;
use ume_engine::input::k;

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
const ANSWER: &str = "
[Statedef 3501]
type = S
movetype = A
physics = S
anim = 200

[State 3501, Answer]
type = HitDef
trigger1 = Time = 1
attr = S, NA
damage = 100
hitflag = MAF

[State 3501, End]
type = ChangeState
trigger1 = Time > 10
value = 0
ctrl = 1
";
const KIT: Kit = Kit {
    scripts: &[
        include_str!("../../../assets/chars/scripts/goku_ui_instinct.cns"),
        ANSWER,
    ],
    commands: &[
        ("holdfwd", "/$F"),
        ("holdback", "/$B"),
        ("holdup", "/$U"),
        ("holddown", "/$D"),
    ],
    anims: &[200, 3500, 4300, 4301, 9999],
    strikes: &[(200, [0.0, -60.0, 90.0, -30.0])],
};

struct Beating {
    landed: usize,
    answered: bool,
}

fn beaten(form: i32, held: u32, blows: usize) -> Beating {
    let mut m = KIT.against(mugen_char("foe", PUNCH), (45.0, 0.0), 0.0);
    m.fighters[0].form = form as _;
    let (mut landed, mut answered) = (0, false);
    for _ in 0..blows {
        for f in &mut m.fighters[..2] {
            (f.pos.x, f.pos.y, f.life) = (0.0, 0.0, LIFE);
        }
        m.fighters[1].pos.x = 45.0;
        support::enter(&mut m, 0, 0);
        m.fighters[0].ctrl = true;
        for _ in 0..3 {
            m.tick(&[held, 0]);
        }
        let before = m.fighters[0].life;
        support::enter(&mut m, 1, 200);
        for _ in 0..20 {
            m.tick(&[held, 0]);
            answered |= m.fighters[0].state_no == 3501;
        }
        landed += usize::from(m.fighters[0].life < before);
    }
    Beating { landed, answered }
}

#[test]
fn standing_still_the_instinct_slips_out_of_every_blow() {
    let still = beaten(0, 0, 5);
    assert_eq!((still.landed, still.answered), (0, false));
}

#[test]
fn whoever_holds_a_direction_gives_the_instinct_up() {
    assert!(beaten(0, k::D, 3).landed > 0);
    assert!(beaten(0, k::R, 3).landed > 0);
}

#[test]
fn a_long_beating_leaves_an_opening() {
    assert!((1..12).contains(&beaten(0, 0, 14).landed));
}

#[test]
fn the_true_instinct_lasts_longer_and_strikes_back() {
    let (plain, perfect) = (beaten(0, 0, 9), beaten(1, 0, 9));
    assert!(perfect.answered);
    assert!(
        perfect.landed < plain.landed,
        "{} against {}",
        perfect.landed,
        plain.landed
    );
}
