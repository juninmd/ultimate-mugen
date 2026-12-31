use super::*;
use crate::session::Session;
use crate::story::StoryRun;
use ume_engine::matchs::GrudgeRule;

const LIFE_OF_HERO: f32 = 0.42;
const LIFE_PER_LEVEL: f32 = 0.06;
const STAGE: usize = 8;
const SEED: u32 = 16;
const AI_LEVELS: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Corner {
    who: usize,
    seed: u32,
    stage: usize,
    wave: usize,
    rule: GrudgeRule,
}

pub(crate) struct Joining(Option<GrudgeRule>);

impl Joining {
    pub(crate) fn enter(self, session: &mut Session) {
        session.m.grudge = None;
        let Some(rule) = self.0 else { return };
        let roots = session.m.root_indices();
        let life = roots
            .iter()
            .find(|&&i| session.m.fighters[i].side == 0)
            .map_or(1000.0, |&i| session.m.fighters[i].life_max);
        let Some(slot) = roots.iter().rposition(|&i| session.m.fighters[i].side == 1) else {
            return;
        };
        let f = &mut session.m.fighters[roots[slot]];
        f.life_max = life * (LIFE_OF_HERO + LIFE_PER_LEVEL * f32::from(rule.level)) / rule.life();
        f.life = f.life_max;
        session.m.bear_grudge(roots[slot], rule);
        session.sharpen(slot, AI_LEVELS);
    }
}

fn ahead(from: (usize, usize), steps: usize, waves: &[usize]) -> Option<(usize, usize)> {
    let (mut stage, mut wave) = from;
    for _ in 0..steps {
        wave += 1;
        if wave >= *waves.get(stage)? {
            stage += 1;
            wave = 1;
        }
    }
    (stage < waves.len() && wave < waves[stage]).then_some((stage, wave))
}

impl App {
    fn street_waves(&self, run: &StoryRun) -> Vec<usize> {
        (0..run.stage_count())
            .map(|stage| {
                StoryRun {
                    stage,
                    ..run.clone()
                }
                .stage_wave_count()
            })
            .collect()
    }

    pub(crate) fn nemesis_picks_a_corner(&mut self) {
        let Some(run) = self
            .story
            .clone()
            .filter(|_| self.mode == Mode::Story && self.replaying.is_none())
        else {
            return;
        };
        let passed = |corner: Corner| (corner.stage, corner.wave) < (run.stage, run.wave);
        if self
            .nemesis
            .corner
            .is_some_and(|corner| corner.seed == run.seed && !passed(corner))
        {
            return;
        }
        let me = self.sel.0;
        let free = |nemesis: &Nemesis| self.nemesis_slot(nemesis).filter(|&i| i != me);
        let hunter = self.nemesis.kept.hunter(|nemesis| free(nemesis).is_some());
        self.nemesis.corner = hunter.and_then(|nemesis| {
            let steps = 2
                + (run.seed.wrapping_add(
                    nemesis
                        .wins
                        .wrapping_mul(31)
                        .wrapping_add(run.stage as u32 * 7),
                ) % 3) as usize;
            let (stage, wave) = ahead((run.stage, run.wave), steps, &self.street_waves(&run))?;
            Some(Corner {
                who: free(nemesis)?,
                seed: run.seed,
                stage,
                wave,
                rule: nemesis.rule(),
            })
        });
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn nemesis_pack(&self) -> Option<String> {
        let entry = self.reg.chars.get(self.nemesis.corner?.who)?;
        (!entry.mugen).then(|| crate::web_sprites::pack_name(entry))
    }

    pub(crate) fn nemesis_on_the_street(&self, run: &StoryRun) -> Option<usize> {
        let here = |corner: &Corner| {
            corner.seed == run.seed && (corner.stage, corner.wave) == (run.stage, run.wave)
        };
        let hunting = |corner: &Corner| {
            corner.who < self.reg.chars.len()
                && self
                    .nemesis
                    .kept
                    .of(self.nemesis_id(corner.who))
                    .is_some_and(|nemesis| nemesis.hunting)
        };
        self.nemesis
            .corner
            .filter(|corner| here(corner) && !run.is_boss_fight() && hunting(corner))
            .map(|corner| corner.who)
    }

    pub(crate) fn nemesis_joining(&self, run: &StoryRun) -> Joining {
        Joining(
            self.nemesis_on_the_street(run)
                .and(self.nemesis.corner)
                .map(|corner| corner.rule),
        )
    }

    pub(crate) fn nemesis_rises_in_the_street(&mut self) -> bool {
        let Some(session) = self.session.as_ref().filter(|_| self.replaying.is_none()) else {
            return false;
        };
        let Some(at) = verdict::beater(&session.m) else {
            return false;
        };
        let hunted = session.m.grudge_index() == Some(at);
        let who = self
            .nemesis
            .corner
            .filter(|_| hunted)
            .map(|corner| corner.who);
        let Some(who) = who.or_else(|| self.nemesis_entry(session, at)) else {
            return false;
        };
        let place = self.story.as_ref().map_or(0, |run| {
            u64::from(run.seed) << SEED | (run.stage << STAGE | run.wave) as u64
        });
        let risen = self.nemesis_rises(who, at, place);
        let grown = self
            .nemesis
            .kept
            .of(self.nemesis_id(who))
            .map(Nemesis::rule)
            .filter(|_| risen && !hunted);
        if let (Some(rule), Some(corner)) = (
            grown,
            self.nemesis
                .corner
                .as_mut()
                .filter(|corner| corner.who == who),
        ) {
            corner.rule = rule;
        }
        risen
    }

    pub(crate) fn nemesis_falls_in_the_street(&mut self) -> bool {
        let who = self.nemesis.corner.map(|corner| corner.who);
        let Some(session) = self.session.as_mut().filter(|_| self.replaying.is_none()) else {
            return false;
        };
        let fallen = session
            .m
            .grudge_index()
            .is_some_and(|i| !session.m.fighters[i].alive);
        let Some(who) = who.filter(|_| fallen) else {
            return false;
        };
        session.m.grudge = None;
        self.nemesis.corner = None;
        if !self.nemesis_is_avenged(who) {
            return false;
        }
        self.screen = REVENGE_PAGE;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAVES: [usize; 3] = [4, 4, 4];

    #[test]
    fn the_street_ambush_skips_openings_and_bosses_and_ends_with_the_campaign() {
        assert_eq!(ahead((0, 0), 1, &WAVES), Some((0, 1)));
        assert_eq!(ahead((0, 0), 3, &WAVES), Some((0, 3)));
        assert_eq!(ahead((0, 3), 1, &WAVES), Some((1, 1)));
        assert_eq!(ahead((0, 4), 2, &WAVES), Some((1, 2)));
        assert_eq!(ahead((2, 3), 1, &WAVES), None);
        for steps in 1..=3 {
            for from in (0..3).flat_map(|stage| (0..=4).map(move |wave| (stage, wave))) {
                if let Some((stage, wave)) = ahead(from, steps, &WAVES) {
                    assert!((stage, wave) > from && wave > 0 && wave < WAVES[stage]);
                }
            }
        }
    }
}
