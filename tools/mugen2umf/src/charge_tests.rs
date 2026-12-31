use crate::additions_tests::layered;
use crate::bundle::{self, Loaded};
use serde_json::json;
use std::sync::Arc;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_native::exact::MugenFile;

const LOCKED_ROUTE: &str = "\n[State -1, Power Charge]\ntype = ChangeState\ntriggerall = power < 0\nvalue = 9500\ntriggerall = command = \"start\"\ntrigger1 = ctrl\n";
const HOLD_COMMAND: &str = "[Command]\nname = \"holdstart\"\ncommand = /s\ntime = 1\n\n";
const OWN_CHARGE: &str = "[Statedef 9500]\ntype = S\nmovetype = I\nphysics = S\nctrl = 0\nanim = 195\nvelset = 0, 0\n\n[State 9500, gain]\ntype = PowerAdd\ntrigger1 = 1\nvalue = 10\n\n[State 9500, end]\ntype = ChangeState\ntrigger1 = command != \"holdstart\" || power = powermax\nvalue = 0\nctrl = 1\n";

fn fight(loaded: &Loaded) -> Match {
    let def = Arc::new(bundle::compile(loaded, 1, false).unwrap());
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def, 1, 0, 2);
    m.start_round();
    while m.round_state != 2 || !m.fighters[0].ctrl {
        m.tick(&[0, 0]);
    }
    m.fighters[0].power = 0.0;
    m
}

fn hold(m: &mut Match, bits: u32, ticks: usize) -> i32 {
    for _ in 0..ticks {
        m.tick(&[bits, 0]);
    }
    m.fighters[0].state_no
}

#[test]
fn the_charge_button_charges_at_once_and_the_taunt_has_its_own() {
    let (_folder, loaded) = layered("charge", json!({})).unwrap();
    let mut m = fight(&loaded);
    assert_eq!(hold(&mut m, k::TAUNT, 1), 195, "the author's taunt");
    let mut m = fight(&loaded);
    let charge = m.fighters[0].def.charge_state;
    assert_eq!(hold(&mut m, k::S, 3), charge, "no taunt before the charge");
    assert!(
        ![195, 196].contains(&m.fighters[0].anim_no),
        "charging never borrows the taunt"
    );
    assert_eq!(hold(&mut m, k::S, 57), charge);
    assert!(m.fighters[0].power > 500.0, "{}", m.fighters[0].power);
    hold(&mut m, 0, 20);
    assert!(m.fighters[0].ctrl);
}

#[test]
fn a_charge_the_author_locked_works_again_and_speeds_up() {
    let (_folder, mut loaded) = layered("locked-charge", json!({})).unwrap();
    let spec = loaded.fighter.mugen.as_mut().unwrap();
    let cmd = spec
        .cmd
        .text
        .replace("command = \"start\"", "command = \"nothing\"");
    spec.cmd.text = format!("{HOLD_COMMAND}{cmd}{LOCKED_ROUTE}");
    spec.st.push(MugenFile {
        name: "charge.st".into(),
        text: OWN_CHARGE.into(),
    });
    let mut m = fight(&loaded);
    assert_eq!(
        hold(&mut m, k::S, 60),
        9500,
        "the author's own state, with its own look"
    );
    assert!(m.fighters[0].power > 700.0, "{}", m.fighters[0].power);
    assert_eq!(hold(&mut m, 0, 3), 0);
}

#[test]
fn the_comparison_with_the_original_never_sees_the_charge() {
    let (_folder, loaded) = layered("charge-base", json!({})).unwrap();
    let base = bundle::compile_base(&loaded, 1, false).unwrap();
    assert!(base.commands.iter().all(|c| c.name != "charge_cmd"));
}
