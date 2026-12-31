use super::super::pack::{unpack, Art, PackMeta, SffMeta};
use super::*;
use std::sync::Arc;
use ume_formats::png_encode::encode_palette_png;

fn meta(density: u32) -> PackMeta {
    let body = SpriteMeta {
        g: 0,
        i: 0,
        axis: [1, 2],
        size: [2, 2],
        file: Some("base.png".into()),
        detail: Some(Detail {
            file: "fine.png".into(),
            density,
        }),
        ..Default::default()
    };
    let plain = SpriteMeta {
        g: 1,
        detail: None,
        ..body.clone()
    };
    PackMeta {
        sff: SffMeta {
            version: 1,
            palettes: vec![],
            sprites: vec![body, plain],
        },
        ..Default::default()
    }
}

fn picture(side: usize) -> Arc<Vec<u8>> {
    Arc::new(encode_palette_png(
        side,
        side,
        &vec![1; side * side],
        &[[9, 8, 7, 255]; 256],
        1,
    ))
}

#[test]
fn the_detailed_picture_replaces_the_base_one_and_keeps_its_place() {
    let pack = unpack(
        &meta(3),
        &|name| Some(picture(if name == "fine.png" { 6 } else { 2 })),
        None,
        Art::Now,
        false,
    );
    let [fine, plain] = pack.sff.sprites.as_slice() else {
        panic!("two sprites")
    };
    assert_eq!(
        (
            fine.width,
            fine.axis_x,
            fine.axis_y,
            fine.indexed.as_ref().unwrap().len()
        ),
        (6, 3, 6, 36)
    );
    assert_eq!(
        (
            plain.width,
            plain.axis_x,
            plain.indexed.as_ref().unwrap().len()
        ),
        (2, 1, 4)
    );
    assert_eq!(
        pack.densities,
        HashMap::from([((0, 0), 3)]),
        "the density is what shrinks it back to the size of the original"
    );
}

#[test]
fn a_density_out_of_range_falls_back_to_the_base_picture() {
    for density in [0, 1, 200] {
        let pack = unpack(&meta(density), &|_| Some(picture(2)), None, Art::Now, false);
        assert_eq!((pack.sff.sprites[0].width, pack.densities.len()), (2, 0));
    }
}
