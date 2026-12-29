use crate::support::*;
use std::sync::Arc;
use ume_engine::chardef::{CharDef, Sprite, STANDING_HEIGHT};
use ume_engine::commands::parse_command;
use ume_engine::input::k;

fn drawn(height: f32) -> CharDef {
    let mut def = Arc::into_inner(mugen_char("drawn", "")).expect("a fresh fighter has one owner");
    let key = def.anims[&0].frames[0].clone();
    def.sprites.insert((key.group, key.index), Sprite { image: None, width: 40.0, height, axis_x: 20.0, axis_y: height, scale: 1.0 });
    for (name, held) in [("holdfwd", "/$F"), ("holdup", "/$U")] {
        def.commands.push(parse_command(name, held, 1, 1));
    }
    def
}

fn settled(height: f32, stature: f32) -> CharDef {
    let mut def = drawn(height);
    def.stand_as_tall_as(stature);
    def
}

fn walked(def: CharDef) -> f32 {
    let def = Arc::new(def);
    let mut m = duel(def.clone(), def);
    m.fighters[1].pos.x = 400.0;
    let from = m.fighters[0].pos.x;
    for _ in 0..20 {
        m.tick(&[k::R, 0]);
    }
    m.fighters[0].pos.x - from
}

fn jumped(def: CharDef) -> f32 {
    let def = Arc::new(def);
    let mut m = duel(def.clone(), def);
    let mut top = 0.0f32;
    m.tick(&[k::U, 0]);
    for _ in 0..60 {
        m.tick(&[0, 0]);
        top = top.min(m.fighters[0].pos.y);
    }
    -top
}

#[test]
fn every_fighter_stands_at_the_same_height_whatever_the_size_of_the_drawing() {
    for height in [40.0, 63.0, 76.0, 112.0, 160.0] {
        let shown = settled(height, 1.0).standing_height().expect("a standing pose");
        assert!((shown - STANDING_HEIGHT).abs() < 1.5, "drawn at {height}, stands at {shown}");
    }
}

#[test]
fn a_giant_stays_a_giant_and_a_short_one_stays_short() {
    for stature in [0.85, 1.3] {
        let shown = settled(112.0, stature).standing_height().expect("a standing pose");
        assert!((shown / STANDING_HEIGHT - stature).abs() < 0.02, "asked for {stature}, stands at {shown}");
    }
}

#[test]
fn the_size_of_the_script_and_of_the_canvas_count_in_the_measure() {
    let mut def = drawn(46.0);
    def.local_w = 200.0;
    def.constants.insert("size.yscale".into(), 1.5);
    def.refresh_sizes();
    def.stand_as_tall_as(1.0);
    let shown = def.standing_height().expect("a standing pose");
    assert!((shown - STANDING_HEIGHT).abs() < 0.1, "stands at {shown}");
}

#[test]
fn a_smaller_body_walks_as_fast_and_jumps_as_high_on_screen() {
    let (far, high) = (walked(drawn(112.0)), jumped(drawn(112.0)));
    assert!(far > 20.0 && high > 40.0, "the fighter moves: {far} and {high}");
    let (near, low) = (walked(settled(112.0, 1.0)), jumped(settled(112.0, 1.0)));
    assert!((near / far - 1.0).abs() < 0.03, "walked {far}, now {near}");
    assert!((low / high - 1.0).abs() < 0.06, "jumped {high}, now {low}");
}

#[test]
fn a_fighter_with_no_standing_picture_counts_as_one_of_the_usual_height() {
    let mut def = drawn(100.0);
    let picture = def.sprites.remove(&(def.anims[&0].frames[0].group, def.anims[&0].frames[0].index)).expect("the standing picture");
    def.stand_as_tall_as(1.0);
    assert_eq!(def.fit, 1.0, "a fighter read without pictures is not measured");
    def.sprites.insert((900, 0), picture);
    def.stand_as_tall_as(1.0);
    assert!((def.fit - STANDING_HEIGHT / 100.0).abs() < 0.001, "fit {}", def.fit);
}

#[test]
fn a_tiny_drawing_never_becomes_a_giant_blur() {
    assert!(settled(12.0, 1.0).fit <= 2.2);
}

#[test]
fn a_picture_that_fills_the_view_is_told_from_a_body() {
    let mut def = settled(112.0, 1.0);
    let picture = |width: f32, height: f32| Sprite { image: None, width, height, axis_x: 0.0, axis_y: 0.0, scale: 1.0 };
    def.sprites.insert((900, 0), picture(320.0, 240.0));
    let (backdrop, beam) = (def.fills_view(&def.sprites[&(900, 0)], [1.0, 1.0]), def.fills_view(&picture(400.0, 60.0), [1.0, 1.0]));
    assert!(backdrop && !beam);
}
