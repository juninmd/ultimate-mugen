use crate::convert::Bundle;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use ume_formats::png::decode_png;
use ume_formats::png_encode::{encode_palette_png, encode_rgba_png};
use ume_native::exact::{ExactAnim, ExactFrame, PackMeta, SpriteMeta, META};

pub const KEY: &str = "mugenCrops";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Crop {
    from: i32,
    frames: Vec<i32>,
    to: i32,
    #[serde(default)]
    x: Option<[i32; 2]>,
    #[serde(default)]
    tail: Option<u32>,
    #[serde(default)]
    axis: Option<i32>,
    anim: i32,
    ticks: i32,
    #[serde(default)]
    blend: String,
    #[serde(default)]
    clsn1: Vec<[f32; 4]>,
}

fn columns(c: &Crop, s: &SpriteMeta) -> Result<(usize, usize), String> {
    let width = s.size[0] as i32;
    let (l, r) = match (c.x, c.tail) {
        (Some([l, r]), None) => (l + s.axis[0], r + s.axis[0]),
        (None, Some(n)) => (width - n as i32, width),
        _ => return Err(format!("{KEY}: anim {} needs either `x` or `tail`", c.anim)),
    };
    let (l, r) = (l.clamp(0, width), r.clamp(0, width));
    if l >= r {
        return Err(format!(
            "{KEY}: {},{} has no pixels in the range of anim {}",
            s.g, s.i, c.anim
        ));
    }
    Ok((l as usize, r as usize))
}

fn cut<T: Copy>(px: &[T], stride: usize, l: usize, r: usize) -> Vec<T> {
    px.chunks_exact(stride)
        .flat_map(|row| row[l..r].iter().copied())
        .collect()
}

fn crop_png(bytes: &[u8], l: usize, r: usize) -> Result<Vec<u8>, String> {
    let png = decode_png(bytes)?;
    let (w, h) = (png.width as usize, png.height as usize);
    if let (Some(px), Some(pal)) = (&png.indexed, &png.palette) {
        let pal: Vec<[u8; 4]> = pal
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
        return Ok(encode_palette_png(r - l, h, &cut(px, w, l, r), &pal, 9));
    }
    let px = png.rgba.ok_or("sprite has no pixels")?;
    Ok(encode_rgba_png(r - l, h, &cut(&px, w * 4, l * 4, r * 4), 9))
}

pub fn apply(bundle: &mut Bundle, extra: &mut Map<String, Value>) -> Result<bool, String> {
    let Some(raw) = extra.remove(KEY) else {
        return Ok(false);
    };
    let crops: Vec<Crop> = serde_json::from_value(raw).map_err(|e| format!("{KEY}: {e}"))?;
    let slot = bundle
        .files
        .iter()
        .position(|(n, _)| n == META)
        .ok_or("the bundle has no sprite pack")?;
    let mut meta: PackMeta =
        serde_json::from_slice(&bundle.files[slot].1).map_err(|e| e.to_string())?;
    let (mut anims, mut sprites) = (Map::new(), vec![]);
    for c in &crops {
        if meta.sff.sprites.iter().any(|s| s.g == c.to) {
            return Err(format!("{KEY}: sprite group {} already exists", c.to));
        }
        let mut anim = ExactAnim::default();
        for (k, &i) in c.frames.iter().enumerate() {
            let src = meta
                .sff
                .sprites
                .iter()
                .find(|s| (s.g, s.i) == (c.from, i))
                .cloned()
                .ok_or_else(|| format!("{KEY}: no sprite {},{i}", c.from))?;
            let (l, r) = columns(c, &src)?;
            let file = src
                .file
                .as_ref()
                .and_then(|f| bundle.files.iter().find(|(n, _)| n == f))
                .ok_or_else(|| format!("{KEY}: sprite {},{i} has no image", c.from))?;
            let name = format!("s{}_{k}.png", c.to);
            let bytes = crop_png(&file.1, l, r)?;
            let axis = c.axis.map_or(0, |a| src.axis[0] + a - l as i32);
            meta.sff.sprites.push(SpriteMeta {
                g: c.to,
                i: k as i32,
                axis: [axis, src.axis[1]],
                size: [(r - l) as u32, src.size[1]],
                file: Some(name.clone()),
                detail: None,
                ..src
            });
            bundle.files.push((name, bytes));
            sprites.push(json!([c.to, k]));
            anim.frames.push(ExactFrame {
                g: c.to,
                i: k as i32,
                t: c.ticks,
                blend: c.blend.clone(),
                clsn1: c.clsn1.clone(),
                ..Default::default()
            });
        }
        anims.insert(
            c.anim.to_string(),
            serde_json::to_value(&anim).map_err(|e| e.to_string())?,
        );
    }
    bundle.files[slot].1 = serde_json::to_vec(&meta).map_err(|e| e.to_string())?;
    let mugen = bundle
        .json
        .get_mut("mugen")
        .and_then(Value::as_object_mut)
        .ok_or("the fighter has no `mugen` block")?;
    let all = mugen
        .get_mut("anims")
        .and_then(Value::as_object_mut)
        .ok_or("the `mugen` block has no anims")?;
    if let Some(taken) = anims.keys().find(|k| all.contains_key(*k)) {
        return Err(format!("{KEY}: animation {taken} already exists"));
    }
    let ids: Vec<Value> = crops.iter().map(|c| json!(c.anim)).collect();
    all.extend(anims);
    crate::additions::note(mugen, "anims", ids);
    crate::additions::note(mugen, "sprites", sprites);
    Ok(true)
}
