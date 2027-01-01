use super::{campfire, Phase, StoryRun};
use crate::i18n::tr3;

pub const BRANCH_CLEARED: [usize; 2] = [1, 3];
pub const MAIN_LIFE: f32 = 0.12;
pub const ALT_SCORE: i64 = 2500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    Main,
    Alternate,
}

impl Road {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Main),
            1 => Some(Self::Alternate),
            _ => None,
        }
    }

    pub fn key(self) -> u8 {
        match self {
            Self::Main => 0,
            Self::Alternate => 1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Main => tr3("ROTA PRINCIPAL", "MAIN ROAD", "RUTA PRINCIPAL"),
            Self::Alternate => tr3("ROTA ALTERNATIVA", "ALTERNATE ROAD", "RUTA ALTERNATIVA"),
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::Main => tr3(
                "Segue direto para o próximo ato.",
                "Heads straight into the next act.",
                "Sigue directo hacia el próximo acto.",
            ),
            Self::Alternate => tr3(
                "Desvia pelo perigo: outro chefe e mais pontos.",
                "Detours through danger: another boss and more points.",
                "Desvía por el peligro: otro jefe y más puntos.",
            ),
        }
    }

    pub fn reward(self) -> &'static str {
        match self {
            Self::Main => tr3(
                "+12% de vida antes da próxima luta",
                "+12% life before the next fight",
                "+12% de vida antes de la próxima pelea",
            ),
            Self::Alternate => tr3(
                "+2500 pontos e chefe alternativo",
                "+2500 points and an alternate boss",
                "+2500 puntos y jefe alternativo",
            ),
        }
    }
}

pub fn point_index(cleared: usize) -> Option<usize> {
    BRANCH_CLEARED.iter().position(|&stage| stage == cleared)
}

pub fn max_choices(stage: usize) -> usize {
    BRANCH_CLEARED
        .iter()
        .filter(|&&cleared| cleared < stage)
        .count()
}

pub fn valid_choices(choices: &[u8], stage: usize) -> bool {
    choices.len() <= max_choices(stage) && choices.iter().all(|&road| road < 2)
}

pub fn pending(run: &StoryRun) -> bool {
    if run.phase != Phase::Cleared || run.campfire != campfire::DONE {
        return false;
    }
    let Some(cleared) = run.stage.checked_sub(1) else {
        return false;
    };
    point_index(cleared).is_some_and(|index| run.branch_choices.len() == index)
}

pub fn apply(run: &mut StoryRun, road: u8) -> Option<()> {
    if !pending(run) {
        return None;
    }
    let chosen = Road::from_u8(road)?;
    run.branch_choices.push(chosen.key());
    run.branch = chosen.key();
    match chosen {
        Road::Main => {
            run.life = (run.life + MAIN_LIFE).clamp(0.0, 1.0);
        }
        Road::Alternate => {
            run.score += ALT_SCORE;
        }
    }
    Some(())
}

pub fn active_from_choices(stage: usize, choices: &[u8]) -> u8 {
    BRANCH_CLEARED
        .iter()
        .enumerate()
        .find(|(_, &cleared)| stage == cleared + 1)
        .and_then(|(index, _)| choices.get(index).copied())
        .filter(|&road| road == Road::Alternate.key())
        .unwrap_or(0)
}

pub fn alternate(run: &StoryRun) -> bool {
    run.branch == Road::Alternate.key()
}

pub fn title() -> &'static str {
    tr3("ESCOLHA O CAMINHO", "CHOOSE YOUR ROAD", "ELIGE TU CAMINO")
}

pub fn hint() -> &'static str {
    tr3(
        "Use esquerda/direita ou toque em uma rota",
        "Use left/right or tap a road",
        "Usa izquierda/derecha o toca una ruta",
    )
}

#[cfg(test)]
#[path = "branch_tests.rs"]
pub(crate) mod tests;
