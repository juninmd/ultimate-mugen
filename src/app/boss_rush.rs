use crate::app::{App, Mode, Screen};
use crate::boss::{clean_id, FINAL_BOSSES};
use crate::i18n::tr3;
use crate::modes::boss_rush::{BossRushRun, Phase, RushModifier};
use crate::session::Session;
use std::cell::RefCell;

thread_local! { static RUN: RefCell<Option<BossRushRun>> = RefCell::new(None); static BEST: RefCell<u64> = RefCell::new(0); }
pub(crate) fn with_run<T>(f: impl FnOnce(&BossRushRun) -> T) -> Option<T> {
    RUN.with(|r| r.borrow().as_ref().map(f))
}
pub(crate) fn with_run_mut<T>(f: impl FnOnce(&mut BossRushRun) -> T) -> Option<T> {
    RUN.with(|r| r.borrow_mut().as_mut().map(f))
}
pub(crate) fn set_run(run: Option<BossRushRun>) {
    RUN.with(|r| *r.borrow_mut() = run);
}
pub(crate) fn best() -> u64 {
    BEST.with(|b| *b.borrow())
}
fn note_best(score: i64) {
    if score > 0 {
        BEST.with(|b| {
            let mut v = b.borrow_mut();
            let s = score as u64;
            if s > *v {
                *v = s;
            }
        });
    }
}

impl App {
    pub(crate) fn boss_rush_begin(&mut self, me: usize) {
        let mut bosses = Vec::new();
        for id in FINAL_BOSSES {
            if let Some(idx) = (0..self.reg.chars.len()).find(|&i| {
                let c = &self.reg.chars[i];
                !c.broken.get() && clean_id(&c.id) == id
            }) {
                bosses.push((idx, (*id).to_string()));
            }
        }
        if bosses.is_empty() {
            for i in 0..self.reg.chars.len() {
                if self.reg.chars[i].boss && !self.reg.chars[i].broken.get() {
                    bosses.push((i, clean_id(&self.reg.chars[i].id).to_string()));
                }
            }
        }
        self.mode = Mode::BossRush;
        self.sel.0 = me;
        self.story = None;
        self.survival = None;
        self.arcade = None;
        self.tower = None;
        self.tournament = None;
        self.team = None;
        set_run(Some(BossRushRun::new(&bosses)));
        self.session = None;
        self.audio.stop_music();
        self.screen = Screen::BossRush { t: 0.0 };
    }

    pub(crate) fn boss_rush_prepare_fight(&mut self) {
        let Some((foe, stage)) = with_run(|run| {
            let f = run.current()?;
            Some((f.char_idx, 0usize))
        })
        .flatten() else {
            return;
        };
        let stage = self.boss_stage_idx(foe);
        self.sel.1 = foe;
        self.sel.2 = stage;
        self.team = None;
        self.session = None;
        self.screen = Screen::Vs { t: 0.0, step: 0 };
        let _ = stage;
    }

    pub(crate) fn boss_rush_level(&self) -> Option<i32> {
        if self.mode != Mode::BossRush {
            return None;
        }
        with_run(|run| (5 + run.cursor as i32 / 2).clamp(5, 8))
    }

    pub(crate) fn boss_rush_tune(&self, sess: &mut Session) {
        if self.mode != Mode::BossRush || self.replaying.is_some() {
            return;
        }
        let Some((modifier, cursor, total)) =
            with_run(|run| run.current().map(|f| (f.modifier, run.cursor, run.total()))).flatten()
        else {
            return;
        };
        apply_boss_rush_modifier(sess, modifier);
        sess.vfx.banner(
            &format!("{} {}/{}", tr3("CHEFE", "BOSS", "JEFE"), cursor + 1, total),
            modifier.label(),
            modifier.color(),
        );
    }

    fn boss_rush_fight_score(&self) -> i64 {
        self.session
            .as_ref()
            .map(|s| {
                s.m.fighters
                    .iter()
                    .filter(|f| !f.is_helper && f.side == 0)
                    .map(|f| f.score_total as i64)
                    .sum()
            })
            .unwrap_or(0)
    }

    pub(crate) fn boss_rush_remaining_life(&self) -> f32 {
        self.session
            .as_ref()
            .and_then(|s| s.m.fighters.iter().find(|f| !f.is_helper && f.side == 0))
            .map(|f| {
                if f.life_max > 0.0 {
                    (f.life / f.life_max).clamp(0.0, 1.0)
                } else {
                    1.0
                }
            })
            .unwrap_or(1.0)
    }

    pub(crate) fn boss_rush_win(&mut self) {
        let gained = self.boss_rush_fight_score();
        let remaining = self.boss_rush_remaining_life();
        let became_victory = with_run_mut(|run| {
            run.won_fight(gained, remaining, 0.12, 0);
            run.phase == Phase::Victory
        })
        .unwrap_or(false);
        if became_victory {
            if let Some(score) = with_run(|r| r.score) {
                note_best(score);
            }
        }
        self.session = None;
        self.audio.stop_music();
        self.screen = Screen::BossRush { t: 0.0 };
    }

    pub(crate) fn boss_rush_loss(&mut self) {
        let gained = self.boss_rush_fight_score();
        with_run_mut(|run| run.lost_fight(gained, 0));
        if let Some(score) = with_run(|r| r.score) {
            note_best(score);
        }
        self.session = None;
        self.audio.stop_music();
        self.screen = Screen::BossRush { t: 0.0 };
    }

    pub(crate) fn boss_rush_quit(&mut self) {
        set_run(None);
        self.session = None;
        self.audio.stop_music();
        self.screen = Screen::Menu { cur: 17 };
    }

    pub(crate) fn boss_rush_confirm(&mut self) {
        let Some(phase) = with_run(|r| r.phase) else {
            return;
        };
        match phase {
            Phase::Ladder => self.boss_rush_prepare_fight(),
            Phase::Defeated => {
                with_run_mut(|r| r.retry_current());
                self.boss_rush_prepare_fight();
            }
            Phase::Victory => self.boss_rush_quit(),
        }
    }
}

fn apply_boss_rush_modifier(sess: &mut Session, m: RushModifier) {
    match m {
        RushModifier::WarmUp => {}
        RushModifier::Overclock => {
            sess.set_speed((sess.speed() * 1.25).min(1.5));
        }
        RushModifier::GlassCannon => {
            for f in sess.m.fighters.iter_mut().filter(|f| !f.is_helper) {
                f.attack_mul *= 1.6;
            }
        }
        RushModifier::Blitz => {
            sess.m.round_ticks = 30 * 60;
            sess.m.timer = 30 * 60;
        }
        RushModifier::IronWall => {
            for f in sess
                .m
                .fighters
                .iter_mut()
                .filter(|f| !f.is_helper && f.side == 1)
            {
                f.life_max *= 1.45;
                f.life = f.life_max;
            }
        }
        RushModifier::SuddenDeath => {
            sess.m.rounds_to_win = 1;
            for f in sess.m.fighters.iter_mut().filter(|f| !f.is_helper) {
                f.life_max = (f.life_max * 0.55).max(1.0);
                f.life = f.life_max;
            }
        }
        RushModifier::PowerSurge => {
            for f in sess.m.fighters.iter_mut().filter(|f| !f.is_helper) {
                f.power = f.power_max;
            }
        }
        RushModifier::BloodMoon => {
            for f in sess
                .m
                .fighters
                .iter_mut()
                .filter(|f| !f.is_helper && f.side == 1)
            {
                f.life_max *= 1.35;
                f.life = f.life_max;
                f.attack_mul *= 1.2;
            }
        }
        RushModifier::FinalReckoning => {
            sess.set_speed((sess.speed() * 1.2).min(1.5));
            for f in sess
                .m
                .fighters
                .iter_mut()
                .filter(|f| !f.is_helper && f.side == 1)
            {
                f.life_max *= 1.35;
                f.life = f.life_max;
                f.attack_mul *= 1.2;
            }
        }
    }
}
