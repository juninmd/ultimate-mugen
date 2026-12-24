use crate::i18n::tr3;
use serde::{Deserialize, Serialize};

pub(crate) const DAILY_SLOTS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    Wins,
    WinWith,
    Combo,
    Healthy,
    Quick,
    ArenaKos,
    BossWin,
    TeamsWin,
    RingOuts,
}

const POOL: [Goal; 9] = [
    Goal::Wins,
    Goal::WinWith,
    Goal::Combo,
    Goal::Healthy,
    Goal::Quick,
    Goal::ArenaKos,
    Goal::BossWin,
    Goal::TeamsWin,
    Goal::RingOuts,
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Challenge {
    pub goal: Goal,
    pub need: u32,
    pub bar: u32,
    pub fighter: Option<String>,
    pub reward: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Bout {
    pub won: bool,
    pub fighter: String,
    pub best_combo: u32,
    pub life_pct: u32,
    pub seconds: u32,
    pub arena_kos: u32,
    pub boss: bool,
    pub daily_boss: bool,
    pub squad: u32,
    pub teams: u32,
    pub ring_outs: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Daily {
    pub date: String,
    pub progress: [u32; DAILY_SLOTS],
    pub done: [bool; DAILY_SLOTS],
}

fn mix(seed: u64, salt: u64) -> u64 {
    let mut x = seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^ (x >> 33)
}

fn make(goal: Goal, seed: u64, roster: &[String]) -> Challenge {
    let roll = mix(seed, 7);
    let (need, bar, reward) = match goal {
        Goal::Wins => (2 + (roll % 2) as u32, 0, 60),
        Goal::WinWith => (1, 0, 80),
        Goal::Combo => (1, 5 + (roll % 4) as u32, 70),
        Goal::Healthy => (1, 60 + 10 * (roll % 2) as u32, 80),
        Goal::Quick => (1, 45 - 5 * (roll % 2) as u32, 70),
        Goal::ArenaKos => (10 + 5 * (roll % 2) as u32, 0, 90),
        Goal::BossWin => (1, 0, 120),
        Goal::TeamsWin => (1, 3, 100),
        Goal::RingOuts => (3 + (roll % 3) as u32, 0, 90),
    };
    let fighter = (goal == Goal::WinWith)
        .then(|| roster[(mix(seed, 11) % roster.len() as u64) as usize].clone());
    Challenge {
        goal,
        need,
        bar,
        fighter,
        reward,
    }
}

pub(crate) fn todays(seed: u64, roster: &[String]) -> Vec<Challenge> {
    let mut pool: Vec<Goal> = POOL
        .iter()
        .copied()
        .filter(|&g| g != Goal::WinWith || !roster.is_empty())
        .collect();
    let mut picked = Vec::with_capacity(DAILY_SLOTS);
    for k in 0..DAILY_SLOTS {
        if pool.is_empty() {
            break;
        }
        let at = (mix(seed, k as u64 + 1) % pool.len() as u64) as usize;
        picked.push(make(pool.remove(at), mix(seed, 100 + k as u64), roster));
    }
    picked
}

impl Challenge {
    pub(crate) fn gain(&self, bout: &Bout) -> u32 {
        match self.goal {
            Goal::Wins => u32::from(bout.won),
            Goal::WinWith => {
                u32::from(bout.won && self.fighter.as_deref() == Some(bout.fighter.as_str()))
            }
            Goal::Combo => u32::from(bout.best_combo >= self.bar),
            Goal::Healthy => u32::from(bout.won && bout.life_pct >= self.bar),
            Goal::Quick => u32::from(bout.won && bout.seconds <= self.bar),
            Goal::ArenaKos => bout.arena_kos,
            Goal::BossWin => u32::from(bout.won && bout.boss),
            Goal::TeamsWin => u32::from(bout.won && bout.teams >= self.bar),
            Goal::RingOuts => bout.ring_outs,
        }
    }

    pub(crate) fn label(&self, fighter_name: &str) -> String {
        let (n, bar) = (self.need, self.bar);
        match self.goal {
            Goal::Wins => tr3(
                &format!("Vença {n} partidas"),
                &format!("Win {n} matches"),
                &format!("Gana {n} partidas"),
            )
            .to_string(),
            Goal::WinWith => tr3(
                &format!("Vença com {fighter_name}"),
                &format!("Win with {fighter_name}"),
                &format!("Gana con {fighter_name}"),
            )
            .to_string(),
            Goal::Combo => tr3(
                &format!("Acerte um combo de {bar} golpes"),
                &format!("Land a {bar}-hit combo"),
                &format!("Conecta un combo de {bar} golpes"),
            )
            .to_string(),
            Goal::Healthy => tr3(
                &format!("Vença com {bar}% de vida ou mais"),
                &format!("Win with {bar}% life or more"),
                &format!("Gana con {bar}% de vida o más"),
            )
            .to_string(),
            Goal::Quick => tr3(
                &format!("Vença em até {bar} segundos"),
                &format!("Win in {bar} seconds or less"),
                &format!("Gana en {bar} segundos o menos"),
            )
            .to_string(),
            Goal::ArenaKos => tr3(
                &format!("Derrube {n} inimigos na Arena do Poder"),
                &format!("Knock out {n} enemies in the Power Arena"),
                &format!("Derriba {n} enemigos en la Arena del Poder"),
            )
            .to_string(),
            Goal::BossWin => tr3(
                "Derrote um chefe no Modo Boss",
                "Beat a boss in Boss Mode",
                "Derrota a un jefe en el Modo Jefe",
            )
            .to_string(),
            Goal::TeamsWin => tr3(
                "Vença uma batalha de 3 times ou mais na Arena do Poder",
                "Win a 3-team or bigger battle in the Power Arena",
                "Gana una batalla de 3 equipos o más en la Arena del Poder",
            )
            .to_string(),
            Goal::RingOuts => tr3(
                &format!("Jogue {n} inimigos para fora da arena"),
                &format!("Ring out {n} enemies"),
                &format!("Saca a {n} enemigos de la arena"),
            )
            .to_string(),
        }
    }
}

impl Daily {
    pub(crate) fn sync(&mut self, date: &str) {
        if self.date != date {
            *self = Daily {
                date: date.to_string(),
                ..Daily::default()
            };
        }
    }

    pub(crate) fn apply(&mut self, list: &[Challenge], bout: &Bout) -> Vec<usize> {
        let mut finished = Vec::new();
        for (k, c) in list.iter().enumerate().take(DAILY_SLOTS) {
            if self.done[k] {
                continue;
            }
            self.progress[k] = (self.progress[k] + c.gain(bout)).min(c.need);
            if self.progress[k] >= c.need {
                self.done[k] = true;
                finished.push(k);
            }
        }
        finished
    }
}
