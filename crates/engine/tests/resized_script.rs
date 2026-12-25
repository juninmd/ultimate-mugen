use crate::support::*;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

const DESCENT: i32 = 1920;
const CNS: &str = "
[Statedef 0]
type = S
physics = S
ctrl = 1

[Statedef 1920]
type = S
physics = N
ctrl = 0
velset = 0, 2.5

[State 1920, sky]
type = PosSet
trigger1 = Time = 0
y = -200

[State 1920, land]
type = ChangeState
trigger1 = Pos Y = 0
value = 0
";

fn resized(scale: f32) -> Arc<CharDef> {
    let mut def = Arc::try_unwrap(mugen_char("resized", CNS)).ok().unwrap();
    def.local_w = 320.0 / scale;
    def.local_h = 240.0 / scale;
    Arc::new(def)
}

fn ticks_to_land(scale: f32) -> Option<usize> {
    let mut m = duel(resized(scale), resized(scale));
    ticks(&mut m, 30);
    enter(&mut m, 0, DESCENT);
    (0..200).find(|_| {
        m.tick(&[0, 0]);
        m.fighters[0].state_no != DESCENT
    })
}

#[test]
fn a_descent_that_waits_for_the_exact_ground_ends_at_every_size() {
    let original = ticks_to_land(1.0);
    assert!(original.is_some());
    for scale in [0.836, 0.952, 1.05, 1.112, 1.241, 1.65, 1.85] {
        assert_eq!(ticks_to_land(scale), original, "scale {scale}");
    }
}
