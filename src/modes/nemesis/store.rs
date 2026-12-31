use super::{Nemesis, Rivalries, GRUDGE_LEVELS, MOST_KEPT, MOST_SCARS};

const FILE: &str = "nemesis.json";

impl Rivalries {
    pub fn load() -> Rivalries {
        crate::storage::read(FILE).map_or_else(Rivalries::default, |text| Rivalries::parse(&text))
    }

    pub(super) fn parse(text: &str) -> Rivalries {
        let file: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let list = file["list"].as_array().cloned().unwrap_or_default();
        let sound = |nemesis: &Nemesis| !nemesis.id.is_empty() && !nemesis.name.is_empty();
        let list = list
            .into_iter()
            .filter_map(|entry| serde_json::from_value::<Nemesis>(entry).ok())
            .filter(sound);
        let bounded = |nemesis: Nemesis| Nemesis {
            level: nemesis.level.clamp(1, GRUDGE_LEVELS),
            scars: nemesis.scars.clamp(1, MOST_SCARS),
            ..nemesis
        };
        Rivalries {
            list: list.map(bounded).take(MOST_KEPT).collect(),
        }
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            crate::storage::write(FILE, &json);
        }
    }
}
