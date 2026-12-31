use super::fate::{self, Names};
use super::{pg, rival, Page};
use crate::app::{App, Screen};
use crate::i18n::tr3;

const BEFORE_THE_BOSS: u8 = 1;
const RIVAL_SCENE: u8 = 10;
const DOWNFALL: u8 = 5;
const MANY: usize = 2;

impl App {
    fn fate_friends(&self) -> Vec<usize> {
        let Some(run) = self
            .arcade
            .as_ref()
            .filter(|run| run.fate.pact != Some(true))
        else {
            return vec![];
        };
        let hero = self.sel.0;
        run.fate
            .sworn
            .iter()
            .chain(&run.fate.paid)
            .copied()
            .filter(|&ally| ally != hero)
            .collect()
    }

    pub(super) fn fate_friend(&self, kind: u8) -> Option<usize> {
        self.fate_friends()
            .get(1)
            .copied()
            .filter(|_| kind == fate::SHATTERED)
    }

    pub(crate) fn fate_guests(&self, kind: u8) -> [Option<usize>; 2] {
        match kind {
            fate::VERDICT | fate::SPARED | fate::SEIZED => [self.beaten_rival(), None],
            fate::SHATTERED => [self.fate_friends().first().copied(), None],
            fate::USURPER => [None, Some(self.sel.1)],
            fate::DETHRONED => [None, self.beaten_rival()],
            _ => [None, None],
        }
    }

    pub(super) fn fate_names(&self, kind: u8, hero: usize, boss: usize) -> Names<'_> {
        let [rival, shade] = self.fate_guests(kind);
        let (hero_id, boss_id) = (&self.reg.chars[hero].id, &self.reg.chars[boss].id);
        let encounter = rival::encounter(hero_id, boss_id);
        let (hero, boss) = (self.name(Some(hero)), self.name(Some(boss)));
        let friends = match kind {
            fate::SOLD => self
                .arcade
                .as_ref()
                .is_some_and(|run| !run.fate.sworn.is_empty()),
            _ => rival.is_some(),
        };
        Names {
            hero,
            boss,
            rival: self.name(rival),
            shade: self.name(shade),
            order: self.arcade.as_ref().map_or(0, |run| run.fate.verdicts()),
            friends,
            taunt: encounter.map(|told| told.taunt.filled(hero, boss)),
            reply: encounter.map(|told| told.reply.filled(hero, boss)),
        }
    }

    pub(super) fn fate_edits(&self, kind: u8, script: &mut Vec<Page>) {
        if kind == RIVAL_SCENE && self.rival_wants_an_answer() {
            script.truncate(1);
        }
        let told = self.offers_the_throne() && kind == BEFORE_THE_BOSS && !script.is_empty();
        if let Some(line) = self.arcade.as_ref().filter(|_| told).and_then(|run| {
            recognition(
                run.fate.pact,
                run.fate.sworn.len(),
                usize::from(run.fate.seized),
            )
        }) {
            let last = script.len() - 1;
            script.insert(
                last,
                pg(
                    2,
                    crate::i18n::fill(line, &[("hero", self.name(Some(self.sel.0)))]),
                ),
            );
        }
    }

    pub(super) fn fate_moves_on(&mut self, kind: u8) -> bool {
        match kind {
            fate::SPARED
            | fate::SEIZED
            | fate::SOLD
            | fate::REFUSED
            | fate::DETHRONED
            | fate::FORK => self.arcade_goes_on(),
            fate::PROVOKED | fate::RESPECTED | fate::SILENT | fate::USURPER => {
                self.screen = Screen::Vs { t: 0.0, step: 0 }
            }
            fate::SHATTERED => {
                self.screen = Screen::Cutscene {
                    kind: 2,
                    page: 0,
                    t: 0.0,
                }
            }
            DOWNFALL if self.offers_the_throne() => {
                self.screen = Screen::Cutscene {
                    kind: fate::THRONE,
                    page: 0,
                    t: 0.0,
                }
            }
            RIVAL_SCENE => return self.asks_for_an_answer(),
            super::interlude::WATCH | super::interlude::DAWN | super::interlude::EVE => {
                return !self.rival_waits() && self.asks_for_an_answer()
            }
            _ => return false,
        }
        true
    }
}

fn recognition(pact: Option<bool>, sworn: usize, seized: usize) -> Option<&'static str> {
    if pact == Some(true) {
        return Some(tr3(
            "Você trouxe o que é meu, {hero}. Veio devolver?",
            "You brought what is mine, {hero}. Did you come to return it?",
            "Trajiste lo que es mío, {hero}. ¿Viniste a devolverlo?",
        ));
    }
    if sworn >= MANY {
        return Some(tr3(
            "Você não veio só, {hero}. Dá para ouvir as promessas atrás de você.",
            "You did not come alone, {hero}. I can hear the promises behind you.",
            "No viniste a solas, {hero}. Se oyen las promesas detrás de ti.",
        ));
    }
    (seized >= MANY).then(|| {
        tr3(
            "Você tomou a força de todos na escada, {hero}. Falta tomar a minha.",
            "You took the strength of everyone on the stair, {hero}. Only mine is left.",
            "Tomaste la fuerza de todos en la escalera, {hero}. Falta tomar la mía.",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::recognition;

    #[test]
    fn the_boss_greets_the_climb_that_was_really_made() {
        assert_eq!(recognition(None, 1, 1), None);
        let greetings = [
            recognition(Some(true), 2, 2),
            recognition(Some(false), 2, 1),
            recognition(None, 0, 3),
        ];
        assert!(greetings
            .iter()
            .all(|line| line.is_some_and(|line| line.contains("{hero}"))));
        assert!(greetings[0] != greetings[1] && greetings[1] != greetings[2]);
    }
}
