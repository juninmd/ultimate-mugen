use super::*;
use crate::nemesis::{Nemesis, Rise, Rivalries};
use crate::render::still::Still;
use mark::Head;

mod hunt;
mod mark;
mod overlay;
mod pages;
mod street;
mod verdict;

const RISE: u8 = 40;
const AMBUSH: u8 = 41;
const REVENGE: u8 = 42;
const RIVAL_SCENE: u8 = 10;
pub(crate) const RISE_PAGE: Screen = Screen::Cutscene {
    kind: RISE,
    page: 0,
    t: 0.0,
};
const AMBUSH_PAGE: Screen = Screen::Cutscene {
    kind: AMBUSH,
    page: 0,
    t: 0.0,
};
const REVENGE_PAGE: Screen = Screen::Cutscene {
    kind: REVENGE,
    page: 0,
    t: 0.0,
};

pub(crate) fn is_page(kind: u8) -> bool {
    (RISE..=REVENGE).contains(&kind)
}

#[derive(Default)]
pub struct Memoir {
    pub kept: Rivalries,
    told: Option<Told>,
    settled: Option<u32>,
    grown: Vec<(usize, u64)>,
    corner: Option<street::Corner>,
    heads: std::collections::HashMap<String, Option<Head>>,
}

struct Told {
    nemesis: Nemesis,
    who: usize,
    rise: Rise,
    still: Option<Still>,
}

impl Memoir {
    pub fn load() -> Memoir {
        Memoir {
            kept: Rivalries::load(),
            ..Memoir::default()
        }
    }
}

impl App {
    fn nemesis_id(&self, i: usize) -> &str {
        let id = self.reg.chars[i].id.as_str();
        id.strip_prefix("umf:").unwrap_or(id)
    }

    fn nemesis_slot(&self, nemesis: &Nemesis) -> Option<usize> {
        (0..self.reg.chars.len())
            .find(|&i| self.nemesis_id(i) == nemesis.id && !self.reg.chars[i].broken.get())
    }

    fn nemesis_entry(&self, session: &crate::session::Session, at: usize) -> Option<usize> {
        let id = session.m.fighters[at].def.id.as_str();
        if let Some(i) = (0..self.reg.chars.len()).find(|&i| self.nemesis_id(i) == id) {
            return Some(i);
        }
        let slot = session
            .m
            .root_indices()
            .into_iter()
            .filter(|&i| session.m.fighters[i].side == 1)
            .position(|i| i == at)?;
        self.team
            .as_ref()
            .map_or(Some(self.sel.1), |team| team.members[1].get(slot).copied())
    }

    fn nemesis_page_done(&mut self, kind: u8) {
        self.nemesis.told = None;
        self.audio.sfx("confirm");
        let street = self.mode == Mode::Story;
        self.screen = match kind {
            RISE if street => Screen::Story { t: 0.0 },
            RISE => Screen::Results { winner: 1, cur: 0 },
            AMBUSH
                if self
                    .arcade
                    .as_ref()
                    .is_some_and(|run| self.story_rival_cue(run.index)) =>
            {
                Screen::Cutscene {
                    kind: RIVAL_SCENE,
                    page: 0,
                    t: 0.0,
                }
            }
            AMBUSH => Screen::Vs { t: 0.0, step: 0 },
            _ if street => {
                self.screen = Screen::Fight;
                return self.story_win();
            }
            _ => Screen::Results { winner: 0, cur: 0 },
        };
    }

    pub(super) fn nemesis_page(&mut self, kind: u8, t: f32) {
        if self.nemesis.told.is_none() {
            return self.nemesis_page_done(kind);
        }
        let t = t + get_frame_time();
        self.screen = Screen::Cutscene { kind, page: 0, t };
        let shown = if crate::tweaks::current().reduce_motion {
            99.0
        } else {
            t
        };
        match kind {
            RISE => self.nemesis_rise_page(shown),
            AMBUSH => self.nemesis_ambush_page(shown),
            _ => self.nemesis_revenge_page(shown),
        }
        let pressed = self.c.pressed(nav::OK | nav::START | nav::BACK)
            || is_key_pressed(KeyCode::Space)
            || self.tap_any();
        if pressed && t > pages::READ {
            self.nemesis_page_done(kind);
        }
    }
}
