use crate::app::cutscene::fate::{ANSWER, FORK, PACT, VERDICT};
use ume_engine::matchs::{Edge, FateRule, GrudgeRule};

const FEWEST_RIVALS: usize = 3;
const RIVALS_FOR_A_FORK: usize = 6;
const RIVALS_FOR_A_PACT: usize = 5;
const MOST_VERDICTS: usize = 3;
const FORK_AFTER: usize = 3;

pub(crate) const SEIZED_ATTACK: i8 = 8;
pub(crate) const HARD_ROAD_ATTACK: i8 = 8;
pub(crate) const CALM_ROAD_LIFE: i8 = 8;
pub(crate) const PACT_ATTACK: i8 = 20;
pub(crate) const PACT_TOLL: i8 = 25;
pub(crate) const REFUSAL_LIFE: i8 = 10;
const PROVOKED: Edge = Edge {
    attack: 15,
    life: 0,
    guard: -20,
    charged: false,
};
const SILENT: Edge = Edge {
    attack: 0,
    life: 20,
    guard: 0,
    charged: false,
};
const RESPECTED: Edge = Edge {
    attack: 0,
    life: 0,
    guard: 0,
    charged: true,
};
const USURPER_LIFE: i8 = 60;
pub(crate) const USURPER_GRUDGE: GrudgeRule = GrudgeRule { first: 0, level: 3 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mood {
    Provoked,
    Respected,
    Silent,
}

#[derive(Debug, Default)]
pub(crate) struct Fate {
    pub sworn: Vec<usize>,
    pub paid: Vec<usize>,
    pub seized: u8,
    pub trophies: u8,
    pub breath: u8,
    pub pact: Option<bool>,
    pub mood: Option<(usize, Mood)>,
    pub road: Option<(usize, bool)>,
    pub fork: Option<usize>,
    pub usurper: Option<usize>,
    pub ground: Option<usize>,
    pub asked: Vec<(usize, u8)>,
    pub arrived: usize,
}

fn verdict_due(rivals: usize, wins: usize) -> bool {
    wins % 2 == 1 && wins < MOST_VERDICTS * 2 && wins + 2 <= rivals
}

pub(super) fn due(rivals: usize, wins: usize) -> Vec<u8> {
    if rivals < FEWEST_RIVALS || wins == 0 || wins >= rivals {
        return vec![];
    }
    let moments = [
        (VERDICT, verdict_due(rivals, wins)),
        (PACT, rivals >= RIVALS_FOR_A_PACT && wins + 2 == rivals),
        (FORK, rivals >= RIVALS_FOR_A_FORK && wins == FORK_AFTER),
    ];
    moments
        .into_iter()
        .filter(|(_, now)| *now)
        .map(|(kind, _)| kind)
        .collect()
}

pub(super) fn answers(rivals: usize, wins: usize) -> bool {
    rivals >= FEWEST_RIVALS && wins < rivals && wins % 4 == 1
}

impl Fate {
    pub fn asks(&mut self, wins: usize, kind: u8) -> bool {
        let new = !self.asked.contains(&(wins, kind));
        if new {
            self.asked.push((wins, kind));
        }
        new
    }

    pub fn answered(&self, wins: usize) -> bool {
        self.asked.contains(&(wins, ANSWER))
    }

    pub fn verdicts(&self) -> usize {
        self.sworn.len() + self.paid.len() + usize::from(self.seized)
    }

    pub fn arrives(&mut self, wins: usize, kept: usize, waiting: &[usize]) {
        if self.arrived == wins {
            return;
        }
        self.arrived = wins;
        for &ally in waiting.iter().take(kept) {
            self.sworn.retain(|&sworn| sworn != ally);
            self.paid.push(ally);
        }
        match self.road.take() {
            Some((at, true)) if at + 1 == wins => self.trophies += 1,
            Some((at, false)) if at + 1 == wins => self.breath += 1,
            other => self.road = other,
        }
    }

    pub fn attack(&self) -> i8 {
        let pact = if self.pact == Some(true) {
            PACT_ATTACK
        } else {
            0
        };
        SEIZED_ATTACK * self.seized as i8 + HARD_ROAD_ATTACK * self.trophies as i8 + pact
    }

    pub fn life(&self, boss: bool) -> i8 {
        let pact = match self.pact {
            Some(true) if boss => -PACT_TOLL,
            Some(false) => REFUSAL_LIFE,
            _ => 0,
        };
        CALM_ROAD_LIFE * self.breath as i8 + pact
    }

    pub fn rule(&self, index: usize, boss: bool, waiting: usize, usurped: bool) -> FateRule {
        let mood = self
            .mood
            .filter(|(at, _)| *at == index && !boss)
            .map(|(_, mood)| mood);
        let rival = match mood {
            Some(Mood::Provoked) => PROVOKED,
            Some(Mood::Silent) => SILENT,
            Some(Mood::Respected) => RESPECTED,
            None => Edge {
                life: if usurped { USURPER_LIFE } else { 0 },
                ..Edge::default()
            },
        };
        let hero = Edge {
            attack: self.attack(),
            life: self.life(boss),
            guard: 0,
            charged: mood == Some(Mood::Respected),
        };
        FateRule {
            oaths: if boss {
                waiting.min(MOST_VERDICTS) as u8
            } else {
                0
            },
            hero,
            rival,
            shade: usurped,
            nightmare: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_ladder_spreads_its_choices_and_leaves_the_interludes_alone() {
        let climb: Vec<Vec<u8>> = (0..=8).map(|wins| due(8, wins)).collect();
        assert_eq!(
            climb,
            [
                vec![],
                vec![VERDICT],
                vec![],
                vec![VERDICT, FORK],
                vec![],
                vec![VERDICT],
                vec![PACT],
                vec![],
                vec![]
            ]
        );
        assert_eq!(
            (0..=8).filter(|&wins| answers(8, wins)).collect::<Vec<_>>(),
            [1, 5]
        );
    }

    #[test]
    fn a_short_ladder_asks_little_or_nothing() {
        assert!((0..3).all(|rivals| (0..=rivals)
            .all(|wins| due(rivals, wins).is_empty() && !answers(rivals, wins))));
        assert_eq!((0..=3).map(|wins| due(3, wins).len()).sum::<usize>(), 1);
        for rivals in 0..12 {
            assert!(
                (0..=rivals)
                    .filter(|&wins| due(rivals, wins).contains(&VERDICT))
                    .count()
                    <= MOST_VERDICTS
            );
            assert!(
                (0..=rivals)
                    .filter(|&wins| due(rivals, wins).contains(&PACT))
                    .count()
                    <= 1
            );
        }
    }

    #[test]
    fn the_same_question_is_asked_only_once_on_each_rung() {
        let mut fate = Fate::default();
        assert!(
            fate.asks(1, VERDICT)
                && !fate.asks(1, VERDICT)
                && fate.asks(3, VERDICT)
                && fate.asks(1, ANSWER)
        );
        assert!(fate.answered(1) && !fate.answered(3));
    }

    #[test]
    fn a_road_pays_only_when_its_rival_falls_and_an_oath_is_paid_only_by_a_win() {
        let mut fate = Fate {
            road: Some((3, true)),
            sworn: vec![7, 4],
            ..Fate::default()
        };
        fate.arrives(3, 0, &[7, 4]);
        assert_eq!((fate.trophies, fate.road), (0, Some((3, true))));
        fate.arrives(4, 1, &[7, 4]);
        assert_eq!(
            (
                fate.trophies,
                fate.road,
                fate.sworn.clone(),
                fate.paid.clone()
            ),
            (1, None, vec![4], vec![7])
        );
        fate.arrives(4, 1, &[4]);
        assert_eq!(fate.sworn, [4], "the same rung is settled once");
    }

    #[test]
    fn the_pact_gives_strength_now_and_takes_life_before_the_boss() {
        let sold = Fate {
            pact: Some(true),
            seized: 2,
            ..Fate::default()
        };
        assert_eq!(
            sold.rule(7, false, 0, false).hero,
            Edge {
                attack: 36,
                life: 0,
                guard: 0,
                charged: false
            }
        );
        assert_eq!(sold.rule(8, true, 0, false).hero.life, -PACT_TOLL);
        let free = Fate {
            pact: Some(false),
            breath: 1,
            ..Fate::default()
        };
        assert_eq!((free.life(false), free.life(true)), (18, 18));
    }

    #[test]
    fn a_mood_lasts_one_fight_and_allies_only_answer_against_the_boss() {
        let fate = Fate {
            mood: Some((5, Mood::Respected)),
            ..Fate::default()
        };
        let now = fate.rule(5, false, 2, false);
        assert!(now.hero.charged && now.rival.charged && now.oaths == 0);
        assert_eq!(fate.rule(6, false, 2, false), FateRule::default());
        assert_eq!(fate.rule(8, true, 2, false).oaths, 2);
        assert!(fate.rule(7, false, 0, true).shade);
    }
}
