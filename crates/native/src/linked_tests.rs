use crate::{compile_native, find_native, parse_char, register_native, NativeChar};
use std::sync::Arc;

fn fighter(id: &str, links: &[&str]) -> NativeChar {
    let forms: Vec<_> = links
        .iter()
        .map(|link| serde_json::json!({ "id": link, "name": link, "character": link }))
        .collect();
    let lines: Vec<_> = links
        .iter()
        .map(|link| serde_json::json!({ "en": link }))
        .collect();
    let json = serde_json::json!({
        "format": "umf/2", "id": id, "name": id, "author": "test", "description": "", "series": "", "color": "#ffffff",
        "stats": {}, "art": { "type": "pixel" }, "anims": {}, "moves": [],
        "abilities": { "forms": forms }, "speech": { "transform": lines }
    });
    parse_char(&json.to_string()).unwrap()
}

#[test]
fn a_form_whose_fighter_is_not_installed_leaves_the_list_with_its_line() {
    register_native(Arc::new(fighter("linked_here", &[])));
    let def = compile_native(
        &fighter("linked_hero", &["linked_missing", "linked_here"]),
        1,
        false,
    );
    assert_eq!(
        def.forms
            .iter()
            .map(|form| form.name.as_str())
            .collect::<Vec<_>>(),
        ["linked_here"]
    );
    assert_eq!(def.speech.transform.len(), 1);
    assert_eq!(def.forms[0].target.as_ref().unwrap().id, "umf:linked_here");
}

#[test]
fn fighters_that_link_to_each_other_share_one_body() {
    register_native(Arc::new(fighter("linked_a", &["linked_b"])));
    register_native(Arc::new(fighter("linked_b", &["linked_a"])));
    let of = |id: &str| compile_native(&find_native(id).unwrap(), 1, false);
    let (first, again) = (of("linked_a"), of("linked_a"));
    let (one, two) = (
        first.forms[0].target.as_ref().unwrap(),
        again.forms[0].target.as_ref().unwrap(),
    );
    assert!(Arc::ptr_eq(one, two), "the same art is not built twice");
    assert!(one.forms.is_empty(), "the body carries no links of its own");
    assert_eq!(of("linked_b").forms.len(), 1);
}
