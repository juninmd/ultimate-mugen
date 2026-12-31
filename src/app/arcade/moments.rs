use super::fate::{answers, due, Mood};
use super::{boss_rungs, App, ArcadeRun, Screen};
use crate::app::cutscene::fate::{self as scene, Pick};
use crate::app::{rating::Rating, Mode};
use crate::session::Session;
use crate::usurper::Usurper;
use ume_engine::matchs::FateRule;

const RIVAL_PILOT: usize = 1;
const ROADS_WEIGHED: usize = 6;

impl App {
    pub(super) fn fated(&self) -> Option<&ArcadeRun> {
        let told = self.mode == Mode::Arcade && self.replaying.is_none();
        self.arcade
            .as_ref()
            .filter(|run| told && run.boss.is_some() && !run.routed())
    }

    pub(crate) fn waiting_allies(&self) -> Vec<usize> {
        let Some(run) = self.fated().filter(|run| run.fate.pact != Some(true)) else {
            return vec![];
        };
        let beside = self.arcade_ally();
        run.fate
            .sworn
            .iter()
            .copied()
            .filter(|&ally| ally != self.sel.0 && Some(ally) != beside)
            .collect()
    }

    pub(crate) fn fate_rule(&self) -> FateRule {
        let boss = self.arcade_boss_phase() > 0;
        let waiting = self.waiting_allies().len();
        let rule = self.fated().map_or(FateRule::default(), |run| {
            run.fate
                .rule(run.index, boss, waiting, self.meets_the_usurper())
        });
        FateRule {
            nightmare: self.dreaming(),
            ..rule
        }
    }

    pub(crate) fn fate_tune(&self, session: &mut Session) {
        let mood = self
            .fated()
            .and_then(|run| run.fate.mood.filter(|(at, _)| *at == run.index));
        let levels = match mood {
            _ if self.meets_the_usurper() => 2,
            Some((_, Mood::Provoked)) => 1,
            Some((_, Mood::Silent)) => -2,
            _ => return,
        };
        session.sharpen(RIVAL_PILOT, levels);
    }

    pub(super) fn fate_calls(&mut self, index: usize, is_boss: bool) -> bool {
        if self.fated().is_none() {
            return false;
        }
        let kept = self
            .session
            .as_ref()
            .map_or(0, |session| usize::from(session.m.oaths.kept));
        let waiting = self.waiting_allies();
        let Some(run) = self.arcade.as_mut() else {
            return false;
        };
        run.fate.arrives(index, kept, &waiting);
        let rung = run.usurper_rung();
        if rung.is_some_and(|rung| rung + 1 == index) && run.fate.asks(index, scene::DETHRONED) {
            Usurper::dethrone();
            self.screen = Screen::Cutscene {
                kind: scene::DETHRONED,
                page: 0,
                t: 0.0,
            };
            return true;
        }
        if is_boss {
            return false;
        }
        let rivals = run.climb();
        for kind in due(rivals, index) {
            let able = kind != scene::FORK || self.finds_another_road(index);
            if able
                && self
                    .arcade
                    .as_mut()
                    .is_some_and(|run| run.fate.asks(index, kind))
            {
                self.screen = Screen::Cutscene {
                    kind,
                    page: 0,
                    t: 0.0,
                };
                return true;
            }
        }
        false
    }

    pub(crate) fn rival_wants_an_answer(&self) -> bool {
        self.fated().is_some_and(|run| {
            let rival = run.index < run.before_the_boss() && !self.meets_the_usurper();
            rival
                && !run.fate.answered(run.index)
                && (answers(run.climb(), run.index) || self.story_rival_cue(run.index))
        })
    }

    pub(crate) fn asks_for_an_answer(&mut self) -> bool {
        let kind = if self.meets_the_usurper() {
            scene::USURPER
        } else {
            scene::ANSWER
        };
        let wanted = kind == scene::USURPER || self.rival_wants_an_answer();
        let Some(run) = self.arcade.as_mut().filter(|_| wanted) else {
            return false;
        };
        let new = run.fate.asks(run.index, kind);
        if new {
            self.screen = Screen::Cutscene {
                kind,
                page: 0,
                t: 0.0,
            };
        }
        new
    }

    fn finds_another_road(&mut self, index: usize) -> bool {
        let (me, dice) = (self.sel.0, (crate::gfx::get_time() * 1000.0) as usize);
        let Some(run) = self.fated().filter(|run| !run.hunted()) else {
            return false;
        };
        if run.fate.asked.contains(&(index, scene::FORK)) || self.story_rival_cue(index) {
            return false;
        }
        let mates = self
            .team
            .as_ref()
            .map(|team| team.members[0].clone())
            .unwrap_or_default();
        let hunter = run.hunt.map(|hunt| hunt.foe);
        let free = |i: &usize| {
            let entry = &self.reg.chars[*i];
            let id = crate::boss::clean_id(&entry.id);
            let known = *i == me
                || Some(*i) == run.boss
                || Some(*i) == hunter
                || mates.contains(i)
                || run.ladder.contains(i);
            !known
                && !entry.broken.get()
                && !id.starts_with("npc_")
                && (!entry.boss || self.boss_progression.is_unlocked(id))
        };
        let mut others: Vec<usize> = (0..self.reg.chars.len()).filter(free).collect();
        if others.is_empty() {
            return false;
        }
        let turn = dice % others.len();
        others.rotate_left(turn);
        let here = self.strength(run.ladder[index]);
        let far = |i: &usize| (self.strength(*i) - here).abs();
        let other = others
            .into_iter()
            .take(ROADS_WEIGHED)
            .max_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(run) = self.arcade.as_mut() {
            run.fate.fork = other;
        }
        other.is_some()
    }

    pub(crate) fn strength(&self, who: usize) -> f32 {
        Rating::of(self.reg.chars[who].stats()).overall()
    }

    pub(crate) fn roads(&self) -> Option<[usize; 2]> {
        let run = self.fated()?;
        Some([*run.ladder.get(run.index)?, run.fate.fork?])
    }

    pub(crate) fn hard_road(&self, [here, there]: [usize; 2]) -> usize {
        usize::from(self.strength(there) > self.strength(here))
    }

    pub(crate) fn fate_picks(&mut self, pick: Pick) {
        let (beaten, roads) = (self.beaten_rival(), self.roads());
        let hard = roads.map(|roads| self.hard_road(roads));
        let hero = crate::boss::clean_id(&self.reg.chars[self.sel.0].id).to_string();
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        let index = run.index;
        let kind = match pick {
            Pick::Spare => {
                run.fate.sworn.extend(beaten);
                scene::SPARED
            }
            Pick::Seize => {
                run.fate.seized += 1;
                scene::SEIZED
            }
            Pick::Answer(mood) => {
                run.fate.mood = Some((index, mood));
                match mood {
                    Mood::Provoked => scene::PROVOKED,
                    Mood::Respected => scene::RESPECTED,
                    Mood::Silent => scene::SILENT,
                }
            }
            Pick::Pact(taken) => {
                run.fate.pact = Some(taken);
                if taken {
                    scene::SOLD
                } else {
                    scene::REFUSED
                }
            }
            Pick::Road(side) => {
                run.fate.road = hard.map(|hard| (index, hard == side));
                if let Some(foe) = roads.map(|roads| roads[side.min(1)]) {
                    self.takes_the_road_of(index, foe);
                }
                return self.arcade_goes_on();
            }
            Pick::Throne(sits) => {
                if sits {
                    Usurper::crown(&hero);
                }
                if sits {
                    scene::CROWNED
                } else {
                    scene::SHATTERED
                }
            }
        };
        self.screen = Screen::Cutscene {
            kind,
            page: 0,
            t: 0.0,
        };
    }

    fn takes_the_road_of(&mut self, index: usize, foe: usize) {
        if let Some(run) = self.arcade.as_mut() {
            run.ladder[index] = foe;
        }
        self.sel.1 = foe;
        self.sel.2 = self.arcade_stage_for(index, foe, false, 0);
        if let Some(team) = self.team.as_mut() {
            team.members[1] = vec![foe];
        }
    }

    pub(crate) fn arcade_goes_on(&mut self) {
        let boss = self.boss_idx();
        let Some(run) = self.arcade.as_ref() else {
            return;
        };
        let (index, count) = (run.index, boss_rungs(&run.ladder, run.index, boss));
        self.continue_arcade_fight(index, count > 0, count);
    }

    pub(crate) fn offers_the_throne(&self) -> bool {
        self.fated().is_some()
    }
}
