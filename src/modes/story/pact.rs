use super::{Phase, StoryRun, STAGES};
use serde::{Deserialize, Serialize};

#[path = "pact_text.rs"]
mod text;
pub use text::*;

pub const PACT_STAGES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Lantern,
    Iron,
    Shadow,
}

impl Ending {
    pub fn key(self) -> &'static str {
        match self {
            Ending::Lantern => "lantern",
            Ending::Iron => "iron",
            Ending::Shadow => "shadow",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pacts {
    #[serde(default)]
    pub choices: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Consequence {
    pub life_delta: f32,
    pub score_bonus: i64,
    pub extra_foe: &'static str,
    pub calm_street: bool,
    pub helper: &'static [&'static str],
    pub stealth_rooftop: bool,
}

impl Pacts {
    pub fn choice(&self, stage: usize) -> Option<u8> {
        self.choices.get(stage).copied().filter(|&side| side < 2)
    }
}

pub fn pending(run: &StoryRun) -> bool {
    if run.phase != Phase::Cleared {
        return false;
    }
    let Some(cleared) = run.stage.checked_sub(1) else {
        return false;
    };
    cleared < PACT_STAGES && run.pacts.choices.len() <= cleared
}

pub fn consequence(stage: usize, side: u8) -> Consequence {
    match (stage, side) {
        (0, 0) => Consequence {
            calm_street: true,
            ..Consequence::default()
        },
        (0, 1) => Consequence {
            extra_foe: "npc_razor",
            life_delta: 0.15,
            ..Consequence::default()
        },
        (1, 0) => Consequence {
            helper: &["shion"],
            life_delta: 0.05,
            ..Consequence::default()
        },
        (1, 1) => Consequence {
            extra_foe: "npc_phantom",
            score_bonus: 2000,
            ..Consequence::default()
        },
        (2, 0) => Consequence {
            helper: &["suzume"],
            score_bonus: 1000,
            life_delta: 0.05,
            calm_street: true,
            ..Consequence::default()
        },
        (2, 1) => Consequence {
            extra_foe: "npc_colossus",
            score_bonus: 1500,
            stealth_rooftop: true,
            ..Consequence::default()
        },
        _ => Consequence::default(),
    }
}

pub fn choose(pacts: &mut Pacts, stage: usize, side: u8) -> Option<Consequence> {
    if stage >= PACT_STAGES || side > 1 || stage != pacts.choices.len() {
        return None;
    }
    pacts.choices.push(side);
    Some(consequence(stage, side))
}

pub fn valid_choices(choices: &[u8]) -> bool {
    choices.len() <= PACT_STAGES && choices.iter().all(|&side| side < 2)
}

fn prior(pacts: &Pacts, stage: usize) -> Option<Consequence> {
    let cleared = stage.checked_sub(1)?;
    let side = pacts.choice(cleared)?;
    (cleared < PACT_STAGES).then(|| consequence(cleared, side))
}

pub fn extra_foe_for(pacts: &Pacts, stage: usize) -> Option<&'static str> {
    prior(pacts, stage)
        .filter(|c| !c.extra_foe.is_empty())
        .map(|c| c.extra_foe)
}

pub fn helper_pool(pacts: &Pacts, stage: usize, wave: usize) -> Option<&'static [&'static str]> {
    if wave != 0 {
        return None;
    }
    prior(pacts, stage)
        .map(|c| c.helper)
        .filter(|pool| !pool.is_empty())
}

pub fn helper_for(pacts: &Pacts, stage: usize, wave: usize) -> Option<&'static str> {
    helper_pool(pacts, stage, wave).and_then(|pool| pool.first().copied())
}

pub fn complete(pacts: &Pacts) -> bool {
    pacts.choices.len() >= PACT_STAGES && valid_choices(&pacts.choices)
}

pub fn calms_street(pacts: &Pacts, stage: usize) -> bool {
    prior(pacts, stage).is_some_and(|c| c.calm_street)
}

pub fn stealth_rooftop(pacts: &Pacts) -> bool {
    pacts
        .choice(PACT_STAGES - 1)
        .is_some_and(|side| consequence(PACT_STAGES - 1, side).stealth_rooftop)
}

pub fn boss_life(run: &StoryRun, base: f32) -> f32 {
    if run.stage + 1 == STAGES.len() && stealth_rooftop(&run.pacts) {
        base * 0.85
    } else {
        base
    }
}

pub fn ending(pacts: &Pacts) -> Ending {
    let lantern = pacts.choices.iter().filter(|&&side| side == 0).count();
    let shadow = pacts.choices.iter().filter(|&&side| side == 1).count();
    if shadow == 0 && lantern > 0 {
        Ending::Lantern
    } else if lantern == 0 && shadow > 0 {
        Ending::Shadow
    } else {
        Ending::Iron
    }
}

pub fn hint() -> &'static str {
    crate::i18n::tr3(
        "Use esquerda/direita ou toque em uma opção",
        "Use left/right or tap an option",
        "Usa izquierda/derecha o toca una opción",
    )
}

#[cfg(test)]
#[path = "pact_checkpoint_tests.rs"]
mod checkpoint_tests;
#[cfg(test)]
#[path = "pact_tests.rs"]
mod tests;
