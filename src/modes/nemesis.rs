pub mod lines;
pub mod memory;
pub mod names;
mod store;
#[cfg(test)]
mod tests;

pub use memory::{How, Memory};
use serde::{Deserialize, Serialize};
use ume_engine::matchs::{GrudgeRule, GRUDGE_LEVELS, TECHNIQUES};

const MOST_KEPT: usize = 8;
const MOST_SCARS: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scar {
    Eye,
    Cheek,
    Cross,
}

const SCARS: [Scar; 3] = [Scar::Eye, Scar::Cheek, Scar::Cross];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nemesis {
    pub id: String,
    pub name: String,
    pub epithet: String,
    pub scar: Scar,
    pub scars: u8,
    pub first: u8,
    pub level: u8,
    pub wins: u32,
    pub falls: u32,
    pub hunting: bool,
    pub memory: Memory,
}

impl Nemesis {
    fn born(id: &str, name: &str, memory: Memory) -> Nemesis {
        let seed = names::seed(id) ^ names::seed(&memory.place).rotate_left(7) ^ memory.seconds;
        Nemesis {
            id: id.into(),
            name: names::given(id, name, seed),
            epithet: names::epithet(memory.how, seed).into(),
            scar: SCARS[(seed / 7) as usize % SCARS.len()],
            scars: 1,
            first: (seed / 3 % TECHNIQUES.len() as u32) as u8 % 3,
            level: 1,
            wins: 1,
            falls: 0,
            hunting: true,
            memory,
        }
    }

    pub fn rule(&self) -> GrudgeRule {
        GrudgeRule::new(self.first, self.level)
    }

    pub fn newest_technique(&self) -> ume_engine::matchs::Technique {
        let rule = self.rule();
        rule.technique(rule.known() - 1)
    }

    pub fn learned_now(&self) -> bool {
        self.level as usize <= TECHNIQUES.len()
    }

    pub fn full_name(&self) -> String {
        format!(
            "{} \u{201c}{}\u{201d}",
            self.name,
            names::shown(&self.epithet)
        )
    }

    fn wins_again(&mut self, memory: Memory) {
        self.wins = self.wins.saturating_add(1);
        self.level = (self.level + 1).min(GRUDGE_LEVELS);
        self.hunting = true;
        self.memory = memory;
    }

    fn falls_again(&mut self) {
        self.falls = self.falls.saturating_add(1);
        self.scars = (self.scars + 1).min(MOST_SCARS);
        self.hunting = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rise {
    Born,
    Stronger,
    Returned,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rivalries {
    pub list: Vec<Nemesis>,
}

impl Rivalries {
    pub fn of(&self, id: &str) -> Option<&Nemesis> {
        self.list.iter().find(|nemesis| nemesis.id == id)
    }

    pub fn hunter(&self, able: impl Fn(&Nemesis) -> bool) -> Option<&Nemesis> {
        self.list
            .iter()
            .filter(|nemesis| nemesis.hunting && able(nemesis))
            .max_by_key(|nemesis| nemesis.level)
    }

    pub fn beaten_by(&mut self, id: &str, name: &str, memory: Memory) -> Rise {
        let known = self
            .list
            .iter()
            .position(|nemesis| nemesis.id == id)
            .map(|at| self.list.remove(at));
        let (nemesis, rise) = match known {
            None => (Nemesis::born(id, name, memory), Rise::Born),
            Some(mut nemesis) => {
                let rise = if nemesis.hunting {
                    Rise::Stronger
                } else {
                    Rise::Returned
                };
                nemesis.wins_again(memory);
                (nemesis, rise)
            }
        };
        if self.list.len() == MOST_KEPT {
            let least = (0..self.list.len())
                .min_by_key(|&at| (self.list[at].hunting, self.list[at].level))
                .unwrap_or(0);
            self.list.remove(least);
        }
        self.list.push(nemesis);
        rise
    }

    pub fn avenged(&mut self, id: &str) -> Option<Nemesis> {
        let nemesis = self.list.iter_mut().find(|nemesis| nemesis.id == id)?;
        nemesis.falls_again();
        Some(nemesis.clone())
    }
}
