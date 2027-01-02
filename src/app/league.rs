use crate::app::{App, Mode, Screen};
use crate::i18n::tr3;
use crate::modes::league::{self, pool_slot, LeagueState, Report, Tier};
use crate::session::Session;
use std::cell::RefCell;

thread_local! {
    static STATE: RefCell<Option<LeagueState>> = const { RefCell::new(None) };
    static LAST: RefCell<Option<Report>> = const { RefCell::new(None) };
}

pub(crate) fn state() -> Option<LeagueState> {
    STATE.with(|s| s.borrow().clone())
}

pub(crate) fn set_state(s: Option<LeagueState>) {
    STATE.with(|c| *c.borrow_mut() = s);
}

pub(crate) fn with_state_mut<T>(f: impl FnOnce(&mut LeagueState) -> T) -> Option<T> {
    STATE.with(|s| s.borrow_mut().as_mut().map(f))
}

pub(crate) fn last() -> Option<Report> {
    LAST.with(|l| *l.borrow())
}

pub(crate) fn set_last(report: Option<Report>) {
    LAST.with(|l| *l.borrow_mut() = report);
}

pub(crate) fn install(s: LeagueState, report: Option<Report>) {
    set_state(Some(s));
    set_last(report);
}

impl App {
    pub(crate) fn league_pool(&self) -> Vec<usize> {
        let me = self.sel.0;
        let pool: Vec<usize> = self
            .opponent_pool()
            .into_iter()
            .filter(|&i| i != me && !self.reg.chars[i].broken.get())
            .collect();
        if !pool.is_empty() {
            return pool;
        }
        (0..self.reg.chars.len())
            .filter(|&i| !self.reg.chars[i].broken.get())
            .collect()
    }

    pub(crate) fn league_opponent(&self, st: &LeagueState) -> usize {
        let pool = self.league_pool();
        if pool.is_empty() {
            return self.sel.1.min(self.reg.chars.len().saturating_sub(1));
        }
        let slot = pool_slot(st.matches, st.opponent, pool.len());
        pool[slot % pool.len()]
    }

    pub(crate) fn league_stage(&self, st: &LeagueState) -> usize {
        let n = self.reg.stages.len();
        if n == 0 {
            0
        } else {
            (st.matches as usize * 5 + 1) % n
        }
    }

    pub(crate) fn league_begin(&mut self, me: usize) {
        let st = league::store::load();
        install(st, None);
        self.mode = Mode::League;
        self.sel.0 = me;
        self.story = None;
        self.survival = None;
        self.arcade = None;
        self.tower = None;
        self.tournament = None;
        self.team = None;
        self.session = None;
        self.audio.stop_music();
        self.screen = Screen::League { t: 0.0 };
    }

    pub(crate) fn league_confirm(&mut self) {
        let Some(st) = state() else { return };
        let foe = self.league_opponent(&st);
        let stage = self.league_stage(&st);
        self.sel.1 = foe;
        self.sel.2 = stage;
        self.team = None;
        self.session = None;
        set_last(None);
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }

    pub(crate) fn league_cycle(&mut self, dir: i32) {
        let len = self.league_pool().len();
        if len == 0 {
            return;
        }
        if let Some(s) = with_state_mut(|st| {
            st.opponent = ((st.opponent as i64 + dir as i64).rem_euclid(len as i64)) as u32;
            st.clone()
        }) {
            league::store::save(&s);
            self.audio.sfx("select");
        }
    }

    pub(crate) fn league_level(&self) -> Option<i32> {
        if self.mode != Mode::League {
            return None;
        }
        let st = state()?;
        let bonus = if st.series.is_some() { 1 } else { 0 };
        Some((st.tier().ai_level() + bonus).clamp(4, 8))
    }

    pub(crate) fn league_tune(&self, sess: &mut Session) {
        if self.mode != Mode::League || self.replaying.is_some() {
            return;
        }
        let Some(st) = state() else { return };
        let color = st.tier().color();
        if let Some(series) = st.series {
            let target = st.tier().next().unwrap_or(Tier::Master);
            let head = format!(
                "{} · {}",
                tr3("SÉRIE DE PROMOÇÃO", "PROMOTION SERIES", "SERIE DE ASCENSO"),
                target.label()
            );
            let need = league::SERIES_NEED.saturating_sub(series.wins).max(1);
            let sub = format!(
                "{} {} · {}",
                need,
                if need == 1 {
                    tr3(
                        "vitória para subir",
                        "win to advance",
                        "victoria para ascender",
                    )
                } else {
                    tr3(
                        "vitórias para subir",
                        "wins to advance",
                        "victorias para ascender",
                    )
                },
                if series.losses == 0 {
                    tr3("série limpa", "clean slate", "serie limpia")
                } else {
                    tr3("uma derrota", "one loss", "una derrota")
                }
            );
            sess.vfx.banner(&head, &sub, color);
        } else {
            let head = format!("{} · {}", tr3("LIGA", "LEAGUE", "LIGA"), st.tier().label());
            let sub = format!("{} LP · {}/{}", st.lp, st.wins, st.losses);
            sess.vfx.banner(&head, &sub, color);
        }
    }

    pub(crate) fn league_record(&mut self, winner: usize) {
        let perfect = self
            .session
            .as_ref()
            .and_then(|s| s.m.fighters.iter().find(|f| !f.is_helper && f.side == 0))
            .is_some_and(|f| f.life_max > 0.0 && f.life >= f.life_max * 0.99);
        let won = winner == 0;
        let report = with_state_mut(|st| {
            let report = st.apply(won, perfect);
            league::store::save(st);
            report
        });
        if let Some(report) = report {
            set_last(Some(report));
            self.audio
                .sfx(if report.promoted.is_some() || report.series_started {
                    "unlock"
                } else if won {
                    "confirm"
                } else {
                    "select"
                });
        }
        self.league_return();
    }

    pub(crate) fn league_return(&mut self) {
        self.session = None;
        self.team = None;
        self.replaying = None;
        self.audio.stop_music();
        self.screen = Screen::League { t: 0.0 };
    }

    pub(crate) fn league_quit(&mut self) {
        set_state(None);
        set_last(None);
        self.session = None;
        self.replaying = None;
        self.audio.stop_music();
        self.screen = Screen::Menu {
            cur: super::menu_return::slot(),
        };
    }
}
