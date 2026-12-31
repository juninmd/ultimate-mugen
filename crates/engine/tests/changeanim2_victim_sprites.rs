use crate::support;
use std::sync::Arc;
use support::render::frame as snapshot;
use support::*;
use ume_engine::chardef::{CharDef, ImageData, Sprite};

const CNS: &str = "[Statedef 0]\ntype = S\nmovetype = I\nphysics = S\n";
const THROWN: i32 = 3731;

const RED: [u8; 4] = [220, 20, 20, 255];
const BLUE: [u8; 4] = [20, 40, 220, 255];

fn sprite(rgba: [u8; 4]) -> Sprite {
    let image = ImageData::new(10, 10, rgba.repeat(100));
    Sprite {
        image: Some(image),
        width: 10.0,
        height: 10.0,
        axis_x: 5.0,
        axis_y: 10.0,
        scale: 1.0,
    }
}

fn pixels(m: &ume_engine::matchs::Match, rgba: [u8; 4]) -> usize {
    snapshot(m, false)
        .data()
        .chunks_exact(4)
        .filter(|p| p[..3] == rgba[..3])
        .count()
}

fn with(def: Arc<CharDef>, edit: impl FnOnce(&mut CharDef)) -> Arc<CharDef> {
    let mut d = Arc::try_unwrap(def).ok().unwrap();
    edit(&mut d);
    Arc::new(d)
}

fn attacker() -> Arc<CharDef> {
    with(mugen_char("flash", CNS), |d| {
        let mut fr = frame(-1, vec![], vec![HURT]);
        fr.group = 5030;
        d.anims.insert(THROWN, anim(THROWN, vec![fr]));
        d.sprites.insert((0, 0), sprite(RED));
        d.sprites.insert((5030, 0), sprite(RED));
    })
}

fn thrown(victim: Arc<CharDef>) -> ume_engine::matchs::Match {
    let atk = attacker();
    let mut m = duel(atk.clone(), victim);
    ticks(&mut m, 2);
    m.fighters[1].change_anim(THROWN, &atk, 1);
    m
}

#[test]
fn changeanim2_draws_the_attackers_animation_with_the_victims_own_sprites() {
    let vic = with(mugen_char("batman", CNS), |d| {
        d.sprites.insert((0, 0), sprite(BLUE));
        d.sprites.insert((5030, 0), sprite(BLUE));
    });
    let m = thrown(vic.clone());
    let f = &m.fighters[1];
    assert_eq!(f.anim_no, THROWN);
    assert!(
        Arc::ptr_eq(f.sprite_def(), &vic),
        "victim was drawn with the attacker's sprites"
    );
    let fr = f.sprite_frame().unwrap();
    assert_eq!((fr.group, fr.index), (5030, 0));
    assert!(pixels(&m, BLUE) > 0, "victim took the attacker's skin");
}

#[test]
fn native_victim_without_the_standard_sprite_shows_its_own_matching_pose() {
    let vic = with(native_char("akio", CNS), |d| {
        let mut fr = frame(-1, vec![], vec![HURT]);
        (fr.group, fr.index) = (1, 7);
        d.anims.insert(5030, anim(5030, vec![fr]));
        d.sprites.insert((1, 7), sprite(BLUE));
    });
    let m = thrown(vic.clone());
    let f = &m.fighters[1];
    assert!(Arc::ptr_eq(f.sprite_def(), &vic));
    let fr = f.sprite_frame().unwrap();
    assert_eq!(
        (fr.group, fr.index),
        (1, 7),
        "native victim borrowed the attacker's art"
    );
    assert!(pixels(&m, BLUE) > 0);
}
