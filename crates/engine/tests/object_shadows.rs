use crate::support;
use support::*;
use ume_engine::matchs::{Match, STAGE_SHADOW};

fn fight(controllers: &str) -> Match {
    let cns = format!(
        "[Statedef 700]\ntype = S\nmovetype = I\nphysics = N\nanim = 0\nctrl = 0\n{controllers}"
    );
    let mut m = duel(mugen_char("a", &cns), mugen_char("b", ""));
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    m
}

fn explod_shadow(value: &str) -> Option<[f32; 3]> {
    let m = fight(&format!(
        "[State 700, fx]\ntype = Explod\ntrigger1 = Time = 0\nanim = 0\nid = 5\n{value}"
    ));
    m.explods.iter().find(|e| e.id == 5).expect("explod").shadow
}

#[test]
fn a_negative_red_takes_the_stage_shadow_in_every_spelling_real_packs_use() {
    for value in ["shadow = -1", "shadow = -1,0,0", "shadow = -1, -1, -1"] {
        assert_eq!(explod_shadow(value), Some(STAGE_SHADOW), "{value}");
    }
}

#[test]
fn explicit_colours_keep_their_strength_and_zero_means_no_shadow() {
    assert_eq!(explod_shadow("shadow = 255, 0, 510"), Some([1.0, 0.0, 1.0]));
    assert_eq!(explod_shadow("shadow = 255, 51"), Some([1.0, 0.2, 0.0]));
    for value in ["", "shadow = 0", "shadow = 0,0,0", "shadow = nope"] {
        assert_eq!(explod_shadow(value), None, "{value}");
    }
}

#[test]
fn projectiles_cast_the_shadow_they_ask_for() {
    let shot = |value: &str| {
        let m = fight(&format!("[State 700, p]\ntype = Projectile\ntrigger1 = Time = 0\nprojanim = 1000\nprojremovetime = -1\n{value}"));
        m.projectiles.first().expect("projectile").shadow
    };
    assert_eq!(shot("projshadow = -1"), Some(STAGE_SHADOW));
    assert_eq!(shot(""), None);
}
