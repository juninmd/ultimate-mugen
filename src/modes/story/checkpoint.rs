use super::{pact, HelperPick, Next, Phase, StoryRun};
use serde::{Deserialize, Serialize};

const FILE: &str = "story-checkpoint.json";
const VERSION: u8 = 3;
const LEGACY_VERSION: u8 = 1;

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Checkpoint {
    version: u8,
    campaign: String,
    pub fighter: String,
    pub palette: i32,
    stage: usize,
    arena: String,
    score: i64,
    life: f32,
    credits: u8,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    pacts: Vec<u8>,
    #[serde(default)]
    mercy: Option<bool>,
    #[serde(default)]
    wave: usize,
    #[serde(default)]
    prefight: usize,
    #[serde(default)]
    helper: HelperPick,
    #[serde(default)]
    briefing: u8,
    #[serde(default)]
    approach: u8,
    #[serde(default)]
    branch: u8,
    #[serde(default)]
    branch_choices: Vec<u8>,
    #[serde(default)]
    side_seen: u8,
}

impl Checkpoint {
    pub(crate) fn hero_key(&self) -> &str {
        &self.fighter
    }

    pub(crate) fn palette(&self) -> i32 {
        self.palette
    }

    pub(crate) fn save(run: &StoryRun, fighter: &str, palette: i32) {
        let checkpoint = Self {
            version: VERSION,
            campaign: run.script().campaign.id.clone(),
            fighter: fighter.into(),
            palette,
            stage: run.stage,
            arena: run.stage_arena().into(),
            score: run.score,
            life: run.life,
            credits: run.credits,
            seed: run.seed,
            pacts: run.pacts.choices.clone(),
            mercy: run.mercy,
            wave: run.wave,
            prefight: run.prefight,
            helper: run.helper.clone(),
            briefing: run.briefing,
            approach: run.approach,
            branch: run.branch,
            branch_choices: run.branch_choices.clone(),
            side_seen: run.side_seen,
        };
        if let Ok(json) = serde_json::to_string(&checkpoint) {
            crate::storage::write(FILE, &json);
        }
    }

    pub(crate) fn load() -> Option<Self> {
        let checkpoint: Self = serde_json::from_str(&crate::storage::read(FILE)?).ok()?;
        checkpoint.restore()?;
        Some(checkpoint)
    }

    pub(crate) fn restore(&self) -> Option<StoryRun> {
        let mut run = StoryRun {
            stage: self.stage,
            score: self.score,
            life: self.life,
            credits: self.credits,
            seed: self.seed,
            wave: self.wave,
            prefight: self.prefight,
            mercy: self.mercy,
            helper: self.helper.clone(),
            pacts: pact::Pacts {
                choices: self.pacts.clone(),
            },
            briefing: self.briefing,
            approach: self.approach,
            branch_choices: self.branch_choices.clone(),
            side_seen: self.side_seen,
            ..StoryRun::default()
        };
        let expected = self.stage.min(pact::PACT_STAGES);
        let pacts_ok = if self.version == LEGACY_VERSION {
            self.pacts.is_empty()
        } else {
            self.pacts.len() <= expected && pact::valid_choices(&self.pacts)
        };
        let branch_ok = self.version < VERSION
            || (self.branch < 2 && super::branch::valid_choices(&self.branch_choices, self.stage));
        let helper_ok = match &self.helper {
            HelperPick::Chosen(id) => !id.is_empty() && id.len() <= 64,
            _ => true,
        };
        let progress_ok = self.wave <= run.stage_wave_count()
            && self.prefight <= super::prefight::PAGES
            && helper_ok;
        let valid = self.version >= LEGACY_VERSION
            && self.version <= VERSION
            && pacts_ok
            && branch_ok
            && progress_ok
            && self.campaign == run.script().campaign.id
            && !self.fighter.is_empty()
            && (1..=crate::settings::PALETTE_COUNT as i32).contains(&self.palette)
            && (1..run.stage_count()).contains(&run.stage)
            && run.stage_arena() == self.arena
            && (0.0..=1.0).contains(&run.life)
            && run.life > 0.0
            && run.score >= 0
            && run.credits <= run.script().campaign.credits
            && self.briefing <= super::briefing::PAGES as u8
            && self.approach <= 3;
        if !valid {
            return None;
        }
        let floor = self.stage.saturating_sub(1).min(pact::PACT_STAGES);
        while run.pacts.choices.len() < floor {
            run.pacts.choices.push(0);
        }
        if self.version < VERSION {
            run.branch_choices.clear();
            while run.branch_choices.len() < super::branch::max_choices(run.stage) {
                run.branch_choices.push(0);
            }
        }
        run.branch = super::branch::active_from_choices(run.stage, &run.branch_choices);
        if self.version == VERSION
            && run.branch_choices.len() < super::branch::max_choices(run.stage)
        {
            run.phase = Phase::Cleared;
            run.campfire = super::campfire::DONE;
        }
        if self.stage <= pact::PACT_STAGES && run.pacts.choices.len() < run.stage {
            run.phase = Phase::Cleared;
        }
        Some(run)
    }

    pub(crate) fn clear() {
        crate::storage::write(FILE, "");
    }
}

pub(crate) fn record(next: Next, run: &StoryRun, fighter: &str, palette: i32) {
    match next {
        Next::StageCleared => Checkpoint::save(run, fighter, palette),
        Next::Finished => Checkpoint::clear(),
        Next::Wave => {}
    }
}
