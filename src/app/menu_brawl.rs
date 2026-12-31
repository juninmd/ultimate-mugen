use crate::app::App;
use crate::gfx::*;
use crate::ui::*;
mod sim;
#[cfg(test)]
mod sim_tests;
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

pub(super) const ROSTER: [&str; 6] = [
    "npc_brute",
    "npc_razor",
    "npc_spitfire",
    "npc_brute",
    "npc_colossus",
    "npc_phantom",
];
pub(super) const BASE_ANIMS: [i32; 7] = [0, 20, 5000, 5001, 5050, 5110, 5120];
pub(super) const STRIKES: [&str; 3] = ["jab", "strong", "lkick"];
pub(super) const X_MIN: f32 = 660.0;
pub(super) const X_MAX: f32 = 1230.0;
pub(super) const GROUND: f32 = 530.0;
pub(super) const LANE_DEPTH: f32 = 54.0;
pub(super) const HEIGHT: f32 = 196.0;
pub(super) const WALK_SPEED: f32 = 95.0;
pub(super) const REACH: f32 = 78.0;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Phase {
    Idle,
    Walk,
    Strike,
    Hurt,
    Fall,
    Lie,
    Rise,
}

pub(super) struct Brawler {
    pub(super) id: &'static str,
    pub(super) x: f32,
    pub(super) lane: f32,
    pub(super) face: f32,
    pub(super) phase: Phase,
    pub(super) t: f32,
    pub(super) pause: f32,
    pub(super) strike: i32,
    pub(super) foe: usize,
    pub(super) landed: bool,
    pub(super) taken: u32,
}

pub(super) struct Spark {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) t: f32,
}

pub(super) struct Loaded {
    pub(super) def: Arc<CharDef>,
    pub(super) strikes: Vec<i32>,
}

pub struct MenuBrawl {
    pub(super) loaded: HashMap<&'static str, Loaded>,
    pub(super) fighters: Vec<Brawler>,
    pub(super) sparks: Vec<Spark>,
    pub(super) seed: u32,
}

impl Default for MenuBrawl {
    fn default() -> Self {
        let fighters = ROSTER
            .iter()
            .enumerate()
            .map(|(i, id)| Brawler {
                id,
                x: X_MIN + (X_MAX - X_MIN) * (i as f32 + 0.5) / ROSTER.len() as f32,
                lane: (i % 3) as f32 / 2.0,
                face: if i % 2 == 0 { 1.0 } else { -1.0 },
                phase: Phase::Idle,
                t: 0.0,
                pause: 0.05 * i as f32,
                strike: 0,
                foe: 0,
                landed: false,
                taken: 0,
            })
            .collect();
        MenuBrawl {
            loaded: HashMap::new(),
            fighters,
            sparks: Vec::new(),
            seed: 0x9e37_79b9,
        }
    }
}

impl App {
    fn brawl_load_next(&mut self) {
        for id in ROSTER {
            if self.menu_brawl.loaded.contains_key(id) {
                continue;
            }
            let Some(i) = self
                .reg
                .chars
                .iter()
                .position(|c| !c.mugen && c.id.ends_with(id))
            else {
                self.menu_brawl.loaded.insert(
                    id,
                    Loaded {
                        def: Arc::new(CharDef::empty(id)),
                        strikes: Vec::new(),
                    },
                );
                continue;
            };
            let crate::registry::Src::Native(nc) = self.reg.chars[i].src.clone() else {
                continue;
            };
            if cfg!(target_arch = "wasm32") && !ume_native::has_sprite_pack(&nc.id) {
                continue;
            }
            let numbers = ume_native::anim_numbers(&nc);
            let strikes: Vec<i32> = STRIKES
                .iter()
                .filter_map(|n| numbers.get(*n).copied())
                .collect();
            let wanted: Vec<i32> = BASE_ANIMS
                .iter()
                .copied()
                .chain(strikes.iter().copied())
                .collect();
            let def = Arc::new(ume_native::compile_native_with(&nc, 1, true, Some(&wanted)));
            self.menu_brawl.loaded.insert(id, Loaded { def, strikes });
            return;
        }
    }

    pub(super) fn menu_brawl_draw(&mut self) {
        if !crate::lite::backdrop() {
            return;
        }
        self.brawl_load_next();
        self.menu_brawl.step(get_frame_time().min(0.05));
        let clock = self.preview_t;
        let mut order: Vec<usize> = (0..self.menu_brawl.fighters.len()).collect();
        order.sort_by(|&a, &b| {
            self.menu_brawl.fighters[a]
                .lane
                .total_cmp(&self.menu_brawl.fighters[b].lane)
        });
        for i in order {
            let (id, x, lane, face, phase, t, strike) = {
                let f = &self.menu_brawl.fighters[i];
                (f.id, f.x, f.lane, f.face, f.phase, f.t, f.strike)
            };
            let Some(def) = self.menu_brawl.loaded.get(id).map(|l| l.def.clone()) else {
                continue;
            };
            if def.anims.is_empty() {
                continue;
            }
            let (anim, at) = match phase {
                Phase::Idle => (0, clock + i as f32),
                Phase::Walk => (20, clock + i as f32),
                Phase::Strike => (strike, t),
                Phase::Hurt => (5000, t),
                Phase::Fall => (5050, t),
                Phase::Lie => (5110, t),
                Phase::Rise => (5120, t),
            };
            let ground = GROUND + lane * LANE_DEPTH;
            let height = HEIGHT * (0.86 + 0.28 * lane);
            let e = self.char_extent(&def);
            let k = height / (e[1] - e[0]);
            let mirror = face < 0.0;
            let sgn = if mirror { -1.0 } else { 1.0 };
            let s = self.ui.s;
            draw_ellipse(
                self.ui.x(x),
                self.ui.y(ground + 4.0),
                52.0 * s,
                8.0 * s,
                0.0,
                Color::new(0.0, 0.0, 0.0, 0.4),
            );
            let shade = 0.72 + 0.2 * lane;
            self.char_tint = Color::new(shade, shade * 0.92, shade * 1.05, 0.92);
            self.draw_char_k(
                &def,
                anim,
                at,
                x - sgn * (e[2] + e[3]) * 0.5 * k,
                ground - e[1] * k,
                k,
                mirror,
            );
        }
        self.char_tint = WHITE;
        for sp in &self.menu_brawl.sparks {
            let a = 1.0 - sp.t / 0.2;
            glow(
                self.ui.x(sp.x),
                self.ui.y(sp.y),
                46.0 * self.ui.s * (0.6 + sp.t * 4.0),
                Color::new(1.0, 0.82, 0.4, 0.8 * a),
            );
        }
    }
}
