use super::types::NativeChar;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ume_engine::awakening::{Aura, AwakeningLook, Emblem};

const WHITE: [u8; 3] = [255, 255, 255];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AwakeningSpec {
    #[serde(default)]
    pub element: Option<String>,
    #[serde(default)]
    pub emblem: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
}

fn aura(raw: &str) -> Option<Aura> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "fire" | "flame" => Some(Aura::Fire),
        "ice" | "frost" => Some(Aura::Ice),
        "lightning" | "electric" | "thunder" => Some(Aura::Lightning),
        "water" | "tidal" => Some(Aura::Water),
        "earth" | "stone" => Some(Aura::Earth),
        "wind" | "storm" => Some(Aura::Wind),
        "shadow" | "dark" => Some(Aura::Shadow),
        "light" | "ki" => Some(Aura::Light),
        _ => None,
    }
}

fn emblem(raw: &str) -> Option<Emblem> {
    serde_json::from_value(Value::String(raw.trim().to_ascii_lowercase())).ok()
}

fn rgb(raw: &str) -> Option<[u8; 3]> {
    let hex = raw.trim().trim_start_matches('#');
    let value = u32::from_str_radix(hex, 16)
        .ok()
        .filter(|_| hex.len() == 6)?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn resolve(nc: &NativeChar, layers: &[&AwakeningSpec]) -> Option<AwakeningLook> {
    let pick =
        |field: fn(&AwakeningSpec) -> Option<&str>| layers.iter().find_map(|layer| field(layer));
    let own_element = nc
        .profile
        .as_ref()
        .and_then(|profile| profile.element.as_deref());
    Some(AwakeningLook {
        aura: pick(|spec| spec.element.as_deref())
            .or(own_element)
            .and_then(aura)?,
        emblem: pick(|spec| spec.emblem.as_deref()).and_then(emblem),
        color: pick(|spec| spec.color.as_deref())
            .and_then(rgb)
            .or_else(|| rgb(&nc.color))
            .unwrap_or(WHITE),
        accent: pick(|spec| spec.accent.as_deref())
            .and_then(rgb)
            .unwrap_or(WHITE),
    })
}

pub(super) fn look(nc: &NativeChar) -> Option<AwakeningLook> {
    resolve(nc, nc.awakening.as_ref().as_slice())
}

pub(super) fn form_look(nc: &NativeChar, form: &AwakeningSpec) -> Option<AwakeningLook> {
    let layers: Vec<&AwakeningSpec> = std::iter::once(form).chain(nc.awakening.as_ref()).collect();
    resolve(nc, &layers)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter(extra: Value) -> NativeChar {
        let mut json = serde_json::json!({
            "format": "umf/2", "id": "x", "name": "X", "series": "", "author": "", "color": "#102030",
            "art": {"type": "sprites"}, "anims": {}, "moves": []
        });
        json.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn the_profile_element_is_enough_for_an_elemental_look() {
        let found = look(&fighter(serde_json::json!({"profile": {"element": "ki"}}))).unwrap();
        assert_eq!(
            (found.aura, found.emblem, found.color),
            (Aura::Light, None, [16, 32, 48])
        );
        assert_eq!(look(&fighter(serde_json::json!({}))), None);
    }

    #[test]
    fn a_form_changes_only_what_it_declares() {
        let nc = fighter(
            serde_json::json!({"awakening": {"element": "shadow", "emblem": "eclipse", "color": "#ff0000", "accent": "#00ff00"}}),
        );
        let form = AwakeningSpec {
            color: Some("#0000ff".into()),
            ..Default::default()
        };
        let found = form_look(&nc, &form).unwrap();
        assert_eq!(
            (found.aura, found.emblem),
            (Aura::Shadow, Some(Emblem::Eclipse))
        );
        assert_eq!((found.color, found.accent), ([0, 0, 255], [0, 255, 0]));
    }

    #[test]
    fn unknown_names_and_bad_colors_fall_back_instead_of_failing() {
        let nc = fighter(
            serde_json::json!({"awakening": {"element": "fire", "emblem": "nope", "color": "red", "accent": "#é1234"}}),
        );
        let found = look(&nc).unwrap();
        assert_eq!(
            (found.emblem, found.color, found.accent),
            (None, [16, 32, 48], WHITE)
        );
    }
}
