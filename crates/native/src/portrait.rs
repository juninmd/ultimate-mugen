use super::frame_raster::sprite_of;
use super::pack::read_sprite;
use super::pixel::{sprite_roots, try_load};
use super::recolor::Recolor;
use super::types::NativeChar;
use serde_json::Value;
use ume_engine::chardef::{ImageData, Sprite};

const MAX_PORTRAIT_EDGE: u32 = 256;

pub fn select_portrait(nc: &NativeChar, pal_no: i32) -> Option<Sprite> {
    let palette = if pal_no > 1 && !nc.palettes.is_empty() {
        Some(&nc.palettes[(pal_no as usize - 2) % nc.palettes.len()])
    } else {
        None
    };
    portrait(nc, palette).or_else(|| drawn_portrait(nc, palette, pal_no))
}

fn drawn_portrait(nc: &NativeChar, palette: Option<&Value>, pal_no: i32) -> Option<Sprite> {
    let sprite = match &nc.mugen {
        Some(spec) => super::exact::thumbnail(nc, spec, pal_no),
        None => nc
            .anims
            .get("idle")
            .and_then(|idle| idle.frames.first())
            .and_then(|frame| try_load(nc, frame, palette))
            .map(|art| sprite_of(&art)),
    }?;
    let image = sprite.image.as_ref()?;
    let (width, height, rgba) = portrait_thumbnail(image.w, image.h, image.rgba());
    Some(Sprite {
        image: Some(ImageData::new(width, height, rgba)),
        width: width as f32,
        height: height as f32,
        axis_x: 0.0,
        axis_y: 0.0,
        scale: 1.0,
    })
}

pub(super) fn portrait(nc: &NativeChar, palette: Option<&Value>) -> Option<Sprite> {
    let recolor = palette.and_then(|palette| Recolor::new(nc.art.style.get("colors"), palette));
    sprite_roots(nc.sprite_dir()).iter().find_map(|root| {
        let bytes = read_sprite(root, "portrait.png")?;
        let thumb = super::decode_cache::thumbnail(root, "portrait", &bytes, portrait_thumbnail)?;
        let (width, height, mut rgba) = (thumb.width, thumb.height, thumb.rgba.to_vec());
        if let Some(recolor) = &recolor {
            recolor.apply(&mut rgba);
        }
        Some(Sprite {
            image: Some(ImageData::new(width, height, rgba)),
            width: width as f32,
            height: height as f32,
            axis_x: 0.0,
            axis_y: 0.0,
            scale: 1.0,
        })
    })
}

fn portrait_thumbnail(width: u32, height: u32, rgba: &[u8]) -> (u32, u32, Vec<u8>) {
    if width.max(height) <= MAX_PORTRAIT_EDGE {
        return (width, height, rgba.to_vec());
    }
    let (target_width, target_height) = if width >= height {
        (
            MAX_PORTRAIT_EDGE,
            ((height as u64 * MAX_PORTRAIT_EDGE as u64 + width as u64 / 2) / width as u64).max(1)
                as u32,
        )
    } else {
        (
            ((width as u64 * MAX_PORTRAIT_EDGE as u64 + height as u64 / 2) / height as u64).max(1)
                as u32,
            MAX_PORTRAIT_EDGE,
        )
    };
    let mut resized = Vec::with_capacity((target_width * target_height * 4) as usize);
    for y in 0..target_height {
        let source_y = ((2 * y as u64 + 1) * height as u64 / (2 * target_height as u64))
            .min(height as u64 - 1) as u32;
        for x in 0..target_width {
            let source_x = ((2 * x as u64 + 1) * width as u64 / (2 * target_width as u64))
                .min(width as u64 - 1) as u32;
            let source = ((source_y as u64 * width as u64 + source_x as u64) * 4) as usize;
            resized.extend_from_slice(&rgba[source..source + 4]);
        }
    }
    (target_width, target_height, resized)
}
