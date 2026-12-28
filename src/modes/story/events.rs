mod cast;
mod catalog;
mod deck;
pub mod life;
mod scene;
#[cfg(all(test, fighters))]
mod tests;
mod threats;
pub mod words;

pub use catalog::{catalog, Thing};
pub use deck::{deal, fork, Kind};
pub(crate) use life::scene::draw_puddles;
pub(crate) use scene::{darken, draw_dangers, draw_fuse, draw_marks};

use crate::session::Pilot;
use deck::Dice;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::ObjectEvent;

const NEWS_TICKS: i32 = 260;
const BOSS_RAGE_LIFE: f32 = 0.5;

#[derive(Clone)]
pub struct Guest {
    pub def: Arc<CharDef>,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct News {
    pub title: &'static str,
    pub text: String,
    pub age: i32,
}

pub struct Setup {
    pub seed: u32,
    pub stage: usize,
    pub wave: usize,
    pub roads: [Option<Kind>; 2],
    pub boss: bool,
    pub arena: &'static str,
    pub level: i32,
    pub guest: Option<Guest>,
    pub gated: bool,
}

pub struct StreetEvents {
    setup: Setup,
    pub fork: [Option<Kind>; 2],
    pub now: Option<Kind>,
    pub lower: bool,
    pub news: Option<News>,
    pub life: life::StreetLife,
    clock: i32,
    volleys: i32,
    dice: Dice,
    object: Option<usize>,
    guest_id: Option<u32>,
    joined: bool,
}

fn hero(m: &Match) -> Option<usize> {
    m.fighters.iter().position(|f| !f.is_helper && f.side == 0)
}

impl StreetEvents {
    pub fn new(setup: Setup) -> StreetEvents {
        let mut open = setup
            .roads
            .into_iter()
            .flatten()
            .filter(|k| setup.guest.is_some() || !k.needs_guest());
        let fork = [open.next(), open.next()];
        let dice = Dice::new(setup.seed ^ ((setup.stage as u32) << 8) ^ setup.wave as u32);
        let life = life::StreetLife::new(
            setup.seed,
            setup.stage,
            setup.wave,
            setup.arena,
            setup.boss,
        );
        let now = if setup.gated { None } else { fork[0] };
        StreetEvents {
            setup,
            fork,
            now,
            lower: false,
            news: None,
            life,
            clock: 0,
            volleys: 0,
            dice,
            object: None,
            guest_id: None,
            joined: false,
        }
    }

    pub fn guest_name(&self) -> &str {
        self.setup.guest.as_ref().map_or("", |g| g.name.as_str())
    }

    pub fn waits_at_the_fork(&self) -> bool {
        self.setup.gated && self.now.is_none() && self.fork[1].is_some()
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn report(&self, m: &Match) -> String {
        let name = |kind: Option<Kind>| kind.map_or("null".into(), |k| format!("\"{}\"", k.key()));
        format!(
            "{{\"now\":{},\"roads\":[{},{}],\"fork\":{},\"gate\":{},\"clock\":{},\"dangers\":{},\"dark\":{:.2},\"guest\":{},\"life\":{}}}",
            name(self.now),
            name(self.fork[0]),
            name(self.fork[1]),
            self.waits_at_the_fork(),
            m.lanes.gate,
            self.clock,
            m.objects.dangers.len(),
            m.objects.dark,
            self.guest_id.is_some(),
            self.life.report()
        )
    }

    fn tell(&mut self, title: &'static str, text: String) {
        self.news = Some(News {
            title,
            text,
            age: 0,
        });
    }

    pub fn step(&mut self, m: &mut Match, pilots: &mut Vec<Pilot>, sounds: &mut Vec<&'static str>) {
        if let Some(news) = self.news.as_mut() {
            news.age += 1;
        }
        self.news.take_if(|news| news.age > NEWS_TICKS);
        if m.lanes.gate {
            self.lower =
                hero(m).is_some_and(|i| m.fighters[i].lane > (m.lanes.far + m.lanes.near) * 0.5);
            return;
        }
        if self.setup.gated && self.now.is_none() && !self.setup.boss {
            let pick = usize::from(self.lower && self.fork[1].is_some());
            self.now = self.fork[pick];
        }
        if m.is_lane_scrolling() || m.pause.is_some() {
            return;
        }
        match m.round_state {
            2 => {}
            3 => return self.calm(m),
            _ => return,
        }
        self.keep_the_ally_honest(m);
        let road_is_busy = matches!(self.now, Some(Kind::Traffic | Kind::Barrage));
        if let Some(tale) = self.life.step(m, sounds, road_is_busy) {
            self.tell(tale.title, tale.text.to_string());
        }
        if self.setup.boss {
            return self.boss_rage(m, sounds);
        }
        let Some(kind) = self.now else { return };
        if self.clock == 0 {
            self.tell(words::label(kind), words::tip(kind, self.guest_name()));
            sounds.push("danger");
            self.place(kind, m);
        }
        self.clock += 1;
        match kind {
            Kind::Traffic => self.traffic(m, 1.0, sounds),
            Kind::Barrage => self.barrage(m, 3, 118, sounds),
            Kind::Blackout => m.objects.dark = threats::darkness(self.clock),
            Kind::Bomb => self.bomb(m),
            Kind::Drums => {}
            Kind::Ambush => self.ambush(m, pilots, sounds),
            Kind::Reinforce => self.reinforce(m, pilots, sounds),
            Kind::Captive => self.captive(m, pilots, sounds),
            Kind::Rival => self.rival(m, pilots, sounds),
        }
    }

    fn boss_rage(&mut self, m: &mut Match, sounds: &mut Vec<&'static str>) {
        let raging = m
            .roots()
            .any(|f| f.side == 1 && f.life < f.life_max * BOSS_RAGE_LIFE);
        if self.clock == 0 {
            if raging {
                self.clock = 1;
                self.tell(
                    words::label(Kind::Barrage),
                    words::arena_wakes().to_string(),
                );
                sounds.push("danger");
            }
            return;
        }
        self.clock += 1;
        self.barrage(m, 2, 210, sounds);
    }

    fn calm(&mut self, m: &mut Match) {
        self.life.calm(m);
        m.objects.dangers.retain(|danger| danger.gentle);
        m.objects.dark *= 0.9;
        for b in m.objects.breakables.iter_mut().filter(|b| b.defusable) {
            b.fuse = 0;
            b.blast_radius = 0.0;
        }
    }

    pub fn saw(&mut self, event: &ObjectEvent) {
        match event {
            ObjectEvent::Defused { .. } => {
                self.tell(words::label(Kind::Bomb), words::defused().to_string())
            }
            ObjectEvent::Broken { index }
                if Some(*index) == self.object && self.now == Some(Kind::Captive) =>
            {
                self.joined = true
            }
            _ => {}
        }
    }
}

pub fn forced() -> Option<Kind> {
    #[cfg(target_arch = "wasm32")]
    let key = crate::query_params()
        .into_iter()
        .find(|(k, _)| k == "e2e_event")
        .map(|(_, v)| v);
    #[cfg(not(target_arch = "wasm32"))]
    let key = std::env::var("UME_EVENT").ok();
    key.and_then(|key| Kind::from_key(&key))
}
