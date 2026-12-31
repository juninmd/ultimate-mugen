use serde_json::{Map, Value};

const FILE: &str = "time_attack.json";

fn table() -> Map<String, Value> {
    crate::storage::read(FILE)
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

pub fn load_best_ms(fighter: &str) -> Option<u64> {
    table().get(fighter).and_then(Value::as_u64)
}

pub fn save_best_ms(fighter: &str, ms: u64) {
    let mut t = table();
    let best = load_best_ms(fighter).map_or(ms, |cur| cur.min(ms));
    t.insert(fighter.to_string(), Value::from(best));
    crate::storage::write(FILE, &Value::Object(t).to_string());
}
