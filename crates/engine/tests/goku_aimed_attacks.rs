use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;

const LIFE: f32 = 100_000.0;
const HALF: f32 = 554.0 * 5.0;
const SPOTS: [(f32, f32); 5] = [
    (300.0, 0.0),
    (-300.0, 0.0),
    (300.0, -102.0),
    (-300.0, -200.0),
    (20.0, -200.0),
];
const THROWER: &str = "
[Statedef 410]
type = S

[State 410, End]
type = DestroySelf
trigger1 = Time = 1

[Statedef -2]

[State -2, Body Size]
type = Helper
trigger1 = !IsHelper && NumHelper(999999) = 0
id = 999999
stateno = 999999
pos = 0,0
postype = p1

[State -2, Body Size For The Helpers]
type = VarSet
trigger1 = IsHelper(999999)
fvar(16) = 1
";
const SCRIPTS: [&str; 3] = [
    include_str!("../../../assets/chars/scripts/goku_ssj4_ki_blast.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_ki_barrage.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_aimed_kick.cns"),
];
const SHOTS: [i32; 3] = [405, 625, 3410];

fn goku() -> Arc<CharDef> {
    let throws: String = SHOTS
        .iter()
        .map(|shot| format!("[Statedef {0}]\ntype = S\nphysics = N\nanim = 0\nctrl = 0\n\n[State {0}, Throw]\ntype = Helper\ntrigger1 = Time = 0\nid = {shot}\nstateno = {shot}\npos = 40,-30\npostype = p1\n\n", 9000 + shot))
        .collect();
    let mut def = mugen_char(
        "goku",
        &format!("{throws}{THROWER}\n{}", SCRIPTS.join("\n")),
    );
    let d = Arc::get_mut(&mut def).unwrap();
    let shot = [-12.0, -12.0, 12.0, 12.0];
    let foot = [-16.0, -34.0, 28.0, 8.0];
    for (id, attack) in [(405, shot), (3301, foot)] {
        d.anims
            .insert(id, anim(id, vec![frame(-1, vec![attack], vec![HURT])]));
    }
    d.anims
        .insert(3302, anim(3302, vec![frame(-1, vec![], vec![HURT])]));
    def
}

fn fight(foes: &[(f32, f32)]) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(goku(), 0, 0, 1);
    for _ in foes {
        m.add_player(mugen_char("foe", ""), 1, 0, 1);
    }
    m.enable_power_arena();
    m.arena_half = HALF;
    (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
    m.start_round();
    let idle = vec![0; foes.len() + 1];
    while m.round_state != 2 {
        m.tick(&idle);
    }
    (m.fighters[0].pos.x, m.fighters[0].facing) = (0.0, 1.0);
    for (i, at) in foes.iter().enumerate() {
        let foe = &mut m.fighters[i + 1];
        (foe.pos.x, foe.pos.y, foe.ground_level) = (at.0, at.1, at.1);
        (foe.life, foe.life_max) = (LIFE, LIFE);
    }
    m
}

fn act(m: &mut Match, state: i32, players: usize, ticks: usize) -> f32 {
    let own = m.fighters[0].def.clone();
    m.change_state(0, state, own);
    for _ in 0..ticks {
        m.tick(&vec![0; players]);
    }
    LIFE - m.fighters[1].life
}

#[test]
fn every_ki_shot_reaches_the_foe_wherever_it_stands() {
    for shot in SHOTS {
        for at in SPOTS {
            let damage = act(&mut fight(&[at]), 9000 + shot, 2, 90);
            assert!(damage > 0.0, "shot {shot} missed the foe at {at:?}");
        }
    }
}

#[test]
fn a_ki_shot_goes_for_the_nearest_living_foe_first() {
    for shot in SHOTS {
        let mut m = fight(&[(-200.0, 0.0), (900.0, 0.0), (-120.0, 0.0)]);
        m.fighters[3].alive = false;
        assert_eq!(m.nearest_foe(0), Some(1));
        act(&mut m, 9000 + shot, 4, 60);
        assert!(
            m.fighters[1].life < LIFE,
            "shot {shot} ignored the near foe behind"
        );
        assert_eq!(m.fighters[2].life, LIFE, "shot {shot} went for the far foe");
        assert_eq!(
            m.fighters[3].life, LIFE,
            "shot {shot} went for a fallen foe"
        );
    }
}

#[test]
fn the_air_kick_dives_at_the_foe_and_bounces_back_free_to_dive_again() {
    for at in SPOTS {
        let mut m = fight(&[at]);
        m.fighters[0].pos.y = -90.0;
        let damage = act(&mut m, 610, 2, 16);
        assert!(damage > 0.0, "the kick missed the foe at {at:?}");
        for _ in 0..45 {
            if m.fighters[0].ctrl {
                break;
            }
            m.tick(&[0, 0]);
        }
        let f = &m.fighters[0];
        assert!(
            f.ctrl && f.pos.y < 0.0,
            "he is free in the air after it, state {} at {}",
            f.state_no,
            f.pos.y
        );
    }
}
