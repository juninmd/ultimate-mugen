use super::SpriteMeta;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    pub file: String,
    pub density: u32,
}

const DENSEST: u32 = 4;

pub fn sharpest(m: &SpriteMeta) -> SpriteMeta {
    let Some(detail) = m
        .detail
        .as_ref()
        .filter(|detail| (2..=DENSEST).contains(&detail.density))
    else {
        return m.clone();
    };
    SpriteMeta {
        axis: m.axis.map(|at| at * detail.density as i32),
        size: m.size.map(|side| side * detail.density),
        file: Some(detail.file.clone()),
        ..m.clone()
    }
}

pub fn densities(sprites: &[SpriteMeta]) -> HashMap<(i32, i32), u32> {
    sprites
        .iter()
        .filter_map(|m| Some(((m.g, m.i), m.detail.as_ref()?.density)))
        .filter(|(_, density)| (2..=DENSEST).contains(density))
        .collect()
}

#[cfg(test)]
mod tests;
