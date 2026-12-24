use super::*;
use serde_json::json;

const SHAPES: [&str; 13] = ["impact", "slash", "charge", "orb", "beam", "crescent", "owl", "wave", "pillar", "ring", "vortex", "dust", "bolt"];
const ELEMENTS: [&str; 8] = ["fire", "ice", "lightning", "water", "earth", "wind", "light", "dark"];

fn pixels(shape: &str, element: &str, phase: f64) -> (u32, u32, Vec<u8>) {
    let image = render(&json!({"type": "pixel", "shape": shape, "element": element, "size": 16, "length": 90, "phase": phase}), true).image.unwrap();
    (image.w, image.h, image.rgba().to_vec())
}

fn covered(rgba: &[u8]) -> usize {
    rgba.chunks_exact(4).filter(|p| p[3] > 0).count()
}

#[test]
fn every_shape_draws_something_in_every_element() {
    for shape in SHAPES {
        for element in ELEMENTS {
            let (w, h, rgba) = pixels(shape, element, 0.3);
            assert_eq!(rgba.len(), (w * h * 4) as usize);
            let share = covered(&rgba) as f32 / (w * h) as f32;
            assert!((0.02..0.95).contains(&share), "{shape}/{element} covers {share}");
        }
    }
}

#[test]
fn art_is_hard_edged_and_uses_at_most_five_tones() {
    for shape in SHAPES {
        let (_, _, rgba) = pixels(shape, "fire", 0.4);
        let tones: std::collections::HashSet<&[u8]> = rgba.chunks_exact(4).filter(|p| p[3] > 0).collect();
        assert!(tones.iter().all(|p| p[3] == 255), "{shape} has soft pixels");
        assert!((2..=ramp::TONES).contains(&tones.len()), "{shape} uses {} tones", tones.len());
    }
}

#[test]
fn elements_change_the_silhouette_and_not_only_the_color() {
    let mask = |element| pixels("impact", element, 0.3).2.chunks_exact(4).map(|p| p[3] > 0).collect::<Vec<_>>();
    assert_ne!(mask("fire"), mask("ice"));
    assert_ne!(mask("lightning"), mask("earth"));
}

#[test]
fn travelling_shapes_loop_without_a_jump() {
    for shape in ["orb", "beam", "crescent", "owl", "wave", "vortex"] {
        assert_eq!(pixels(shape, "fire", 0.0).2, pixels(shape, "fire", 1.0).2, "{shape} does not loop");
        assert_ne!(pixels(shape, "fire", 0.0).2, pixels(shape, "fire", 0.5).2, "{shape} does not move");
    }
}

#[test]
fn one_shot_effects_fade_out() {
    for shape in ["impact", "slash", "pillar", "ring", "dust", "bolt"] {
        assert!(covered(&pixels(shape, "fire", 1.0).2) < covered(&pixels(shape, "fire", 0.4).2), "{shape} does not fade");
    }
}

#[test]
fn oversized_or_broken_numbers_stay_bounded() {
    let art = render(&json!({"type": "pixel", "shape": "beam", "size": 1e9, "length": 1e9, "phase": -4}), true);
    assert!(art.width < 5000.0 && art.height < 3000.0);
    assert!(render(&json!({"type": "pixel", "color": "#zz"}), true).image.is_some());
}

#[test]
fn boxes_match_the_shape_and_can_be_turned_off() {
    let solid = render(&json!({"type": "pixel", "shape": "beam", "size": 10, "length": 200}), false);
    assert_eq!(solid.hit, vec![[0.0, -10.0, 200.0, 10.0]]);
    assert!(solid.image.is_none());
    assert!(render(&json!({"type": "pixel", "shape": "impact", "nohit": true}), false).hit.is_empty());
}
