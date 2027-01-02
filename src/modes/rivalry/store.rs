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
    #[serde(default)]
    pub debt: u8,
    #[serde(default)]
    pub vow: u8,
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

    pub fn mark_debt(&mut self, hero: &str, rival: &str) -> Record {
        let i = self.ensure(hero, rival);
        self.list[i].debt = self.list[i].debt.saturating_add(1);
        self.list[i].clone()
    }

    pub fn clear_debt_grant_vow(&mut self, hero: &str, rival: &str) -> Record {
        let i = self.ensure(hero, rival);
        if self.list[i].debt > 0 {
            self.list[i].debt = 0;
            self.list[i].vow = self.list[i].vow.saturating_add(1);
        }
        self.list[i].clone()
    }

    pub fn any_debt_for(&self, hero: &str) -> Option<Record> {
        self.list
            .iter()
            .filter(|r| r.hero == hero && r.debt > 0)
            .max_by_key(|r| (r.debt, r.meetings, r.losses))
            .cloned()
    }
}

pub fn record_for(hero: &str, rival: &str) -> Record {
    RivalryLog::load().get(&clean(hero), &clean(rival))
}

fn update(
    hero: &str,
    rival: &str,
    f: impl FnOnce(&mut RivalryLog, &str, &str) -> Record,
) -> Record {
    let hero = clean(hero);
    let rival = clean(rival);
    let mut log = RivalryLog::load();
    let record = f(&mut log, &hero, &rival);
    log.save();
    record
}

pub fn note_pre(hero: &str, rival: &str) -> Record {
    update(hero, rival, |log, h, r| log.note_pre(h, r))
}

pub fn note_outcome(hero: &str, rival: &str, hero_won: bool) -> Record {
    update(hero, rival, |log, h, r| log.note_outcome(h, r, hero_won))
}

pub fn set_bond(hero: &str, rival: &str, bond: Bond) -> Record {
    update(hero, rival, |log, h, r| log.set_bond(h, r, bond))
}

fn ending_score(r: &Record) -> u16 {
    r.meetings as u16 + r.wins as u16 + r.losses as u16 + r.debt as u16 * 2 + r.vow as u16 * 2
}

pub fn ending_record(hero: &str) -> Option<Record> {
    let hero = clean(hero);
    let log = RivalryLog::load();
    let mut best: Option<Record> = None;
    for record in log.list.into_iter().filter(|r| r.hero == hero) {
        let score = ending_score(&record);
        let replace = best.as_ref().map_or(true, |b| {
            score > ending_score(b)
                || (score == ending_score(b) && bond_rank(record.bond) > bond_rank(b.bond))
        });
        if replace {
            best = Some(record);
        }
    }
    best.filter(|r| r.meetings > 0 || r.wins + r.losses > 0 || r.debt > 0 || r.vow > 0)
}

pub fn mark_debt(hero: &str, rival: &str) -> Record {
    update(hero, rival, |log, h, r| log.mark_debt(h, r))
}

pub fn clear_debt_grant_vow(hero: &str, rival: &str) -> Record {
    update(hero, rival, |log, h, r| log.clear_debt_grant_vow(h, r))
}

pub fn debt_for(hero: &str, rival: &str) -> u8 {
    RivalryLog::load().get(&clean(hero), &clean(rival)).debt
}

pub fn vow_for(hero: &str, rival: &str) -> u8 {
    RivalryLog::load().get(&clean(hero), &clean(rival)).vow
}

pub fn any_debt_for(hero: &str) -> Option<Record> {
    let hero = clean(hero);
    RivalryLog::load().any_debt_for(&hero)
}

pub fn affinity_for(hero: &str, rival: &str) -> i16 {
    affinity(&RivalryLog::load().get(&clean(hero), &clean(rival)))
}

pub fn affinity(record: &Record) -> i16 {
    let bond = match record.bond {
        Bond::Neutral => 0i16,
        Bond::Respect => 2,
        Bond::Grudge => -2,
    };
    let raw = record.wins as i16 - record.losses as i16 + record.vow as i16 * 2
        - record.debt as i16
        + bond;
    raw.clamp(-6, 6)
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
