use serde_json::json;
use ume_model3d::model::Posed;
use ume_model3d::{Blade, Camera, ClipBinding, Facing, Model, View};

const FOX: &[u8] = include_bytes!("data/Fox.glb");

fn run() -> ClipBinding {
    ClipBinding {
        clip: "Run".to_string(),
        looping: true,
        speed: 1.0,
        start: 0.2,
    }
}

fn head(model: &Model) -> Blade {
    let spec = json!({"node": "b_Head_05", "from": [0.0, 0.0, 0.0], "to": [20.0, 0.0, 0.0]});
    Blade::from_json(model, &spec).expect("the fox has a head")
}

#[test]
fn a_model_without_the_blade_bone_has_no_blade() {
    let model = Model::from_glb(FOX).unwrap();
    for spec in [
        json!(null),
        json!({"node": "sword", "from": [0, 0, 0], "to": [1, 0, 0]}),
        json!({"node": "b_Head_05", "from": [0, 0]}),
    ] {
        assert!(Blade::from_json(&model, &spec).is_none(), "{spec}");
    }
}

#[test]
fn looking_back_finds_where_the_blade_was() {
    let model = Model::from_glb(FOX).unwrap();
    let blade = head(&model);
    let near = |a: [[f32; 3]; 2], b: [[f32; 3]; 2]| {
        a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .all(|(x, y)| (x - y).abs() < 0.05)
    };
    let then = blade.swing(&model, &run(), 6, 0.0);
    assert!(near(blade.swing(&model, &run(), 10, 4.0), then));
    assert!(!near(blade.swing(&model, &run(), 10, 0.0), then));
}

#[test]
fn the_view_puts_a_point_where_the_model_is_drawn() {
    let model = Model::from_glb(FOX).unwrap();
    let mut posed = Posed::default();
    model.pose(None, 0.0, &mut posed);
    let mut camera = Camera::fit_height(&model, 100.0);
    (camera.pitch, camera.lens) = (0.2, 0.3);
    for facing in [Facing::Right, Facing::Left] {
        let mut drawn = Vec::new();
        model.project(&posed, &camera, facing, [50.0, 90.0], &mut drawn);
        let at = View::new(camera, facing, [50.0, 90.0]).point(posed.positions[0][0]);
        assert!(drawn.iter().flat_map(|t| t.points).any(|p| p == at));
    }
}
