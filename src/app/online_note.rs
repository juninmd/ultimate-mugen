use serde_json::{json, Value};

const MAX_NOTE: usize = 512;
const MAX_ID: usize = 64;

#[derive(Debug, PartialEq)]
pub(super) enum Note {
    Pick {
        fighter: String,
        ready: bool,
    },
    Go {
        fighters: [String; 2],
        stage: String,
    },
}

fn id(v: &Value) -> Option<String> {
    v.as_str()
        .filter(|s| !s.is_empty() && s.len() <= MAX_ID)
        .map(str::to_string)
}

pub(super) fn parse_note(text: &str) -> Option<Note> {
    if text.len() > MAX_NOTE {
        return None;
    }
    let v: Value = serde_json::from_str(text).ok()?;
    match v.get("t")?.as_str()? {
        "pick" => Some(Note::Pick {
            fighter: id(v.get("fighter")?)?,
            ready: v.get("ready")?.as_bool()?,
        }),
        "go" => {
            let f = v.get("fighters")?.as_array()?;
            Some(Note::Go {
                fighters: [id(f.first()?)?, id(f.get(1)?)?],
                stage: id(v.get("stage")?)?,
            })
        }
        _ => None,
    }
}

pub(super) fn pick_note(fighter: &str, ready: bool) -> String {
    json!({ "t": "pick", "fighter": fighter, "ready": ready }).to_string()
}

pub(super) fn go_note(fighters: [&str; 2], stage: &str) -> String {
    json!({ "t": "go", "fighters": fighters, "stage": stage }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_round_trip() {
        assert_eq!(
            parse_note(&pick_note("kaito", true)),
            Some(Note::Pick {
                fighter: "kaito".into(),
                ready: true
            })
        );
        assert_eq!(
            parse_note(&go_note(["kaito", "byakuren"], "dojo")),
            Some(Note::Go {
                fighters: ["kaito".into(), "byakuren".into()],
                stage: "dojo".into()
            })
        );
    }

    #[test]
    fn hostile_notes_are_dropped() {
        assert_eq!(parse_note("not json"), None);
        assert_eq!(
            parse_note(r#"{"t":"pick","fighter":"","ready":true}"#),
            None
        );
        assert_eq!(
            parse_note(r#"{"t":"pick","fighter":"x","ready":"yes"}"#),
            None
        );
        assert_eq!(
            parse_note(r#"{"t":"go","fighters":["a"],"stage":"s"}"#),
            None
        );
        assert_eq!(parse_note(r#"{"t":"quit"}"#), None);
        assert_eq!(parse_note(&pick_note(&"x".repeat(MAX_ID + 1), true)), None);
        assert_eq!(
            parse_note(&format!(
                r#"{{"t":"pick","fighter":"a","ready":true,"pad":"{}"}}"#,
                "x".repeat(MAX_NOTE)
            )),
            None
        );
    }
}
