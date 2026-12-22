use super::tests::{built_in, original_ids};
use std::collections::BTreeMap;

#[test]
fn every_built_in_fighter_has_a_country_nobody_else_uses() {
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for id in original_ids() {
        let country = built_in(&id).country.to_lowercase();
        assert!(crate::flag::design(&country).is_some(), "{id}: no flag {country}");
        if let Some(other) = seen.insert(country.clone(), id.clone()) {
            panic!("{id} and {other} share country {country}");
        }
    }
}
