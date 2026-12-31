use super::*;

fn striped(top: [u8; 4], rest: [u8; 4]) -> std::sync::Arc<ImageData> {
    let mut rgba = top.repeat(80 * SAMPLED_ROWS);
    rgba.extend(rest.repeat(80 * 40));
    ImageData::new(80, (SAMPLED_ROWS + 40) as u32, rgba)
}

#[test]
fn the_sky_continues_the_colour_at_the_top_of_the_stage() {
    let sky = top_colour(&striped([0, 128, 255, 255], [255, 0, 0, 255])).unwrap();
    assert!(
        sky[0] < 0.01 && (sky[1] - 0.5).abs() < 0.01 && sky[2] > 0.99,
        "{sky:?}"
    );
    assert_eq!(colour_at(sky, 0.0), sky);
}

#[test]
fn a_transparent_backdrop_has_no_colour_to_continue() {
    assert_eq!(
        top_colour(&striped([255, 255, 255, 0], [9, 9, 9, 255])),
        None
    );
    assert_eq!(top_colour(&ImageData::new(0, 0, vec![])), None);
}

#[test]
fn the_sky_only_gets_deeper_with_altitude() {
    let day = [0.6, 0.8, 1.0];
    let blue = |altitude: f32| colour_at(day, altitude).iter().sum::<f32>();
    assert!((1..20).all(|k| blue(k as f32 * 60.0) <= blue((k - 1) as f32 * 60.0)));
}
