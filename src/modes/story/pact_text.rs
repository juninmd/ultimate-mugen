use super::{ending, Ending, Pacts, StoryRun, PACT_STAGES};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use ume_native::LocalText;

pub const BUNDLED_TEXT: &str = include_str!("../../../assets/story/pacts.json");

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PactStage {
    #[serde(default)]
    pub witness: LocalText,
    #[serde(default)]
    pub title: LocalText,
    #[serde(default)]
    pub prompt: LocalText,
    #[serde(default)]
    pub left_label: LocalText,
    #[serde(default)]
    pub left_blurb: LocalText,
    #[serde(default)]
    pub left_witness: LocalText,
    #[serde(default)]
    pub right_label: LocalText,
    #[serde(default)]
    pub right_blurb: LocalText,
    #[serde(default)]
    pub right_witness: LocalText,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PactEndingText {
    #[serde(default)]
    pub title: LocalText,
    #[serde(default)]
    pub page: LocalText,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PactScript {
    #[serde(default)]
    pub stages: Vec<PactStage>,
    #[serde(default)]
    pub rooftop: BTreeMap<String, LocalText>,
    #[serde(default)]
    pub endings: BTreeMap<String, PactEndingText>,
}

static SCRIPT: OnceLock<PactScript> = OnceLock::new();

pub fn script() -> &'static PactScript {
    SCRIPT.get_or_init(|| serde_json::from_str(BUNDLED_TEXT).unwrap_or_default())
}

pub fn stage_text(stage: usize) -> Option<&'static PactStage> {
    script().stages.get(stage)
}

pub fn ending_text(ending: Ending) -> Option<&'static PactEndingText> {
    script().endings.get(ending.key())
}

fn lang() -> &'static str {
    crate::profile::lang()
}

pub fn title(stage: usize) -> &'static str {
    stage_text(stage).map_or("", |text| text.title.pick(lang()))
}

pub fn witness(stage: usize) -> &'static str {
    stage_text(stage).map_or("", |text| text.witness.pick(lang()))
}

pub fn prompt(stage: usize) -> &'static str {
    stage_text(stage).map_or("", |text| text.prompt.pick(lang()))
}

pub fn label(stage: usize, side: u8) -> &'static str {
    let Some(text) = stage_text(stage) else {
        return "";
    };
    if side == 0 {
        text.left_label.pick(lang())
    } else {
        text.right_label.pick(lang())
    }
}

pub fn blurb(stage: usize, side: u8) -> &'static str {
    let Some(text) = stage_text(stage) else {
        return "";
    };
    if side == 0 {
        text.left_blurb.pick(lang())
    } else {
        text.right_blurb.pick(lang())
    }
}

pub fn witness_line(run: &StoryRun) -> Option<(String, String)> {
    if !(1..=PACT_STAGES).contains(&run.stage) {
        return None;
    }
    let stage = run.stage - 1;
    let side = run.pacts.choice(stage)?;
    let text = stage_text(stage)?;
    let line = if side == 0 {
        text.left_witness.pick(lang())
    } else {
        text.right_witness.pick(lang())
    };
    Some((text.witness.pick(lang()).to_string(), line.to_string()))
}

pub fn rooftop_template(run: &StoryRun) -> &'static str {
    let ending = ending(&run.pacts);
    script()
        .rooftop
        .get(ending.key())
        .map_or("", |text| text.pick(lang()))
}

pub fn ending_title(pacts: &Pacts) -> &'static str {
    ending_text(ending(pacts)).map_or("", |text| text.title.pick(lang()))
}

pub fn ending_page(pacts: &Pacts) -> LocalText {
    let Some(text) = ending_text(ending(pacts)) else {
        return LocalText::default();
    };
    let map = ["en", "pt", "es"]
        .into_iter()
        .map(|code| {
            (
                code.to_string(),
                format!("{}: {}", text.title.pick(code), text.page.pick(code)),
            )
        })
        .collect();
    LocalText(map)
}
