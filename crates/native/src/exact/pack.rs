use super::detail::{densities, sharpest, Detail};
use super::shared::{self, Pixels};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use ume_formats::png::decode_png;
use ume_formats::png_encode::{encode_palette_png, encode_rgba_png};
use ume_formats::sff::{DecodedSff, DecodedSprite, Palette};

pub const META: &str = "meta.json";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PackMeta {
    pub sff: SffMeta,
    #[serde(default)]
    pub sounds: Vec<[i32; 2]>,
    #[serde(default)]
    pub acts: Vec<usize>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SffMeta {
    pub version: u8,
    #[serde(default)]
    pub palettes: Vec<[i32; 2]>,
    pub sprites: Vec<SpriteMeta>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SpriteMeta {
    pub g: i32,
    pub i: i32,
    pub axis: [i32; 2],
    pub size: [u32; 2],
    #[serde(default = "no_palette", skip_serializing_if = "is_no_palette")]
    pub pal: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub rgba: bool,
    #[serde(default, rename = "noPalette", skip_serializing_if = "is_false")]
    pub no_palette: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Detail>,
}

fn no_palette() -> i32 {
    -1
}

fn is_no_palette(v: &i32) -> bool {
    *v == -1
}

fn is_false(v: &bool) -> bool {
    !*v
}

pub fn act_name(k: usize) -> String {
    format!("pal{k}.act")
}

pub fn palette_name(k: usize) -> String {
    format!("sffpal_{k}.png")
}

pub fn sound_name(g: i32, i: i32) -> String {
    format!("snd_{g}_{i}.wav")
}

fn ogg_name(g: i32, i: i32) -> String {
    format!("snd_{g}_{i}.ogg")
}

fn sprite_png(s: &DecodedSprite) -> Option<(Vec<u8>, bool, bool)> {
    let (w, h) = (s.width as usize, s.height as usize);
    if w == 0 || h == 0 {
        return None;
    }
    if let Some(px) = &s.indexed {
        let pal: Vec<[u8; 4]> = match &s.palette {
            Some(p) => (0..256)
                .map(|k| std::array::from_fn(|c| p.get(k * 4 + c).copied().unwrap_or(0)))
                .collect(),
            None => vec![[0, 0, 0, 255]; 256],
        };
        return Some((
            encode_palette_png(w, h, px, &pal, 9),
            false,
            s.palette.is_none(),
        ));
    }
    s.rgba
        .as_ref()
        .map(|px| (encode_rgba_png(w, h, px, 9), true, false))
}

pub fn encode_pack(
    sff: &DecodedSff,
    sounds: &HashMap<(i32, i32), Vec<u8>>,
    acts: &[Option<Vec<u8>>],
) -> (PackMeta, Vec<(String, Vec<u8>)>) {
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    let mut by_bytes: HashMap<Vec<u8>, String> = HashMap::new();
    let mut seen = HashSet::new();
    let encoded = ume_formats::par::map(&sff.sprites, |s| sprite_png(s));
    let sprites = sff
        .sprites
        .iter()
        .zip(encoded)
        .map(|(s, png)| {
            let mut meta = SpriteMeta {
                g: s.group,
                i: s.index,
                axis: [s.axis_x, s.axis_y],
                size: [s.width, s.height],
                pal: s.palette_index,
                ..Default::default()
            };
            if let (true, Some((bytes, rgba, no_palette))) = (seen.insert((s.group, s.index)), png)
            {
                let name = by_bytes.entry(bytes.clone()).or_insert_with(|| {
                    let name = format!("s{}_{}.png", s.group, s.index);
                    files.push((name.clone(), bytes));
                    name
                });
                meta.file = Some(name.clone());
                meta.rgba = rgba;
                meta.no_palette = no_palette;
            }
            meta
        })
        .collect();
    for (k, p) in sff.palettes.iter().enumerate() {
        let mut rgba = p.data.to_vec();
        rgba.resize(1024, 0);
        files.push((palette_name(k), encode_rgba_png(16, 16, &rgba, 9)));
    }
    let mut keys: Vec<_> = sounds.keys().copied().collect();
    keys.sort_unstable();
    for &(g, i) in &keys {
        files.push((sound_name(g, i), sounds[&(g, i)].clone()));
    }
    let mut act_list = vec![];
    for (k, act) in acts.iter().enumerate() {
        if let Some(bytes) = act {
            files.push((act_name(k + 1), bytes.clone()));
            act_list.push(k + 1);
        }
    }
    let meta = PackMeta {
        sff: SffMeta {
            version: sff.version,
            palettes: sff.palettes.iter().map(|p| [p.group, p.index]).collect(),
            sprites,
        },
        sounds: keys.iter().map(|&(g, i)| [g, i]).collect(),
        acts: act_list,
    };
    (meta, files)
}

pub struct DecodedPack {
    pub sff: DecodedSff,
    pub sounds: HashMap<(i32, i32), Vec<u8>>,
    pub acts: Vec<Option<Vec<u8>>>,
    pub packed: HashMap<(i32, i32), Arc<Vec<u8>>>,
    pub densities: HashMap<(i32, i32), u32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Art {
    Now,
    OnDraw,
}

type Unpacked = (DecodedSprite, Option<Arc<Vec<u8>>>);

fn unpack_sprite(m: &SpriteMeta, file: Option<&Arc<Vec<u8>>>, art: Art) -> Unpacked {
    let waits = art == Art::OnDraw && !m.rgba && m.g != 9000;
    match file.and_then(|file| Some((file, shared::palette(file).filter(|_| waits)?))) {
        Some((file, palette)) => (
            sprite_of(
                m,
                Pixels {
                    palette: Some(palette),
                    ..Default::default()
                },
            ),
            Some(shared::same_file(file)),
        ),
        None => (
            sprite_of(
                m,
                file.map(|file| shared::decode(file, m.rgba))
                    .unwrap_or_default(),
            ),
            None,
        ),
    }
}

fn sprite_of(
    m: &SpriteMeta,
    Pixels {
        indexed,
        rgba,
        palette,
    }: Pixels,
) -> DecodedSprite {
    let palette = palette.filter(|_| !m.no_palette);
    DecodedSprite {
        group: m.g,
        index: m.i,
        axis_x: m.axis[0],
        axis_y: m.axis[1],
        width: m.size[0],
        height: m.size[1],
        indexed,
        rgba,
        palette,
        palette_index: m.pal,
    }
}

fn palettes_of(sprites: &[SpriteMeta], wanted: &HashSet<(i32, i32)>) -> HashSet<i32> {
    sprites
        .iter()
        .filter(|s| wanted.contains(&(s.g, s.i)))
        .map(|s| s.pal)
        .chain([0])
        .collect()
}

pub fn decode_pack(
    meta: &PackMeta,
    read: &(dyn Fn(&str) -> Option<Arc<Vec<u8>>> + Sync),
    wanted: Option<&HashSet<(i32, i32)>>,
    with_sounds: bool,
) -> DecodedPack {
    unpack(meta, read, wanted, Art::Now, with_sounds)
}

pub fn unpack(
    meta: &PackMeta,
    read: &(dyn Fn(&str) -> Option<Arc<Vec<u8>>> + Sync),
    wanted: Option<&HashSet<(i32, i32)>>,
    art: Art,
    with_sounds: bool,
) -> DecodedPack {
    let blank = Arc::new(vec![0; 1024]);
    let needed = wanted.map(|wanted| palettes_of(&meta.sff.sprites, wanted));
    let palettes: Vec<Palette> = meta
        .sff
        .palettes
        .iter()
        .enumerate()
        .map(|(k, [group, index])| {
            let stored = needed
                .as_ref()
                .is_none_or(|needed| *group == 1 || needed.contains(&(k as i32)))
                .then(|| read(&palette_name(k)))
                .flatten();
            Palette {
                group: *group,
                index: *index,
                data: stored
                    .and_then(|b| decode_png(&b).ok()?.rgba)
                    .map_or_else(|| blank.clone(), Arc::new),
            }
        })
        .collect();
    let pictures: Vec<SpriteMeta> = meta.sff.sprites.iter().map(sharpest).collect();
    let mut cache: BTreeMap<&str, Option<Arc<Vec<u8>>>> = BTreeMap::new();
    for m in &pictures {
        if let Some(f) = &m.file {
            if wanted.is_none_or(|w| w.contains(&(m.g, m.i))) {
                cache.entry(f.as_str()).or_insert_with(|| read(f));
            }
        }
    }
    shared::forget_the_dead();
    let unpacked = ume_formats::par::map(&pictures, |m| {
        unpack_sprite(
            m,
            m.file
                .as_deref()
                .and_then(|f| cache.get(f))
                .and_then(Option::as_ref),
            art,
        )
    });
    let mut packed = HashMap::new();
    let mut sprites = Vec::with_capacity(unpacked.len());
    for (sprite, file) in unpacked {
        if let Some(file) = file {
            packed.entry((sprite.group, sprite.index)).or_insert(file);
        }
        sprites.push(sprite);
    }
    let sounds = meta
        .sounds
        .iter()
        .filter(|_| with_sounds)
        .filter_map(|&[g, i]| {
            Some((
                (g, i),
                read(&sound_name(g, i))
                    .or_else(|| read(&ogg_name(g, i)))?
                    .to_vec(),
            ))
        })
        .collect();
    let mut acts = vec![None; 12];
    for &k in &meta.acts {
        if let Some(slot) = k.checked_sub(1).and_then(|i| acts.get_mut(i)) {
            *slot = read(&act_name(k)).map(|b| b.to_vec());
        }
    }
    DecodedPack {
        sff: DecodedSff {
            version: meta.sff.version,
            sprites,
            palettes,
        },
        sounds,
        acts,
        packed,
        densities: densities(&meta.sff.sprites),
    }
}
