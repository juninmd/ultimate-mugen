use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FALLBACK_LANG: &str = "en";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Line(pub BTreeMap<String, String>);

impl Line {
    pub fn pick(&self, lang: &str) -> &str {
        let written = |code: &str| {
            self.0
                .get(code)
                .map(String::as_str)
                .filter(|text| !text.is_empty())
        };
        written(lang)
            .or_else(|| written(FALLBACK_LANG))
            .or_else(|| {
                self.0
                    .values()
                    .map(String::as_str)
                    .find(|text| !text.is_empty())
            })
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Moment {
    Intro,
    Taunt,
    Win,
    Transform,
    LowLife,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Speech {
    pub intro: Vec<Line>,
    pub taunt: Vec<Line>,
    pub win: Vec<Line>,
    pub transform: Vec<Line>,
    pub low_life: Vec<Line>,
}

impl Speech {
    pub fn is_empty(&self) -> bool {
        self.intro.is_empty()
            && self.taunt.is_empty()
            && self.win.is_empty()
            && self.transform.is_empty()
            && self.low_life.is_empty()
    }

    pub fn say(&self, moment: Moment, lang: &str, pick: usize) -> Option<&str> {
        let lines = match moment {
            Moment::Intro => &self.intro,
            Moment::Taunt => &self.taunt,
            Moment::Win => &self.win,
            Moment::Transform => &self.transform,
            Moment::LowLife => &self.low_life,
        };
        let line = lines.get(pick % lines.len().max(1))?;
        Some(line.pick(lang)).filter(|text| !text.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn speech() -> Speech {
        serde_json::from_str(r#"{"intro":[{"en":"One","pt":"Um"},{"en":"Two","pt":"Dois"}],"lowLife":[{"en":"Ouch"}]}"#).unwrap()
    }

    #[test]
    fn a_line_comes_in_the_language_of_the_player_or_in_english() {
        assert_eq!(speech().say(Moment::Intro, "pt", 1), Some("Dois"));
        assert_eq!(speech().say(Moment::LowLife, "es", 7), Some("Ouch"));
    }

    #[test]
    fn a_line_without_english_or_with_an_empty_translation_is_still_said() {
        let line = |json: &str| serde_json::from_str::<Line>(json).unwrap();
        assert_eq!(line(r#"{"pt":"Oi"}"#).pick("es"), "Oi");
        assert_eq!(line(r#"{"en":"Hi","es":""}"#).pick("es"), "Hi");
    }

    #[test]
    fn a_fighter_without_a_line_for_the_moment_stays_quiet() {
        assert_eq!(speech().say(Moment::Win, "en", 0), None);
        assert!(Speech::default().is_empty());
    }
}
