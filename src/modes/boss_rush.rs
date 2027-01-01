use crate::i18n::tr3;

pub const CLEAR_BONUS: i64 = 8000;
pub const FIGHT_BONUS: i64 = 1500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ladder,
    Defeated,
    Victory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RushModifier {
    WarmUp,
    Overclock,
    GlassCannon,
    Blitz,
    IronWall,
    SuddenDeath,
    PowerSurge,
    BloodMoon,
    FinalReckoning,
}

impl RushModifier {
    pub fn for_round(round: usize) -> Self {
        match round {
            0 => Self::WarmUp,
            1 => Self::Overclock,
            2 => Self::GlassCannon,
            3 => Self::Blitz,
            4 => Self::IronWall,
            5 => Self::SuddenDeath,
            6 => Self::PowerSurge,
            7 => Self::BloodMoon,
            _ => Self::FinalReckoning,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::WarmUp => tr3("AQUECIMENTO", "WARM UP", "CALENTAMIENTO"),
            Self::Overclock => tr3("OVERCLOCK 125%", "OVERCLOCK 125%", "OVERCLOCK 125%"),
            Self::GlassCannon => tr3("CANHÃO DE VIDRO", "GLASS CANNON", "CAÑÓN DE CRISTAL"),
            Self::Blitz => tr3("ROUND RELÂMPAGO", "BLITZ ROUND", "ASALTO RELÁMPAGO"),
            Self::IronWall => tr3("MURALHA DE FERRO", "IRON WALL", "MURALLA DE HIERRO"),
            Self::SuddenDeath => tr3("MORTE SÚBITA", "SUDDEN DEATH", "MUERTE SÚBITA"),
            Self::PowerSurge => tr3("SOBRECARGA", "POWER SURGE", "SOBRECARGA"),
            Self::BloodMoon => tr3("LUA DE SANGUE", "BLOOD MOON", "LUNA DE SANGRE"),
            Self::FinalReckoning => tr3("ACERTO FINAL", "FINAL RECKONING", "AJUSTE FINAL"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::WarmUp => tr3(
                "Sem modificador. Leia o chefe.",
                "No modifier. Read the boss.",
                "Sin modificador. Lee al jefe.",
            ),
            Self::Overclock => tr3(
                "Velocidade de combate +25%.",
                "Combat speed +25%.",
                "Velocidad de combate +25%.",
            ),
            Self::GlassCannon => tr3(
                "Todos causam +60% de dano.",
                "Everyone deals +60% damage.",
                "Todos causan +60% de daño.",
            ),
            Self::Blitz => tr3(
                "Rounds de 30 segundos.",
                "30-second rounds.",
                "Asaltos de 30 segundos.",
            ),
            Self::IronWall => tr3(
                "Chefe com +45% de vida.",
                "Boss has +45% max life.",
                "Jefe con +45% de vida máxima.",
            ),
            Self::SuddenDeath => tr3(
                "1 round, 55% de vida.",
                "1 round, 55% life.",
                "1 asalto, 55% de vida.",
            ),
            Self::PowerSurge => tr3(
                "Ambos começam com barra cheia.",
                "Both start with full meter.",
                "Ambos empiezan con barra llena.",
            ),
            Self::BloodMoon => tr3(
                "Chefe +35% vida e +20% ataque.",
                "Boss +35% life and +20% attack.",
                "Jefe +35% vida y +20% ataque.",
            ),
            Self::FinalReckoning => tr3(
                "Turbo + chefe em overdrive.",
                "Turbo + boss overdrive.",
                "Turbo + jefe en overdrive.",
            ),
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            Self::WarmUp => [0.7, 0.9, 1.0],
            Self::Overclock => [0.35, 0.88, 1.0],
            Self::GlassCannon => [1.0, 0.38, 0.28],
            Self::Blitz => [1.0, 0.82, 0.22],
            Self::IronWall => [0.75, 0.82, 0.92],
            Self::SuddenDeath => [1.0, 0.22, 0.45],
            Self::PowerSurge => [0.45, 1.0, 0.6],
            Self::BloodMoon => [0.95, 0.25, 0.35],
            Self::FinalReckoning => [0.95, 0.4, 1.0],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BossRushFight {
    pub char_idx: usize,
    pub boss_id: String,
    pub modifier: RushModifier,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BossRushRun {
    pub fights: Vec<BossRushFight>,
    pub cursor: usize,
    pub score: i64,
    pub life: f32,
    pub phase: Phase,
    pub total_ticks: u64,
}

impl BossRushRun {
    pub fn new(bosses: &[(usize, String)]) -> Self {
        let fights = bosses
            .iter()
            .enumerate()
            .map(|(i, (idx, id))| BossRushFight {
                char_idx: *idx,
                boss_id: id.clone(),
                modifier: RushModifier::for_round(i),
            })
            .collect();
        Self {
            fights,
            cursor: 0,
            score: 0,
            life: 1.0,
            phase: Phase::Ladder,
            total_ticks: 0,
        }
    }

    pub fn current(&self) -> Option<&BossRushFight> {
        self.fights.get(self.cursor)
    }

    pub fn wins(&self) -> usize {
        self.cursor
    }

    pub fn total(&self) -> usize {
        self.fights.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fights.is_empty()
    }

    pub fn won_fight(
        &mut self,
        fight_score: i64,
        remaining: f32,
        recovery: f32,
        ticks: u64,
    ) -> bool {
        self.score += fight_score.max(0) + FIGHT_BONUS + (self.cursor as i64 + 1) * 250;
        self.total_ticks += ticks;
        self.cursor += 1;
        self.life = (remaining.clamp(0.0, 1.0) + recovery).clamp(0.05, 1.0);
        if self.cursor >= self.fights.len() {
            self.score += CLEAR_BONUS;
            self.phase = Phase::Victory;
            true
        } else {
            false
        }
    }

    pub fn lost_fight(&mut self, fight_score: i64, ticks: u64) {
        self.score += fight_score.max(0);
        self.total_ticks += ticks;
        self.phase = Phase::Defeated;
    }

    pub fn retry_current(&mut self) {
        if self.phase == Phase::Defeated {
            self.life = (self.life.max(0.35) + 0.15).min(1.0);
            self.phase = Phase::Ladder;
        }
    }

    pub fn is_new_record(score: i64, best: u64) -> bool {
        score > 0 && score as u64 > best
    }
}

#[cfg(test)]
#[path = "boss_rush_tests.rs"]
mod tests;
