use super::Rivalries;

const FILE: &str = "nemesis.json";

impl Rivalries {
    pub fn load() -> Rivalries {
        crate::storage::read(FILE).map_or_else(Rivalries::default, |text| Rivalries::parse(&text))
    }

    pub(super) fn parse(text: &str) -> Rivalries {
        let mut kept: Rivalries = serde_json::from_str(text).unwrap_or_default();
        kept.list.retain(|nemesis| !nemesis.id.is_empty() && !nemesis.name.is_empty());
        kept
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            crate::storage::write(FILE, &json);
        }
    }
}
