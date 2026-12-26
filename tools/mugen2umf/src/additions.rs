use crate::convert::Bundle;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use ume_engine::cns::parse_cmd;
use ume_native::exact::{ExactAnim, PackMeta, META};

const ACT_BYTES: usize = 768;
const ACT_SLOTS: usize = 12;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recolor {
    from: usize,
    colors: BTreeMap<u8, String>,
}

fn block(bundle: &mut Bundle) -> Result<&mut Map<String, Value>, String> {
    let block = bundle.json.get_mut("mugen").and_then(Value::as_object_mut);
    block.ok_or_else(|| "the fighter has no `mugen` block".into())
}

pub fn note(mugen: &mut Map<String, Value>, kind: &str, items: Vec<Value>) {
    if items.is_empty() {
        return;
    }
    let added = mugen.entry("added").or_insert_with(|| json!({}));
    if let Some(list) = added
        .as_object_mut()
        .map(|a| a.entry(kind).or_insert_with(|| json!([])))
    {
        if let Some(list) = list.as_array_mut() {
            list.extend(items);
        }
    }
}

fn parse<T: serde::de::DeserializeOwned>(key: &str, raw: Value) -> Result<T, String> {
    serde_json::from_value(raw).map_err(|e| format!("{key}: {e}"))
}

fn constants(bundle: &mut Bundle, key: &str, raw: Value) -> Result<(), String> {
    let values: BTreeMap<String, f64> = parse(key, raw)?;
    block(bundle)?.insert("constants".into(), json!(values));
    Ok(())
}

fn retired(bundle: &mut Bundle, key: &str, raw: Value) -> Result<(), String> {
    let names: Vec<String> = parse(key, raw)?;
    let mugen = block(bundle)?;
    let cmd = mugen
        .get("cmd")
        .and_then(|cmd| cmd.get("text"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (known, _) = parse_cmd(cmd);
    if let Some(unknown) = names
        .iter()
        .find(|name| !known.iter().any(|c| c.name.eq_ignore_ascii_case(name)))
    {
        return Err(format!("{key}: the .cmd has no command {unknown}"));
    }
    mugen.insert("retired".into(), json!(names));
    Ok(())
}

fn scale(bundle: &mut Bundle, key: &str, raw: Value) -> Result<(), String> {
    let value: f64 = parse(key, raw)?;
    if !(0.25..=4.0).contains(&value) {
        return Err(format!("{key}: {value} is out of 0.25 to 4"));
    }
    block(bundle)?.insert("scale".into(), json!(value));
    Ok(())
}

fn anims(bundle: &mut Bundle, key: &str, raw: Value) -> Result<(), String> {
    let new: BTreeMap<i32, ExactAnim> = parse(key, raw)?;
    let mugen = block(bundle)?;
    let all = mugen
        .get_mut("anims")
        .and_then(Value::as_object_mut)
        .ok_or("the `mugen` block has no anims")?;
    if let Some(taken) = new.keys().find(|id| all.contains_key(&id.to_string())) {
        return Err(format!("{key}: animation {taken} already exists"));
    }
    for (id, anim) in &new {
        all.insert(
            id.to_string(),
            serde_json::to_value(anim).map_err(|e| e.to_string())?,
        );
    }
    note(mugen, "anims", new.keys().map(|id| json!(id)).collect());
    Ok(())
}

fn rgb(raw: &str) -> Option<[u8; 3]> {
    let hex = raw.trim_start_matches('#');
    let value = u32::from_str_radix(hex, 16)
        .ok()
        .filter(|_| hex.len() == 6)?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn recolored(act: &[u8], recolor: &Recolor) -> Result<Vec<u8>, String> {
    let mut act = act.to_vec();
    if act.len() < ACT_BYTES {
        return Err(format!("palette {} is too short", recolor.from));
    }
    for (index, color) in &recolor.colors {
        let color = rgb(color).ok_or_else(|| format!("bad color {color}"))?;
        let at = ACT_BYTES - 3 * (usize::from(*index) + 1);
        act[at..at + 3].copy_from_slice(&color);
    }
    Ok(act)
}

fn palettes(bundle: &mut Bundle, key: &str, raw: Value) -> Result<(), String> {
    let new: BTreeMap<usize, Recolor> = parse(key, raw)?;
    let slot = bundle
        .files
        .iter()
        .position(|(name, _)| name == META)
        .ok_or("the bundle has no sprite pack")?;
    let mut meta: PackMeta =
        serde_json::from_slice(&bundle.files[slot].1).map_err(|e| e.to_string())?;
    for (id, recolor) in &new {
        if !(1..=ACT_SLOTS).contains(id) || meta.acts.contains(id) {
            return Err(format!(
                "{key}: palette {id} is taken or out of 1 to {ACT_SLOTS}"
            ));
        }
        let source = format!("pal{}.act", recolor.from);
        let act = bundle
            .files
            .iter()
            .find(|(name, _)| *name == source)
            .ok_or_else(|| format!("{key}: no palette {}", recolor.from))?;
        let act = recolored(&act.1, recolor).map_err(|e| format!("{key}: {e}"))?;
        bundle.files.push((format!("pal{id}.act"), act));
        meta.acts.push(*id);
    }
    bundle.files[slot].1 = serde_json::to_vec(&meta).map_err(|e| e.to_string())?;
    note(
        block(bundle)?,
        "palettes",
        new.keys().map(|id| json!(id)).collect(),
    );
    Ok(())
}

type Step = fn(&mut Bundle, &str, Value) -> Result<(), String>;
const STEPS: [(&str, Step); 5] = [
    ("mugenScale", scale),
    ("mugenConstants", constants),
    ("mugenRetired", retired),
    ("mugenAnims", anims),
    ("mugenPalettes", palettes),
];

pub fn apply(
    bundle: &mut Bundle,
    extra: &mut Map<String, Value>,
) -> Result<Vec<&'static str>, String> {
    let mut applied = vec![];
    for (key, step) in STEPS {
        if let Some(raw) = extra.remove(key) {
            step(bundle, key, raw)?;
            applied.push(key);
        }
    }
    Ok(applied)
}
