use serde::{Deserialize, Serialize};

pub const FILE: &str = "rivalry.json";
const MOST_KEPT: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    #[default]
    Neutral,
    Respect,
    Grudge,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub hero: String,
    #[serde(default)]
    pub rival: String,
    #[serde(default)]
    pub meetings: u8,
    #[serde(default)]
    pub wins: u8,
    #[serde(default)]
    pub losses: u8,
    #[serde(default)]
    pub bond: Bond,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RivalryLog {
    #[serde(default)]
    pub list: Vec<Record>,
}

impl RivalryLog {
    pub fn load() -> Self {
        crate::storage::read(FILE).map_or_else(Self::default, |text| Self::parse(&text))
    }

    pub(super) fn parse(text: &str) -> Self {
        let file: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let list = file["list"].as_array().cloned().unwrap_or_default();
        let mut out = Self::default();
        for entry in list.into_iter().take(MOST_KEPT) {
            let Ok(record) = serde_json::from_value::<Record>(entry) else {
                continue;
            };
            if record.hero.is_empty() || record.rival.is_empty() {
                continue;
            }
            out.list.push(record);
        }
        out
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            crate::storage::write(FILE, &json);
        }
    }

    fn pos(&self, hero: &str, rival: &str) -> Option<usize> {
        self.list
            .iter()
            .position(|r| r.hero == hero && r.rival == rival)
    }

    pub fn get(&self, hero: &str, rival: &str) -> Record {
        self.pos(hero, rival)
            .and_then(|i| self.list.get(i).cloned())
            .unwrap_or_else(|| Record {
                hero: hero.to_string(),
                rival: rival.to_string(),
                ..Record::default()
            })
    }

    fn ensure(&mut self, hero: &str, rival: &str) -> usize {
        if let Some(i) = self.pos(hero, rival) {
            return i;
        }
        if self.list.len() >= MOST_KEPT {
            self.list.remove(0);
        }
        self.list.push(Record {
            hero: hero.to_string(),
            rival: rival.to_string(),
            ..Record::default()
        });
        self.list.len() - 1
    }

    pub fn note_pre(&mut self, hero: &str, rival: &str) -> Record {
        let i = self.ensure(hero, rival);
        let record = self.list[i].clone();
        self.list[i].meetings = self.list[i].meetings.saturating_add(1);
        record
    }

    pub fn note_outcome(&mut self, hero: &str, rival: &str, hero_won: bool) -> Record {
        let i = self.ensure(hero, rival);
        if hero_won {
            self.list[i].wins = self.list[i].wins.saturating_add(1);
        } else {
            self.list[i].losses = self.list[i].losses.saturating_add(1);
        }
        self.list[i].clone()
    }

    pub fn set_bond(&mut self, hero: &str, rival: &str, bond: Bond) -> Record {
        let i = self.ensure(hero, rival);
        self.list[i].bond = bond;
        self.list[i].clone()
    }
}

pub fn record_for(hero: &str, rival: &str) -> Record {
    RivalryLog::load().get(&clean(hero), &clean(rival))
}

pub fn note_pre(hero: &str, rival: &str) -> Record {
    let hero = clean(hero);
    let rival = clean(rival);
    let mut log = RivalryLog::load();
    let record = log.note_pre(&hero, &rival);
    log.save();
    record
}

pub fn note_outcome(hero: &str, rival: &str, hero_won: bool) -> Record {
    let hero = clean(hero);
    let rival = clean(rival);
    let mut log = RivalryLog::load();
    let record = log.note_outcome(&hero, &rival, hero_won);
    log.save();
    record
}

pub fn set_bond(hero: &str, rival: &str, bond: Bond) -> Record {
    let hero = clean(hero);
    let rival = clean(rival);
    let mut log = RivalryLog::load();
    let record = log.set_bond(&hero, &rival, bond);
    log.save();
    record
}

pub fn ending_record(hero: &str) -> Option<Record> {
    let hero = clean(hero);
    let log = RivalryLog::load();
    let mut best: Option<Record> = None;
    for record in log.list.into_iter().filter(|r| r.hero == hero) {
        let score = record.meetings as u16 + record.wins as u16 + record.losses as u16;
        let replace = best.as_ref().map_or(true, |b| {
            let bscore = b.meetings as u16 + b.wins as u16 + b.losses as u16;
            score > bscore || (score == bscore && bond_rank(record.bond) > bond_rank(b.bond))
        });
        if replace {
            best = Some(record);
        }
    }
    best.filter(|r| r.meetings > 0 || r.wins + r.losses > 0)
}

fn bond_rank(bond: Bond) -> u8 {
    match bond {
        Bond::Neutral => 0,
        Bond::Respect => 1,
        Bond::Grudge => 2,
    }
}

fn clean(id: &str) -> String {
    crate::boss::clean_id(id).to_string()
}
