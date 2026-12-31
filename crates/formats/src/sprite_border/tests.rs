use super::*;
use crate::sff::DecodedSprite;

const WIDE: (u32, u32) = (20, 10);

fn dotted(at: &[(usize, usize)]) -> Vec<u8> {
    let mut pixels = vec![0; 200];
    for &(x, y) in at {
        pixels[y * 20 + x] = 7;
    }
    pixels
}

fn sprite(group: i32, pixels: &Arc<Vec<u8>>) -> DecodedSprite {
    DecodedSprite {
        group,
        index: 0,
        axis_x: 9,
        axis_y: 10,
        width: WIDE.0,
        height: WIDE.1,
        indexed: Some(pixels.clone()),
        rgba: None,
        palette: None,
        palette_index: 0,
    }
}

fn cropped(sprites: Vec<DecodedSprite>) -> Vec<DecodedSprite> {
    let mut sff = DecodedSff {
        version: 1,
        sprites,
        palettes: vec![],
    };
    crop_all(&mut sff);
    sff.sprites
}

fn on_screen(sprite: &DecodedSprite) -> Vec<(i32, i32, u8)> {
    let pixels = sprite.indexed.as_ref().unwrap();
    let spot = |k: usize| {
        (
            (k as u32 % sprite.width) as i32 - sprite.axis_x,
            (k as u32 / sprite.width) as i32 - sprite.axis_y,
        )
    };
    pixels
        .iter()
        .enumerate()
        .filter(|(_, p)| **p != 0)
        .map(|(k, p)| (spot(k).0, spot(k).1, *p))
        .collect()
}

#[test]
fn the_drawing_stays_at_the_same_place_on_screen() {
    let before = sprite(200, &Arc::new(dotted(&[(5, 3), (11, 6)])));
    let after = cropped(vec![before.clone()]).remove(0);
    assert_eq!(
        (
            after.width,
            after.height,
            after.indexed.as_ref().unwrap().len()
        ),
        (7, 4, 28)
    );
    assert_eq!(on_screen(&after), on_screen(&before));
}

#[test]
fn a_full_canvas_and_a_portrait_are_not_touched() {
    let full = Arc::new(dotted(&[(0, 0), (19, 9)]));
    let small = Arc::new(dotted(&[(5, 3)]));
    let out = cropped(vec![sprite(0, &full), sprite(9000, &small)]);
    assert!(Arc::ptr_eq(out[0].indexed.as_ref().unwrap(), &full));
    assert!(
        Arc::ptr_eq(out[1].indexed.as_ref().unwrap(), &small),
        "the select screen lays portraits out by their canvas"
    );
}

#[test]
fn linked_sprites_go_on_sharing_one_copy() {
    let pixels = Arc::new(dotted(&[(5, 3)]));
    let out = cropped(vec![sprite(1, &pixels), sprite(2, &pixels)]);
    assert!(Arc::ptr_eq(
        out[0].indexed.as_ref().unwrap(),
        out[1].indexed.as_ref().unwrap()
    ));
    assert_eq!(out[1].width, 1);
}

#[test]
fn an_empty_picture_shrinks_to_one_clear_pixel() {
    let out = cropped(vec![sprite(1, &Arc::new(dotted(&[])))]);
    assert_eq!(
        (
            out[0].width,
            out[0].height,
            out[0].indexed.as_ref().unwrap().as_slice()
        ),
        (1, 1, &[0u8][..])
    );
}

#[test]
fn true_color_counts_only_the_pixels_that_show() {
    let mut rgba = vec![0; 800];
    rgba[..4].copy_from_slice(&[255, 0, 0, 0]);
    rgba[(4 * 20 + 6) * 4..][..4].copy_from_slice(&[1, 2, 3, 4]);
    assert_eq!(
        crop(&rgba, 20, 10, 4),
        Some((
            Ink {
                left: 6,
                top: 4,
                width: 1,
                height: 1
            },
            vec![1, 2, 3, 4]
        ))
    );
}

#[test]
fn a_damaged_picture_is_left_alone() {
    assert_eq!(crop(&[1, 2], 20, 10, 1), None);
    assert_eq!(crop(&[], 0, 10, 1), None);
}
