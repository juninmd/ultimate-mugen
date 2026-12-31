use serde::{Deserialize, Serialize};

const FILE: &str = "usurper.json";
const LONGEST_ID: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usurper {
    pub id: String,
}

impl Usurper {
    pub fn load() -> Option<Usurper> {
        crate::storage::read(FILE).and_then(|text| Usurper::parse(&text))
    }

    fn parse(text: &str) -> Option<Usurper> {
        let read: Usurper = serde_json::from_str(text).ok()?;
        (!read.id.is_empty() && read.id.len() <= LONGEST_ID).then_some(read)
    }

    pub fn crown(id: &str) {
        Usurper { id: id.into() }.save();
    }

    pub fn dethrone() {
        Usurper::default().save();
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            crate::storage::write(FILE, &json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_damaged_throne_has_nobody_on_it() {
        assert_eq!(Usurper::parse("not json"), None);
        assert_eq!(
            Usurper::parse(&serde_json::to_string(&Usurper::default()).unwrap()),
            None
        );
        assert_eq!(
            Usurper::parse(&format!("{{\"id\":\"{}\"}}", "a".repeat(5000))),
            None
        );
        assert_eq!(
            Usurper::parse("{\"id\":\"hero\"}").map(|usurper| usurper.id),
            Some("hero".into())
        );
    }
}
