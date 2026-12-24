use super::assets::{self, Assets, Load};
use super::hud::Hud;
use std::rc::Rc;
use ume_arena3d::{Bout, Level};
use ume_arena3d_view::{Hero, Mode, Theater};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Setup { row: usize },
    Fight,
    Paused { cur: usize },
    Result { cur: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub hero: Hero,
    pub level: Level,
    pub camera: Mode,
}

pub struct Show {
    pub theater: Theater,
    pub bout: Bout,
}

pub struct Arena3d {
    pub choice: Choice,
    pub page: Page,
    pub show: Option<Show>,
    pub assets: Option<Rc<Assets>>,
    pub failed: bool,
    pub hud: Hud,
    pub held: u32,
    pub pressed: u32,
    pub seed: u32,
}

impl Default for Arena3d {
    fn default() -> Self {
        Arena3d {
            choice: Choice { hero: Hero::Alvor, level: Level::Normal, camera: Mode::Behind },
            page: Page::Setup { row: 0 },
            show: None,
            assets: None,
            failed: false,
            hud: Hud::default(),
            held: 0,
            pressed: 0,
            seed: 1,
        }
    }
}

impl Arena3d {
    pub(crate) fn fighting(&self) -> bool {
        self.page == Page::Fight
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn report(&self) -> String {
        let Some(show) = &self.show else { return format!("{{\"ready\":false,\"failed\":{}}}", self.failed) };
        let page = format!("{:?}", self.page).split(' ').next().unwrap_or_default().to_lowercase();
        let world = &show.bout.world;
        let sides = world.fighters.each_ref().map(|f| {
            format!("{{\"hp\":{:.1},\"energy\":{:.1},\"wins\":{},\"x\":{:.2},\"z\":{:.2}}}", f.hp, f.energy, f.wins, f.x, f.z)
        });
        format!(
            "{{\"ready\":true,\"page\":\"{page}\",\"camera\":\"{:?}\",\"hero\":\"{:?}\",\"round\":{},\"clock\":{:.2},\"sides\":[{}]}}",
            self.choice.camera,
            self.choice.hero,
            show.bout.round,
            show.bout.clock,
            sides.join(",")
        )
    }

    pub(super) fn heroes(&self) -> [Hero; 2] {
        [self.choice.hero, self.choice.hero.other()]
    }

    pub(super) fn ready(&mut self) -> bool {
        if self.assets.is_none() && !self.failed {
            match assets::load() {
                Load::Ready(assets) => self.assets = Some(assets),
                Load::Waiting => {}
                Load::Failed => self.failed = true,
            }
        }
        self.assets.is_some()
    }

    pub(super) fn stage(&mut self, demo: bool) {
        let Some(assets) = self.assets.clone() else { return };
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mut theater = Theater::new(&assets.kit, self.heroes(), self.choice.camera);
        theater.settle();
        let bout = if demo { Bout::exhibition(self.seed) } else { Bout::versus(self.choice.level, self.seed) };
        self.show = Some(Show { theater, bout });
        self.hud = Hud::default();
    }

    pub(super) fn close(&mut self) {
        self.show = None;
        self.assets = None;
        self.failed = false;
    }

    pub(super) fn swap_camera(&mut self) -> Mode {
        self.choice.camera = match self.choice.camera {
            Mode::Behind => Mode::Side,
            Mode::Side => Mode::Behind,
        };
        if let Some(show) = &mut self.show {
            show.theater.rail.mode = self.choice.camera;
            show.theater.rail.cut();
        }
        self.choice.camera
    }
}
