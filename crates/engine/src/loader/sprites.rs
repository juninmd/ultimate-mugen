use crate::chardef::{ImageData, IndexPixels, IndexedSprite, PalKey, Sprite};
use std::collections::HashMap;
use std::sync::Arc;
use ume_formats::act::decode_act;
use ume_formats::sff::{sprite_to_rgba, DecodedSff};

pub(super) struct SpriteTables {
    pub sprites: HashMap<(i32, i32), Sprite>,
    pub palettes: HashMap<PalKey, Arc<Vec<u8>>>,
    pub indexed: HashMap<(i32, i32), IndexedSprite>,
}

fn needs_image(s: &ume_formats::sff::DecodedSprite) -> bool {
    s.rgba.is_some() || (s.indexed.is_some() && s.group == 9000)
}

pub(super) fn sprite_tables(
    sff: &DecodedSff,
    packed: &HashMap<(i32, i32), Arc<Vec<u8>>>,
    pal_files: &[Option<Vec<u8>>],
    pal_no: i32,
    with_images: bool,
) -> SpriteTables {
    let pal_file = |n: i32| -> Option<&[u8]> {
        usize::try_from(n - 1)
            .ok()
            .and_then(|i| pal_files.get(i))
            .and_then(|p| p.as_deref())
            .filter(|a| a.len() >= 768)
    };
    let mut sprites = HashMap::new();
    let mut palettes = HashMap::new();
    let mut indexed = HashMap::new();
    sprites.reserve(sff.sprites.len());
    indexed.reserve(sff.sprites.len());
    let mut counts: HashMap<i32, usize> = HashMap::with_capacity(sff.palettes.len().max(8));
    for s in &sff.sprites {
        if s.group != 9000 {
            *counts.entry(s.palette_index).or_default() += 1;
        }
    }
    let target = counts
        .iter()
        .max_by_key(|(_, n)| **n)
        .map(|(k, _)| *k)
        .unwrap_or(-1);
    let mut over: Option<Vec<u8>> = None;
    if sff.version == 1 {
        if let Some(a) = pal_file(pal_no) {
            if a.len() >= 768 {
                over = Some(decode_act(&a));
            }
        }
    } else if pal_no != 1 {
        if let Some(p) = sff
            .palettes
            .iter()
            .find(|p| p.group == 1 && p.index == pal_no)
        {
            over = Some(p.data.to_vec());
        } else if let Some(a) = pal_file(pal_no) {
            if a.len() >= 768 {
                over = Some(decode_act(&a));
            }
        }
    }
    // v1 sprites without an embedded PCX palette rely on the character's own palette (the .act / first SFF palette)
    let fallback: Option<Vec<u8>> = over
        .clone()
        .or_else(|| pal_file(1).map(|a| decode_act(&a)))
        .or_else(|| sff.palettes.first().map(|p| p.data.to_vec()));
    let overrides_palette = |s: &ume_formats::sff::DecodedSprite| {
        over.is_some() && s.group != 9000 && s.palette_index == target
    };
    let shared_key = |s: &ume_formats::sff::DecodedSprite| -> (i32, i32) {
        if sff.version == 1 {
            return if overrides_palette(s) || s.palette_index == target || s.palette.is_none() {
                (1, 1)
            } else {
                (-1, s.palette_index)
            };
        }
        sff.palettes
            .get(s.palette_index.max(0) as usize)
            .map(|p| (p.group, p.index))
            .unwrap_or((1, 1))
    };
    if with_images {
        for (k, p) in sff.palettes.iter().enumerate() {
            palettes.insert(
                if sff.version == 1 {
                    (-1, k as i32)
                } else {
                    (p.group, p.index)
                },
                p.data.clone(),
            );
        }
        for k in 1..=12 {
            if palettes.contains_key(&(1, k)) {
                continue;
            }
            if let Some(a) = pal_file(k) {
                palettes.insert((1, k), Arc::new(decode_act(&a)));
            }
        }
        let selected = over
            .clone()
            .or_else(|| fallback.clone())
            .or_else(|| palettes.get(&(1, 1)).map(|p| p.to_vec()));
        if let Some(sel) = selected {
            palettes.insert(
                if sff.version == 1 {
                    (1, 1)
                } else {
                    sff.palettes
                        .get(target.max(0) as usize)
                        .map(|p| (p.group, p.index))
                        .unwrap_or((1, 1))
                },
                Arc::new(sel),
            );
        }
    }
    let mut seen = std::collections::HashSet::with_capacity(sff.sprites.len());
    let unique: Vec<&ume_formats::sff::DecodedSprite> = sff
        .sprites
        .iter()
        .filter(|s| seen.insert((s.group, s.index)))
        .collect();
    let pal_of = |s: &ume_formats::sff::DecodedSprite| -> Option<&[u8]> {
        let paletteless = s.palette.is_none() && s.rgba.is_none();
        if paletteless {
            fallback.as_deref()
        } else if overrides_palette(s) {
            over.as_deref()
        } else {
            None
        }
    };
    let (over_arc, fallback_arc) = (over.clone().map(Arc::new), fallback.clone().map(Arc::new));
    let draw_palette = |s: &ume_formats::sff::DecodedSprite| -> Option<Arc<Vec<u8>>> {
        let paletteless = s.palette.is_none() && s.rgba.is_none();
        if paletteless {
            fallback_arc.clone()
        } else if overrides_palette(s) {
            over_arc.clone()
        } else {
            s.palette.clone()
        }
    };
    let pixels_id = |s: &ume_formats::sff::DecodedSprite| {
        s.indexed
            .as_ref()
            .map(|p| Arc::as_ptr(p) as usize)
            .or_else(|| s.rgba.as_ref().map(|p| Arc::as_ptr(p) as usize))
    };
    let mut owners: HashMap<(usize, usize, u32, u32), usize> = HashMap::new();
    let mut owner_of = Vec::with_capacity(unique.len());
    for (i, s) in unique.iter().enumerate() {
        let shared = pixels_id(s).map(|px| {
            (
                px,
                pal_of(s)
                    .or(s.palette.as_deref().map(|v| v.as_slice()))
                    .map_or(0, |p| p.as_ptr() as usize),
                s.width,
                s.height,
            )
        });
        owner_of.push(match shared {
            Some(k) => *owners.entry(k).or_insert(i),
            None => i,
        });
    }
    let renders: Vec<usize> = (0..unique.len())
        .filter(|&i| {
            with_images
                && owner_of[i] == i
                && unique[i].width > 0
                && unique[i].height > 0
                && needs_image(unique[i])
        })
        .collect();
    let images = crate::perf::time("sff:rgba", || {
        ume_formats::par::map(&renders, |&i| {
            ImageData::new(
                unique[i].width,
                unique[i].height,
                sprite_to_rgba(unique[i], pal_of(unique[i])),
            )
        })
    });
    let image_of: HashMap<usize, Arc<ImageData>> = renders.into_iter().zip(images).collect();
    for (i, s) in unique.iter().enumerate() {
        let key = (s.group, s.index);
        let pixels = s
            .indexed
            .clone()
            .map(IndexPixels::Raw)
            .or_else(|| packed.get(&key).cloned().map(IndexPixels::Packed));
        if let Some(pixels) = pixels.filter(|_| with_images) {
            indexed.insert(
                key,
                IndexedSprite::new(s.width, s.height, pixels, shared_key(s), draw_palette(s)),
            );
        }
        let image = if with_images && s.width > 0 && s.height > 0 {
            image_of.get(&owner_of[i]).cloned()
        } else {
            None
        };
        sprites.insert(
            key,
            Sprite {
                image,
                width: s.width as f32,
                height: s.height as f32,
                axis_x: s.axis_x as f32,
                axis_y: s.axis_y as f32,
                scale: 1.0,
            },
        );
    }
    SpriteTables {
        sprites,
        palettes,
        indexed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_formats::sff::DecodedSprite;

    fn sprite(group: i32, indexed: bool, rgba: bool) -> DecodedSprite {
        DecodedSprite {
            group,
            index: 0,
            axis_x: 0,
            axis_y: 0,
            width: 2,
            height: 2,
            indexed: indexed.then(|| Arc::new(vec![1; 4])),
            rgba: rgba.then(|| Arc::new(vec![9; 16])),
            palette: None,
            palette_index: 0,
        }
    }

    #[test]
    fn a_sprite_that_was_not_decoded_costs_no_pixels() {
        let sff = DecodedSff {
            version: 2,
            sprites: vec![
                sprite(0, false, false),
                sprite(1, true, false),
                sprite(2, false, true),
                sprite(9000, true, false),
            ],
            palettes: vec![],
        };
        let tables = sprite_tables(&sff, &HashMap::new(), &[], 1, true);
        let pixels = |group: i32| {
            tables.sprites[&(group, 0)]
                .image
                .as_ref()
                .map(|image| image.rgba().len())
        };
        assert_eq!(
            pixels(0),
            None,
            "a blank picture of every skipped sprite is what froze the select screen"
        );
        assert_eq!((pixels(2), pixels(9000)), (Some(16), Some(16)));
        assert!(tables.indexed.contains_key(&(1, 0)));
        assert_eq!(tables.sprites[&(0, 0)].width, 2.0, "its size stays known");
    }
}
