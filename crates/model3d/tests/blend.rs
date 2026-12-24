use ume_model3d::model::Posed;
use ume_model3d::{ClipBinding, Model};

const FOX: &[u8] = include_bytes!("data/Fox.glb");

fn binding(clip: &str) -> ClipBinding {
    ClipBinding {
        clip: clip.to_string(),
        looping: true,
        speed: 1.0,
        start: 0.0,
    }
}

fn gap(a: &Posed, b: &Posed) -> f32 {
    a.positions
        .iter()
        .flatten()
        .zip(b.positions.iter().flatten())
        .map(|(p, q)| (0..3).map(|i| (p[i] - q[i]).abs()).fold(0.0, f32::max))
        .fold(0.0, f32::max)
}

#[test]
fn blend_ends_match_each_clip_and_the_middle_sits_between_them() {
    let m = Model::from_glb(FOX).unwrap();
    let (walk, run) = (binding("Walk"), binding("Run"));
    let (mut a, mut b, mut start, mut end, mut half) = Default::default();
    m.pose_binding(&walk, 20, &mut a);
    m.pose_binding(&run, 5, &mut b);
    m.pose_blend((&walk, 20), (&run, 5), 0.0, &mut start);
    m.pose_blend((&walk, 20), (&run, 5), 1.0, &mut end);
    m.pose_blend((&walk, 20), (&run, 5), 0.5, &mut half);
    let (a, b, start, end, half): (Posed, Posed, Posed, Posed, Posed) = (a, b, start, end, half);
    assert!(gap(&a, &start) < 1e-3);
    assert!(gap(&b, &end) < 1e-3);
    let whole = gap(&a, &b);
    assert!(whole > 1.0);
    assert!(gap(&a, &half) < whole && gap(&b, &half) < whole);
}
