use crate::support;
use support::*;
use ume_engine::matchs::{Explod, Match, STAGE_SHADOW};

const CNS: &str = "
[Statedef 700]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 700, fx]
type = Explod
trigger1 = Time = 0
anim = 0
id = 5
pos = 10, 0
bindtime = -1
removetime = -1
";

fn modified(change: &str) -> (Match, Explod) {
    let cns = format!(
        "{CNS}\n[State 700, change]\ntype = ModifyExplod\ntrigger1 = Time = 2\nid = 5\n{change}"
    );
    let mut m = duel(mugen_char("a", &cns), mugen_char("b", ""));
    face_off(&mut m, 100.0);
    enter(&mut m, 0, 700);
    ticks(&mut m, 5);
    let e = m
        .explods
        .iter()
        .find(|e| e.id == 5)
        .expect("explod")
        .clone();
    (m, e)
}

#[test]
fn swaps_the_animation_once_and_lets_it_play() {
    let (_, e) = modified("anim = 1000");
    assert_eq!(e.cur.anim, 1000);
    assert!(e.cur.elapsed > 0);
    assert_eq!(modified("anim = 987654").1.cur.anim, 0);
}

#[test]
fn moves_the_explod_to_another_player_or_screen_edge() {
    let (m, e) = modified("postype = p2\npos = 0, -20");
    assert_eq!(e.bind_to, Some(m.fighters[1].id));
    assert_eq!(
        (e.pos.x, e.pos.y),
        (m.fighters[1].pos.x, m.fighters[1].pos.y - 20.0)
    );
    let (m, e) = modified("postype = left\npos = 30, 40");
    assert!(e.screen && e.bind_to.is_none());
    assert_eq!(e.pos.x, 30.0 - m.view_w / 2.0);
}

#[test]
fn changes_look_without_touching_what_was_not_named() {
    let (_, e) = modified("angle = 45\nshadow = -1\nownpal = 1\nvelocity = 3, 0");
    assert_eq!(
        (e.angle, e.shadow, e.own_pal, e.vel.x),
        (45.0, Some(STAGE_SHADOW), true, 3.0)
    );
    assert_eq!((e.cur.anim, e.remove_time, e.scale), (0, -1, [1.0, 1.0]));
}
