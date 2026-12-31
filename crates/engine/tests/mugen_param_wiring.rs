use crate::support::*;
use ume_engine::matchs::Event;

fn played_volume(line: &str) -> f32 {
    let cns = format!("\n[Statedef 350]\ntype = S\nphysics = S\n\n[State 350, snd]\ntype = PlaySnd\ntrigger1 = Time = 0\nvalue = 5, 0\n{line}\n");
    let mut m = duel(mugen_char("p1", &cns), mugen_char("p2", ""));
    m.events.clear();
    enter(&mut m, 0, 350);
    m.tick(&[0, 0]);
    m.events
        .iter()
        .find_map(|e| match e {
            Event::Sound { volume, .. } => Some(*volume),
            _ => None,
        })
        .expect("PlaySnd emits a sound event")
}

#[test]
fn playsnd_volume_offsets_from_full_scale() {
    assert!(
        (played_volume("") - 1.0).abs() < 1e-6,
        "no volume parameter plays at full scale"
    );
    assert!(
        (played_volume("volume = -255")).abs() < 1e-6,
        "volume -255 is silent"
    );
    assert!(
        (played_volume("volume = -128") - 127.0 / 255.0).abs() < 1e-3,
        "volume is an offset on the 255 scale"
    );
}

#[test]
fn screenbound_movecamera_removes_the_fighter_from_camera_tracking() {
    let cns = "
[Statedef 360]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 360, bound]
type = ScreenBound
trigger1 = Time = 0
value = 1
movecamera = 0, 0
";
    let mut m = duel(mugen_char("p1", cns), mugen_char("p2", ""));
    enter(&mut m, 0, 360);
    m.tick(&[0, 0]);
    assert_eq!(
        m.fighters[0].move_camera,
        [false, false],
        "movecamera = 0, 0 stops the fighter driving the camera"
    );
    assert_eq!(
        m.fighters[1].move_camera,
        [true, true],
        "the other fighter keeps tracking"
    );
}

#[test]
fn helper_sprpriority_sets_the_child_draw_priority() {
    let cns = "
[Statedef 380]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 380, spawn]
type = Helper
trigger1 = Time = 0
id = 7
stateno = 390
sprpriority = 2

[Statedef 390]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0
";
    let mut m = duel(mugen_char("p1", cns), mugen_char("p2", ""));
    enter(&mut m, 0, 380);
    m.tick(&[0, 0]);
    let helper = m
        .fighters
        .iter()
        .find(|f| f.is_helper && f.helper_id == 7)
        .expect("helper spawned");
    assert_eq!(helper.spr_priority, 2);
}
