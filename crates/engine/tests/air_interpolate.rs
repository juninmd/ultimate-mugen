use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::{AnimFrame, Blend, CharDef, Interp};

const CNS: &str = "[Statedef 700]\ntype = S\nmovetype = I\nphysics = N\nanim = 700\nctrl = 0\n";

fn target_frame(base: &AnimFrame) -> AnimFrame {
    let mut target = base.clone();
    target.x = 100.0;
    target.y = -20.0;
    target.xscale = 2.0;
    target.yscale = 0.5;
    target.angle = 90.0;
    target.blend = Blend::Add;
    target.alpha = Some((55, 200));
    target.interp = Some(Interp {
        blend: true,
        offset: true,
        scale: true,
        angle: true,
    });
    target
}

fn with_interp(enabled: bool) -> Arc<CharDef> {
    let mut def = mugen_char("interp", CNS);
    let mut first = frame(10, vec![], vec![HURT]);
    first.alpha = Some((255, 0));
    let mut second = target_frame(&first);
    if !enabled {
        second.interp = None;
    }
    Arc::get_mut(&mut def)
        .unwrap()
        .anims
        .insert(700, anim(700, vec![first, second]));
    def
}

fn at_frame(elem: usize, elem_time: i32, def: Arc<CharDef>) -> ume_engine::fighter::Fighter {
    let mut m = duel(def, mugen_char("idle", ""));
    face_off(&mut m, 200.0);
    enter(&mut m, 0, 700);
    ticks(&mut m, 1);
    let fighter = &mut m.fighters[0];
    fighter.elem = elem;
    fighter.elem_time = elem_time;
    fighter.clone()
}

#[test]
fn sprite_frame_interpolates_midway_through_the_target_frame() {
    let fighter = at_frame(1, 5, with_interp(true));
    let got = fighter.sprite_frame().unwrap();
    assert!((got.x - 50.0).abs() < 0.001);
    assert!((got.y + 10.0).abs() < 0.001);
    assert!((got.xscale - 1.5).abs() < 0.001);
    assert!((got.yscale - 0.75).abs() < 0.001);
    assert!((got.angle - 45.0).abs() < 0.001);
    assert_eq!(got.alpha, Some((155, 100)));
    assert_eq!(got.blend, Blend::Add);
}

#[test]
fn sprite_frame_without_interpolate_stays_on_the_target_frame() {
    let fighter = at_frame(1, 5, with_interp(false));
    let got = fighter.sprite_frame().unwrap();
    assert_eq!(
        (got.x, got.y, got.xscale, got.yscale, got.angle),
        (100.0, -20.0, 2.0, 0.5, 90.0)
    );
    assert_eq!(got.alpha, Some((55, 200)));
}

#[test]
fn sprite_frame_falls_back_at_first_element_and_short_frames() {
    let fighter = at_frame(0, 5, with_interp(true));
    let got = fighter.sprite_frame().unwrap();
    assert_eq!(got.x, 0.0);
    let mut short = mugen_char("short", CNS);
    let mut first = frame(1, vec![], vec![HURT]);
    first.x = 10.0;
    let mut second = frame(1, vec![], vec![HURT]);
    second.x = 90.0;
    second.interp = Some(Interp {
        blend: false,
        offset: true,
        scale: false,
        angle: false,
    });
    Arc::get_mut(&mut short)
        .unwrap()
        .anims
        .insert(700, anim(700, vec![first, second]));
    let fighter = at_frame(1, 0, short);
    assert_eq!(fighter.sprite_frame().unwrap().x, 90.0);
}

#[test]
fn interpolate_metadata_does_not_change_match_checksums() {
    let mut with = duel(with_interp(true), mugen_char("foe", ""));
    let mut without = duel(with_interp(false), mugen_char("foe", ""));
    for _ in 0..120 {
        with.tick(&[0, 0]);
        without.tick(&[0, 0]);
    }
    assert_eq!(with.checksum(), without.checksum());
}
