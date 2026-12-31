use super::*;
use ume_engine::chardef::Sprite;
use ume_engine::cns::parse_states;

const POSE: i32 = 203_920;
const IDLE: (f32, f32) = (50.0, 100.0);

fn drawing(d: &mut CharDef, no: i32, (width, height): (f32, f32), clsn1: Vec<[f32; 4]>) {
    d.sprites.insert(
        (no, 0),
        Sprite {
            width,
            height,
            axis_x: width / 2.0,
            axis_y: height,
            scale: 1.0,
            image: None,
        },
    );
    let mut anim = Animation {
        id: no,
        frames: vec![AnimFrame {
            group: no,
            index: 0,
            x: 0.0,
            y: 0.0,
            time: 5,
            flip_h: false,
            flip_v: false,
            blend: ume_formats::air::Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1,
            clsn2: vec![],
            interp: None,
        }],
        loop_start: 0,
        total_time: 0,
    };
    anim.compute_total();
    d.anims.insert(no, anim);
}

fn fighter(supers: &[(i32, (f32, f32), bool)]) -> CharDef {
    let mut d = CharDef::empty("braced");
    drawing(&mut d, 0, IDLE, vec![]);
    for &(no, size, strikes) in supers {
        drawing(
            &mut d,
            no,
            size,
            if strikes {
                vec![[0.0, -60.0, 60.0, -30.0]]
            } else {
                vec![]
            },
        );
        parse_states(&format!("[Statedef {no}]\ntype = S\nanim = {no}\n[State {no}, flash]\ntype = SuperPause\ntrigger1 = Time = 0\n"), &mut d.states, true);
    }
    d
}

fn chosen(supers: &[(i32, (f32, f32), bool)]) -> Option<i32> {
    let mut d = fighter(supers);
    add_charge_pose(&mut d, POSE).then(|| d.anims[&POSE].frames[0].group)
}

#[test]
fn the_wide_low_stance_wins_over_the_upright_one() {
    assert_eq!(
        chosen(&[(1000, (45.0, 100.0), false), (2000, (90.0, 90.0), false)]),
        Some(2000)
    );
}

#[test]
fn a_strike_or_a_drawing_of_another_size_never_becomes_the_pose() {
    assert_eq!(
        chosen(&[(1000, (90.0, 90.0), true), (2000, (200.0, 220.0), false)]),
        None
    );
}

#[test]
fn the_pose_trembles_without_an_attack_box() {
    let mut d = fighter(&[(1000, (90.0, 90.0), false)]);
    assert!(add_charge_pose(&mut d, POSE));
    let frames = &d.anims[&POSE].frames;
    assert!(
        frames.len() == 2
            && frames[0].x != frames[1].x
            && frames.iter().all(|frame| frame.clsn1.is_empty())
    );
}

#[test]
fn a_fighter_without_a_super_has_no_pose_to_borrow() {
    assert_eq!(chosen(&[]), None);
}
