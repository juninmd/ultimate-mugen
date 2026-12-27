use super::types::NativeChar;

pub(super) fn element_of(nc: &NativeChar) -> &'static str {
    if let Some(element) = nc.element {
        return match element {
            ume_engine::element::Element::Fire => "fire",
            ume_engine::element::Element::Ice => "ice",
            ume_engine::element::Element::Lightning => "lightning",
            ume_engine::element::Element::Water => "water",
            ume_engine::element::Element::Earth => "earth",
            ume_engine::element::Element::Wind => "wind",
            ume_engine::element::Element::Neutral => "neutral",
        };
    }
    match nc
        .profile
        .as_ref()
        .and_then(|profile| profile.element.as_deref())
        .unwrap_or("neutral")
        .to_ascii_lowercase()
        .as_str()
    {
        "fire" | "flame" => "fire",
        "ice" | "frost" => "ice",
        "lightning" | "electric" | "thunder" => "lightning",
        "water" | "tidal" => "water",
        "earth" | "stone" => "earth",
        "wind" | "storm" => "wind",
        "shadow" | "dark" => "shadow",
        "light" => "light",
        "ki" => "ki",
        _ => "neutral",
    }
}

pub(super) fn element_words(element: &str) -> (&'static str, &'static str, &'static str) {
    match element {
        "fire" => ("Fire", "Fogo", "Fuego"),
        "ice" => ("Ice", "Gelo", "Hielo"),
        "lightning" => ("Lightning", "Raio", "Rayo"),
        "water" => ("Water", "Água", "Agua"),
        "earth" => ("Earth", "Terra", "Tierra"),
        "wind" => ("Wind", "Vento", "Viento"),
        "shadow" => ("Shadow", "Sombra", "Sombra"),
        "light" => ("Light", "Luz", "Luz"),
        "ki" => ("Ki", "Ki", "Ki"),
        _ => ("Energy", "Energia", "Energía"),
    }
}

pub(super) fn move_texts(name: &str, element: &str) -> (String, String, String, String) {
    let (en, _, _) = element_words(element);
    let special_name = format!("{name}: {en} Surge");
    let super_name = format!("{name}: {en} Overdrive");
    let special_desc = format!("An enhanced special that compresses {name}'s {en} power into a faster, harder-hitting burst.");
    let super_desc = format!("A full-meter finisher that surrounds {name} with {en} energy and unleashes it across the arena.");
    (special_name, super_name, special_desc, super_desc)
}
