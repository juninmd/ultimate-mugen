use super::LeagueState;

const FILE: &str = "league.json";

pub fn load() -> LeagueState {
    crate::storage::read(FILE)
        .and_then(|text| serde_json::from_str::<LeagueState>(&text).ok())
        .unwrap_or_default()
}

pub fn save(state: &LeagueState) {
    if let Ok(text) = serde_json::to_string(state) {
        crate::storage::write(FILE, &text);
    }
}
