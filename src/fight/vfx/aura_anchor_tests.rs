use super::*;
use std::sync::Arc;
use ume_engine::chardef::{CharDef, Sprite};
use ume_formats::air::{AnimFrame, Animation, Blend};

fn frame(group: i32, x: f32) -> AnimFrame {
    AnimFrame {
        group,
        index: 0,
        x,
        y: 0.0,
        time: 2,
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
    }
}

fn winner(frames: Vec<AnimFrame>) -> Fighter {
    let mut def = CharDef::empty("runner");
    def.sprites.insert(
        (100, 0),
        Sprite {
            image: None,
            width: 40.0,
            height: 80.0,
            axis_x: 20.0,
            axis_y: 80.0,
            scale: 1.0,
        },
    );
    def.anims.insert(
        181,
        Animation {
            id: 181,
            frames,
            loop_start: 0,
            total_time: 4,
        },
    );
    let mut f = Fighter::new(1, Arc::new(def), 0, 1);
    f.anim_real = 181;
    f.elem = 0;
    f.alive = true;
    f.state_type = 'S';
    f.move_type = 'I';
    f.pos.x = 50.0;
    f.facing = 1.0;
    f
}

#[test]
fn aura_follows_a_sprite_that_runs_away_through_frame_offsets() {
    let mut f = winner(vec![frame(100, 0.0), frame(100, -350.0)]);
    let still = aura_anchor(&f).expect("visible");
    f.elem = 1;
    let moved = aura_anchor(&f).expect("still visible");
    assert_eq!(still.x, 50.0);
    assert!(
        moved.x < still.x - 300.0,
        "aura stayed behind at {}",
        moved.x
    );
    f.facing = -1.0;
    assert!(
        aura_anchor(&f).unwrap().x > 350.0,
        "offset mirrors with facing"
    );
}

#[test]
fn aura_hides_once_the_fighter_has_no_sprite_on_screen() {
    let mut f = winner(vec![frame(100, 0.0), frame(-1, 0.0)]);
    f.elem = 1;
    assert_eq!(aura_anchor(&f), None);
    f.elem = 0;
    f.asserts |= asf::INVISIBLE;
    assert_eq!(aura_anchor(&f), None);
}

#[test]
fn aura_hides_while_knocked_down_and_returns_on_recovery() {
    let mut f = winner(vec![frame(100, 0.0)]);
    f.state_type = 'L';
    assert_eq!(aura_anchor(&f), None, "lying down");
    f.state_type = 'A';
    f.move_type = 'H';
    f.ghv.fall = true;
    assert_eq!(aura_anchor(&f), None, "falling");
    f.ghv.fall = false;
    f.state_type = 'S';
    assert!(aura_anchor(&f).is_some(), "back on its feet");
    f.alive = false;
    assert_eq!(aura_anchor(&f), None, "defeated");
}
