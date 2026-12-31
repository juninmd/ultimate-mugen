use super::super::compile::render_frame;
use super::super::frame_raster::sprite_of;
use super::super::types::{NativeAnim, NativeChar};
use std::collections::HashMap;
use ume_engine::chardef::{AnimFrame, Animation, Blend, CharDef};

pub const EFFECT_BLOCK: i32 = 700_000;

pub fn effect_numbers(nc: &NativeChar) -> HashMap<String, i32> {
    nc.anims
        .iter()
        .enumerate()
        .map(|(index, (name, _))| (name.clone(), EFFECT_BLOCK + index as i32))
        .collect()
}

fn draw(nc: &NativeChar, no: i32, anim: &NativeAnim, with_images: bool, d: &mut CharDef) {
    let mut frames = Vec::with_capacity(anim.frames.len());
    for (index, frame) in anim
        .frames
        .iter()
        .enumerate()
        .filter(|(_, frame)| frame.effect.is_some())
    {
        let art = render_frame(nc, frame, with_images, None);
        let key = (no, index as i32);
        d.sprites.insert(key, sprite_of(&art));
        let [x, y] = frame.offset.unwrap_or([0.0, 0.0]);
        frames.push(AnimFrame {
            group: key.0,
            index: key.1,
            x,
            y,
            time: frame.ticks,
            flip_h: false,
            flip_v: false,
            blend: Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1: art.hit.clone(),
            clsn2: art.hit,
            interp: None,
        });
    }
    let mut anim = Animation {
        id: no,
        frames,
        loop_start: anim.loop_start.unwrap_or(0),
        total_time: 0,
    };
    anim.compute_total();
    d.anims.insert(no, anim);
}

pub fn add_effects(
    nc: &NativeChar,
    numbers: &HashMap<String, i32>,
    with_images: bool,
    only: Option<&[i32]>,
    d: &mut CharDef,
) {
    for (name, anim) in nc.anims.iter() {
        let no = numbers[name];
        if only.is_none_or(|list| list.contains(&no)) {
            draw(nc, no, anim, with_images, d);
        }
    }
}
