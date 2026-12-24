use ume_model3d::{state_map::clip_time, StateMap};

const MAP: &str = r#"{
  "fallback": {"clip": "Idle"},
  "anims": {
    "jab": {"clip": "Slash", "loop": false, "speed": 1.5, "start": 0.2},
    "walkBack": {"clip": "Walk", "loop": true, "speed": -1.0}
  }
}"#;

fn at(anim: &str, ticks: i32) -> f32 {
    let map = StateMap::from_json(MAP).unwrap();
    clip_time(map.resolve_anim(anim).unwrap(), ticks, 1.0)
}

#[test]
fn a_strike_starts_inside_its_clip_and_holds_the_last_pose() {
    assert!((at("jab", 0) - 0.2).abs() < 1e-5);
    assert!((at("jab", 20) - 0.7).abs() < 1e-5);
    assert_eq!(at("jab", 600), 1.0);
}

#[test]
fn walking_back_plays_the_loop_in_reverse_without_leaving_the_clip() {
    assert!((at("walkBack", 15) - 0.75).abs() < 1e-5);
    assert!((at("walkBack", 75) - 0.75).abs() < 1e-5);
    assert_eq!(at("walkBack", 60), 0.0);
}
