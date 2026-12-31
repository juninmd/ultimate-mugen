use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ATTACK_MIN: f32 = 0.9;
pub const ATTACK_MAX: f32 = 1.15;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RivalLines {
    #[serde(default)]
    pub intro: Option<String>,
    #[serde(default)]
    pub taunt: Option<String>,
    #[serde(default)]
    pub attack: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Bond>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub translations: BTreeMap<String, RivalText>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bond {
    Enemy,
    Family,
    Friend,
    Mentor,
    Teammate,
    Love,
    #[default]
    #[serde(other)]
    Rival,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RivalText {
    pub intro: String,
    pub taunt: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rivals {
    pub id: String,
    lines: BTreeMap<String, RivalLines>,
}

impl Rivals {
    pub fn new(id: &str, lines: &BTreeMap<String, RivalLines>) -> Self {
        Rivals {
            id: id.to_string(),
            lines: lines.clone(),
        }
    }

    pub fn against(&self, opponent_id: &str) -> Option<&RivalLines> {
        self.lines.get(opponent_id)
    }

    pub fn attack_against(&self, opponent_id: &str) -> f32 {
        self.against(opponent_id)
            .and_then(|r| r.attack)
            .map_or(1.0, |a| a.clamp(ATTACK_MIN, ATTACK_MAX))
    }

    pub fn line_against(&self, opponent_id: &str, answer: bool) -> Option<&str> {
        let rival = self.against(opponent_id)?;
        let text = if answer { &rival.taunt } else { &rival.intro };
        text.as_deref().filter(|t| !t.is_empty())
    }

    pub fn line_in(&self, opponent_id: &str, answer: bool, lang: &str) -> Option<&str> {
        let translated = self
            .against(opponent_id)?
            .translations
            .get(lang)
            .map(|text| if answer { &text.taunt } else { &text.intro });
        translated
            .map(String::as_str)
            .filter(|t| !t.is_empty())
            .or_else(|| self.line_against(opponent_id, answer))
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}
