use serde::Deserialize;
use std::sync::Arc;
use ume_content::MODELS;

const DESCRIPTION: &str = "model.json";
const MODEL: &str = "model.glb";
const AWAKENED_MODEL: &str = "model_awakened.glb";
const PORTRAIT: &str = "model_portrait.png";
const DEFAULT_HEIGHT: f32 = 106.0;

pub(super) enum Bytes {
    Embedded(&'static [u8]),
    Packed(Arc<Vec<u8>>),
}

impl std::ops::Deref for Bytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Bytes::Embedded(bytes) => bytes,
            Bytes::Packed(bytes) => bytes,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Description {
    height: Option<f32>,
    awakened_height: Option<f32>,
}

pub(super) struct Spec {
    pub glb: Bytes,
    pub states: Bytes,
    pub height: f32,
}

fn embedded(character: &str) -> Option<&'static [(&'static str, &'static [u8])]> {
    MODELS
        .iter()
        .find(|(id, _)| *id == character)
        .map(|(_, files)| *files)
}

fn file(character: &str, name: &str) -> Option<Bytes> {
    let built_in =
        embedded(character).and_then(|files| files.iter().find(|(file, _)| *file == name));
    match built_in {
        Some((_, bytes)) => Some(Bytes::Embedded(bytes)),
        None => ume_native::sprite_pack_file(character, name).map(Bytes::Packed),
    }
}

pub(super) fn revision(character: &str) -> u64 {
    ume_native::sprite_pack_revision(character)
}

pub(super) fn exists(character: &str) -> bool {
    embedded(character).is_some() || ume_native::sprite_pack_file(character, DESCRIPTION).is_some()
}

pub(super) fn loaded(character: &str) -> bool {
    file(character, MODEL).is_some()
}

#[cfg(test)]
pub(super) fn has_awakened_model(character: &str) -> bool {
    file(character, AWAKENED_MODEL).is_some()
}

pub(super) fn portrait(character: &str) -> Option<Bytes> {
    file(character, PORTRAIT)
}

pub(super) fn spec(character: &str, awakened: bool) -> Option<Spec> {
    let states = file(character, DESCRIPTION)?;
    let about: Description = serde_json::from_slice(&states).ok()?;
    let height = about.height.unwrap_or(DEFAULT_HEIGHT);
    let transformed = awakened.then(|| file(character, AWAKENED_MODEL)).flatten();
    let height = if transformed.is_some() {
        about.awakened_height.unwrap_or(height)
    } else {
        height
    };
    let glb = match transformed {
        Some(glb) => glb,
        None => file(character, MODEL)?,
    };
    Some(Spec {
        glb,
        states,
        height,
    })
}
