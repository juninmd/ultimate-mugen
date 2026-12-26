use super::awakening;
use super::lerp;
use crate::gfx::Color;
use ume_engine::chardef::CharDef;
use ume_engine::fighter::Fighter;

const DEPTH: f32 = 0.3;

pub(super) fn plain(def: &CharDef, form: u8) -> [f32; 3] {
    if def.boss && form >= 3 {
        return [0.15, 0.92, 1.0];
    }
    if def.boss && form >= 2 {
        return [1.0, 0.78, 0.22];
    }
    let own = def.color.map(|channel| f32::from(channel) / 255.0);
    let peak = own.into_iter().fold(0.2, f32::max);
    own.map(|channel| lerp(channel / peak, 1.0, 0.18))
}

pub(crate) fn color_as(f: &Fighter, def: &CharDef, form: u8) -> [f32; 3] {
    awakening::color_as(f, form).unwrap_or_else(|| plain(def, form))
}

pub(crate) fn awakened_tint(color: [f32; 3], strength: f32) -> Color {
    let [r, g, b] = color.map(|channel| 1.0 + (channel - 1.0) * DEPTH * strength);
    Color::new(r, g, b, 1.0)
}
