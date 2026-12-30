use super::*;
use crate::chardef::{AnimFrame, Blend, Sprite, StateDef};
use std::collections::HashMap;

fn states(text: &str) -> HashMap<i32, StateDef> {
    let mut m = HashMap::new();
    crate::cns::parse_states(text, &mut m, true);
    m
}

fn def_with(states_text: &str, anims: &[i32]) -> CharDef {
    let mut def = CharDef::empty("test");
    def.source = crate::chardef::Source::Mugen;
    def.states = states(states_text);
    for &id in anims {
        let frame = AnimFrame {
            group: 0,
            index: id,
            x: 0.0,
            y: 0.0,
            time: 4,
            flip_h: false,
            flip_v: false,
            blend: Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1: vec![],
            clsn2: vec![],
            interp: None,
        };
        def.anims.insert(
            id,
            Animation {
                id,
                frames: vec![frame],
                loop_start: 0,
                total_time: 4,
            },
        );
        def.sprites.insert(
            (0, id),
            Sprite {
                image: None,
                width: 40.0,
                height: 40.0,
                axis_x: 20.0,
                axis_y: 40.0,
                scale: 1.0,
            },
        );
    }
    def
}

fn mv(command: &str, state: i32) -> MoveInfo {
    MoveInfo {
        name: command.into(),
        input: "x".into(),
        command: command.into(),
        cost: 0.0,
        drain: false,
        forms: u32::MAX,
        state,
        description: String::new(),
    }
}

#[test]
fn anim_follows_the_command_target_state() {
    let def = def_with("[Statedef -1]\n[State -1, a]\ntype = ChangeState\ntrigger1 = command = \"QCF_x\"\nvalue = 210\n\n[Statedef 210]\ntype = S\nanim = 1230\n", &[1230]);
    assert_eq!(anim_id(&def, &mv("QCF_x", -1)), Some(1230));
}

#[test]
fn multiple_targets_pick_the_first_resolvable_state() {
    let def = def_with(
        "[Statedef -1]\n[State -1, stand]\ntype = ChangeState\ntrigger1 = command = \"SPECIAL\"\nvalue = 1000\n[State -1, air]\ntype = ChangeState\ntrigger1 = command = \"SPECIAL\"\ntrigger1 = statetype = A\nvalue = 1100\n\n[Statedef 1000]\ntype = S\n[State 1000, jump]\ntype = ChangeState\ntrigger1 = Time = 0\nvalue = 1001\n\n[Statedef 1001]\ntype = S\nanim = 2000\n\n[Statedef 1100]\ntype = A\nanim = 2100\n",
        &[2000, 2100],
    );
    assert_eq!(anim_id(&def, &mv("SPECIAL", -1)), Some(2000));
}

#[test]
fn a_later_change_anim_beats_the_shared_header_pose() {
    let def = def_with(
        "[Statedef -1]\n[State -1, beam]\ntype = ChangeState\ntrigger1 = command = \"SPECIAL\"\nvalue = 1700\n\n[Statedef 1600]\ntype = S\nanim = 1405\n\n[Statedef 1700]\ntype = S\nanim = 1405\n[State 1700, charge]\ntype = ChangeAnim\ntrigger1 = Time = 0\nvalue = 1405\n[State 1700, fire]\ntype = ChangeAnim\ntrigger1 = Time = 10\nvalue = 1701\n",
        &[1405, 1701],
    );
    assert_eq!(anim_id(&def, &mv("SPECIAL", -1)), Some(1701));
}

#[test]
fn a_helper_beam_wins_over_a_shared_header_pose() {
    let def = def_with(
        "[Statedef -1]\n[State -1, kame]\ntype = ChangeState\ntrigger1 = command = \"SPECIAL\"\nvalue = 1800\n\n[Statedef 1790]\ntype = S\nanim = 1405\n\n[Statedef 1800]\ntype = S\nanim = 1405\n[State 1800, beam]\ntype = Helper\ntrigger1 = Time = 0\nname = \"Super Kamehameha\"\nstateno = 1850\n\n[Statedef 1850]\ntype = S\nanim = 9999\n[State 1850, stream]\ntype = ChangeAnim\ntrigger1 = Time = 0\nvalue = 1482 + 10 * var(20)\n",
        &[1405, 1482],
    );
    assert_eq!(anim_id(&def, &mv("SPECIAL", -1)), Some(1482));
}

#[test]
fn a_projectile_animation_is_used_when_the_body_has_no_pose() {
    let def = def_with(
        "[Statedef -1]\n[State -1, fireball]\ntype = ChangeState\ntrigger1 = command = \"FIRE\"\nvalue = 1000\n\n[Statedef 1000]\ntype = S\nanim = 1000\n[State 1000, shot]\ntype = Projectile\ntrigger1 = Time = 0\nprojanim = 1050\n",
        &[1000, 1050],
    );
    assert_eq!(anim_id(&def, &mv("FIRE", -1)), Some(1000));
    let mut def2 = def;
    def2.anims.remove(&1000);
    def2.sprites.remove(&(0, 1000));
    assert_eq!(anim_id(&def2, &mv("FIRE", -1)), Some(1050));
}

#[test]
fn missing_sprites_skip_to_a_visible_animation_and_frames() {
    let mut def = def_with(
        "[Statedef -1]\n[State -1, hit]\ntype = ChangeState\ntrigger1 = command = \"PUNCH\"\nvalue = 200\n\n[Statedef 200]\ntype = S\nanim = 9999\n[State 200, real]\ntype = ChangeAnim\ntrigger1 = Time = 0\nvalue = 200\n",
        &[200],
    );
    let mut frame = def.anims[&200].frames[0].clone();
    frame.group = 9;
    def.anims.get_mut(&200).unwrap().frames.insert(0, frame);
    let anim = preview_anim(&def, &mv("PUNCH", -1)).unwrap();
    assert_eq!(anim.id, 200);
    assert_eq!(anim.frames.len(), 1);
    assert_eq!(anim.frames[0].group, 0);
}

#[test]
fn anim_falls_back_to_the_first_change_anim() {
    let def = def_with("[Statedef 300]\ntype = S\n[State 300, a]\ntype = ChangeAnim\ntrigger1 = Time = 0\nvalue = 3100\n", &[3100]);
    assert_eq!(anim_id(&def, &mv("x", 300)), Some(3100));
}

#[test]
fn an_unresolved_command_has_no_preview() {
    let def = def_with("[Statedef -1]\n[State -1, other]\ntype = ChangeState\ntrigger1 = command = \"OTHER\"\nvalue = 100\n\n[Statedef 100]\ntype = S\nanim = 100\n", &[100]);
    assert_eq!(anim_id(&def, &mv("MISSING", -1)), None);
}

#[test]
fn frames_loop_by_their_tick_durations() {
    let mk = |time| AnimFrame {
        group: 0,
        index: 0,
        x: 0.0,
        y: 0.0,
        time,
        flip_h: false,
        flip_v: false,
        blend: Blend::None,
        alpha: None,
        xscale: 1.0,
        yscale: 1.0,
        angle: 0.0,
        clsn1: vec![],
        clsn2: vec![],
        interp: None,
    };
    let a = Animation {
        id: 1,
        frames: vec![mk(2), mk(3), mk(-1)],
        loop_start: 0,
        total_time: -1,
    };
    let seq: Vec<usize> = (0..6).map(|t| frame_at(&a, t)).collect();
    assert_eq!(seq, vec![0, 0, 1, 1, 1, 2]);
    assert_eq!(frame_at(&a, 2 + 3 + 24), 0);
}
