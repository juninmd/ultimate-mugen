use super::ability_spec::FormSpec;
use super::awakening::AwakeningSpec;
use super::types::NativeChar;
use serde_json::{json, Value};

const EXTRA_ATTACK: f32 = 1.1;
const EXTRA_DEFENSE: f32 = 1.05;
const FORM_COST: f32 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtraForm {
    pub name: &'static str,
    pub color: &'static str,
    pub accent: &'static str,
}

fn link_available(id: &str) -> bool {
    super::lookup::find_native(id).is_some()
}

pub fn own_forms(nc: &NativeChar) -> usize {
    let listed = nc.abilities.as_ref().map_or(0, |abilities| {
        abilities.forms.iter().filter(|form| form.character.as_deref().is_none_or(link_available)).count()
    });
    if listed == 0 { usize::from(nc.form.is_some()) } else { listed }
}

fn painted(last: Option<&Value>, extra: &ExtraForm) -> Value {
    let mut colors = last.and_then(|palette| palette.get("colors").unwrap_or(palette).as_object()).cloned().unwrap_or_default();
    for (part, color) in [("hair", extra.color), ("aura", extra.color), ("energy", extra.color), ("eye", extra.accent), ("trim", extra.accent)] {
        colors.insert(part.into(), color.into());
    }
    json!({ "colors": colors })
}

fn after(last: Option<&FormSpec>, extra: &ExtraForm, number: usize) -> FormSpec {
    let linked = last.filter(|form| form.character.as_deref().is_some_and(link_available));
    let keeps_moves = last.filter(|form| form.replace_moves);
    let emblem = last.and_then(|form| form.awakening.as_ref()).cloned().unwrap_or_default();
    FormSpec {
        id: format!("extra_{number}"),
        name: extra.name.into(),
        cost: Some(FORM_COST),
        attack: Some(linked.and_then(|form| form.attack).unwrap_or(1.0) * EXTRA_ATTACK),
        defense: Some(linked.and_then(|form| form.defense).unwrap_or(1.0) * EXTRA_DEFENSE),
        palette: Some(painted(last.and_then(|form| form.palette.as_ref()), extra)),
        parts: None,
        character: linked.and_then(|form| form.character.clone()),
        character_form: linked.map_or(0, |form| form.character_form),
        awakening: Some(AwakeningSpec { color: Some(extra.color.into()), accent: Some(extra.accent.into()), ..emblem }),
        moves: keeps_moves.map(|form| form.moves.clone()).unwrap_or_default(),
        replace_moves: keeps_moves.is_some(),
    }
}

fn first_named(name: &str) -> FormSpec {
    FormSpec {
        id: "own".into(),
        name: name.into(),
        cost: None,
        attack: None,
        defense: None,
        palette: None,
        parts: None,
        character: None,
        character_form: 0,
        awakening: None,
        moves: vec![],
        replace_moves: false,
    }
}

pub fn add_forms(nc: &mut NativeChar, extras: &[ExtraForm]) {
    if extras.is_empty() {
        return;
    }
    let own = nc.form.clone();
    let forms = &mut nc.abilities.get_or_insert_with(Default::default).forms;
    if let Some(name) = own.filter(|_| forms.is_empty()) {
        forms.push(first_named(&name));
    }
    for extra in extras {
        let next = after(forms.last(), extra, forms.len() + 1);
        forms.push(next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRAS: [ExtraForm; 2] = [
        ExtraForm { name: "One", color: "#112233", accent: "#445566" },
        ExtraForm { name: "Two", color: "#778899", accent: "#aabbcc" },
    ];

    fn fighter(extra: Value) -> NativeChar {
        let mut json = json!({"format": "umf/2", "id": "x", "name": "X", "series": "", "author": "", "color": "#102030", "art": {"type": "sprites"}, "anims": {}, "moves": []});
        json.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        serde_json::from_value(json).unwrap()
    }

    fn names(nc: &NativeChar) -> Vec<&str> {
        nc.abilities.as_ref().unwrap().forms.iter().map(|form| form.name.as_str()).collect()
    }

    #[test]
    fn the_new_forms_come_after_the_fighters_own() {
        let mut listed = fighter(json!({"abilities": {"forms": [{"id": "a", "name": "Own"}]}}));
        assert_eq!(own_forms(&listed), 1);
        add_forms(&mut listed, &EXTRAS);
        assert_eq!(names(&listed), ["Own", "One", "Two"]);
        let mut single = fighter(json!({"form": "Older"}));
        assert_eq!(own_forms(&single), 1);
        add_forms(&mut single, &EXTRAS);
        assert_eq!(names(&single), ["Older", "One", "Two"]);
        let mut plain = fighter(json!({}));
        assert_eq!(own_forms(&plain), 0);
        add_forms(&mut plain, &EXTRAS);
        assert_eq!(names(&plain), ["One", "Two"]);
    }

    #[test]
    fn a_new_form_keeps_the_look_and_the_body_of_the_one_before_it() {
        let mut other = fighter(json!({}));
        other.id = "extra_forms_test_other".into();
        crate::register_native(std::sync::Arc::new(other));
        let own = json!({"id": "a", "name": "Own", "attack": 2.0, "character": "extra_forms_test_other", "characterForm": 2, "palette": {"colors": {"skin": "#010203"}}, "awakening": {"emblem": "moon"}});
        let mut nc = fighter(json!({"abilities": {"forms": [own]}}));
        add_forms(&mut nc, &EXTRAS);
        let last = &nc.abilities.as_ref().unwrap().forms[2];
        assert_eq!((last.character.as_deref(), last.character_form), (Some("extra_forms_test_other"), 2));
        assert!((last.attack.unwrap() - 2.0 * EXTRA_ATTACK * EXTRA_ATTACK).abs() < 1e-4);
        let colors = &last.palette.as_ref().unwrap()["colors"];
        assert_eq!((colors["skin"].as_str(), colors["hair"].as_str(), colors["eye"].as_str()), (Some("#010203"), Some("#778899"), Some("#aabbcc")));
        let look = last.awakening.as_ref().unwrap();
        assert_eq!((look.emblem.as_deref(), look.color.as_deref()), (Some("moon"), Some("#778899")));
    }

    #[test]
    fn a_form_linked_to_a_missing_fighter_does_not_plant_the_link_in_the_new_forms() {
        let own = json!({"id": "a", "name": "Own", "attack": 2.0, "character": "extra_forms_test_missing"});
        let mut nc = fighter(json!({"abilities": {"forms": [own]}}));
        assert_eq!(own_forms(&nc), 0);
        add_forms(&mut nc, &EXTRAS);
        let forms = &nc.abilities.as_ref().unwrap().forms;
        assert!(forms[1..].iter().all(|form| form.character.is_none()));
        assert!(forms[1].attack.unwrap() > 1.0);
    }

    #[test]
    fn moves_that_replaced_the_kit_stay_in_the_new_forms() {
        let own = json!({"id": "a", "name": "Own", "replaceMoves": true, "moves": [{"id": "m", "name": "M", "input": "~D, DF, F, x", "kind": "special", "anim": "punch"}]});
        let mut nc = fighter(json!({"abilities": {"forms": [own]}}));
        add_forms(&mut nc, &EXTRAS);
        assert!(nc.abilities.unwrap().forms.iter().all(|form| form.replace_moves && form.moves.len() == 1));
    }
}
