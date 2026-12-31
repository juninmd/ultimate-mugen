use crate::support::*;
use std::sync::Arc;
use ume_engine::chardef::{CharDef, Sprite, STANDING_HEIGHT};
use ume_engine::commands::parse_command;
use ume_engine::input::k;

fn drawn(height: f32) -> CharDef {
    let mut def = Arc::into_inner(mugen_char("drawn", "")).expect("a fresh fighter has one owner");
    let key = def.anims[&0].frames[0].clone();
    def.sprites.insert(
        (key.group, key.index),
        Sprite {
            image: None,
            width: 40.0,
            height,
            axis_x: 20.0,
            axis_y: height,
            scale: 1.0,
        },
    );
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
        let shown = settled(height, 1.0)
            .standing_height()
            .expect("a standing pose");
        assert!(
            (shown - STANDING_HEIGHT).abs() < 1.5,
            "drawn at {height}, stands at {shown}"
        );
    }
}

#[test]
fn a_giant_stays_a_giant_and_a_short_one_stays_short() {
    for stature in [0.85, 1.3] {
        let shown = settled(112.0, stature)
            .standing_height()
            .expect("a standing pose");
        assert!(
            (shown / STANDING_HEIGHT - stature).abs() < 0.02,
            "asked for {stature}, stands at {shown}"
        );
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
    assert!(
        far > 20.0 && high > 40.0,
        "the fighter moves: {far} and {high}"
    );
    let (near, low) = (walked(settled(112.0, 1.0)), jumped(settled(112.0, 1.0)));
    assert!((near / far - 1.0).abs() < 0.03, "walked {far}, now {near}");
    assert!((low / high - 1.0).abs() < 0.06, "jumped {high}, now {low}");
}

#[test]
fn a_fighter_with_no_standing_picture_counts_as_one_of_the_usual_height() {
    let mut def = drawn(100.0);
    let picture = def
        .sprites
        .remove(&(def.anims[&0].frames[0].group, def.anims[&0].frames[0].index))
        .expect("the standing picture");
    def.stand_as_tall_as(1.0);
    assert_eq!(
        def.fit, 1.0,
        "a fighter read without pictures is not measured"
    );
    def.sprites.insert((900, 0), picture);
    def.stand_as_tall_as(1.0);
    assert!(
        (def.fit - STANDING_HEIGHT / 100.0).abs() < 0.001,
        "fit {}",
        def.fit
    );
}

#[test]
fn a_tiny_drawing_never_becomes_a_giant_blur() {
    assert!(settled(12.0, 1.0).fit <= 2.2);
}

#[test]
fn a_picture_that_fills_the_view_is_told_from_a_body() {
    let mut def = settled(112.0, 1.0);
    let picture = |width: f32, height: f32| Sprite {
        image: None,
        width,
        height,
        axis_x: 0.0,
        axis_y: 0.0,
        scale: 1.0,
    };
    def.sprites.insert((900, 0), picture(320.0, 240.0));
    let (backdrop, beam) = (
        def.fills_view(&def.sprites[&(900, 0)], [1.0, 1.0]),
        def.fills_view(&picture(400.0, 60.0), [1.0, 1.0]),
    );
    assert!(backdrop && !beam);
}

#[test]
fn the_pieces_of_a_thick_beam_shrink_with_the_fighter_who_fires_it() {
    let def = settled(112.0, 1.0);
    let fills = |[width, height]: [f32; 2], [axis_x, axis_y]: [f32; 2]| {
        def.fills_view(
            &Sprite {
                image: None,
                width,
                height,
                axis_x,
                axis_y,
                scale: 1.0,
            },
            [1.0, 1.0],
        )
    };
    for (piece, size, axis) in [
        ("muzzle", [440.0, 253.0], [590.0, 118.0]),
        ("stream", [512.0, 378.0], [0.0, 178.0]),
        ("ray", [691.0, 201.0], [-128.0, 162.0]),
    ] {
        assert!(
            !fills(size, axis),
            "the {piece} keeps its size while its place moves, which opens a gap"
        );
    }
    for (backdrop, size, axis) in [
        ("corner", [331.0, 244.0], [0.0, 0.0]),
        ("centre", [400.0, 300.0], [200.0, 150.0]),
        ("mirrored", [320.0, 240.0], [319.0, 140.0]),
        ("curtain", [306.0, 480.0], [0.0, 240.0]),
    ] {
        assert!(
            fills(size, axis),
            "the {backdrop} backdrop leaves the edges of the view bare"
        );
    }
}

fn scaled(id: &str, states: &str, fit: f32) -> Arc<CharDef> {
    let mut def = Arc::into_inner(mugen_char(id, states)).expect("a fresh fighter has one owner");
    def.fit = fit;
    Arc::new(def)
}

#[test]
fn a_script_measures_a_foe_of_another_size_in_its_own_units() {
    let aim = "[Statedef 900]\ntype = S\nphysics = N\n[State 900, 1]\ntype = VarSet\ntrigger1 = 1\nfvar(1) = EnemyNear, Pos X - Pos X\n[State 900, 2]\ntype = VarSet\ntrigger1 = 1\nfvar(2) = P2Dist X\n[State 900, 3]\ntype = VarSet\ntrigger1 = 1\nfvar(3) = EnemyNear, Const(size.height)\n";
    let mut m = duel(scaled("aimer", aim, 0.8), scaled("aimed", "", 0.5));
    m.fighters[0].pos.x = -60.0;
    m.fighters[1].pos.x = 100.0;
    let own = m.fighters[0].def.clone();
    m.change_state(0, 900, own);
    m.tick(&[0, 0]);
    let read = &m.fighters[0].fvars;
    assert!(
        (read[1] - read[2]).abs() < 0.05,
        "the foe is {} away, the positions say {}",
        read[2],
        read[1]
    );
    let tall = m.fighters[1].c("size.height", 60.0) as f64 * 0.5 / 0.8;
    assert!(
        (read[3] - tall).abs() < 0.05,
        "a foe of {tall} reads {}",
        read[3]
    );
}

#[test]
fn a_victim_flies_as_far_as_the_attacker_script_says() {
    let toss = "[Statedef 950]\ntype = A\nmovetype = H\nphysics = N\nvelset = -4, -6\n[State 950, 1]\ntype = PosAdd\ntrigger1 = Time = 1\ny = -10\n";
    let flown = |victim: f32| {
        let mut m = duel(scaled("thrower", toss, 1.0), scaled("thrown", "", victim));
        m.fighters[1].pos.x = 60.0;
        let theirs = m.fighters[0].def.clone();
        m.fighters[1].state_giver = Some(m.fighters[0].id);
        m.change_state(1, 950, theirs);
        let from = m.fighters[1].pos;
        for _ in 0..6 {
            m.tick(&[0, 0]);
        }
        (m.fighters[1].pos.x - from.x, m.fighters[1].pos.y - from.y)
    };
    let (usual, small) = (flown(1.0), flown(0.5));
    assert!(usual.1 < -30.0, "the throw lifts: {usual:?}");
    assert!(
        (usual.0 - small.0).abs() < 0.5 && (usual.1 - small.1).abs() < 0.5,
        "same throw, {usual:?} and {small:?}"
    );
}
