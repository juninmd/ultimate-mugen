use ume_model3d::{ClipBinding, Model, SpringState, Springs};

const FOX: &[u8] = include_bytes!("data/Fox.glb");

fn fox() -> Model {
    Model::from_glb(FOX).unwrap()
}

fn tail(model: &Model) -> Springs {
    let names: Vec<&String> = model
        .node_names()
        .iter()
        .filter(|n| n.contains("tail") || n.contains("Tail"))
        .collect();
    let spec = serde_json::json!({ "chains": [names], "stiffness": 0.2 });
    Springs::from_json(model, &spec).expect("the fox has a tail chain")
}

fn walk() -> ClipBinding {
    ClipBinding {
        clip: "Walk".to_string(),
        looping: true,
        speed: 1.0,
        start: 0.0,
    }
}

#[test]
fn unknown_or_missing_chains_turn_springs_off() {
    let m = fox();
    assert!(Springs::from_json(&m, &serde_json::json!({})).is_none());
    assert!(Springs::from_json(&m, &serde_json::json!({ "chains": [["nope", "none"]] })).is_none());
}

#[test]
fn a_fresh_or_restarted_state_keeps_the_animated_pose() {
    let m = fox();
    let springs = tail(&m);
    let mut state = SpringState::default();
    let (mut a, mut b) = (Default::default(), Default::default());
    let mut pose = m.sample(&walk(), 7);
    m.pose_from(&pose, &mut a);
    springs.settle(&mut pose, &mut state, [0.0; 3], u32::MAX);
    m.pose_from(&pose, &mut b);
    let (a, b): (ume_model3d::model::Posed, ume_model3d::model::Posed) = (a, b);
    let gap = a
        .positions
        .iter()
        .flatten()
        .zip(b.positions.iter().flatten())
        .map(|(p, q)| (0..3).map(|i| (p[i] - q[i]).abs()).fold(0.0, f32::max))
        .fold(0.0, f32::max);
    assert!(gap < 1e-3, "gap {gap}");
}

#[test]
fn moving_the_body_makes_the_chain_lag_and_stay_finite() {
    let m = fox();
    let springs = tail(&m);
    let mut state = SpringState::default();
    let (mut still, mut lagged) = (Default::default(), Default::default());
    for tick in 0..30 {
        let mut pose = m.sample(&walk(), tick);
        springs.settle(&mut pose, &mut state, [0.0, 0.0, 5.0], 1);
        if tick == 29 {
            m.pose_from(&m.sample(&walk(), tick), &mut still);
            m.pose_from(&pose, &mut lagged);
        }
    }
    let (still, lagged): (ume_model3d::model::Posed, ume_model3d::model::Posed) = (still, lagged);
    assert!(lagged
        .positions
        .iter()
        .flatten()
        .all(|p| p.iter().all(|v| v.is_finite())));
    assert_ne!(still.positions, lagged.positions);
}
