use super::power_arena::{ARENA_HALF_WIDTH, ARENA_P1_SPAWN_X, ARENA_P2_SPAWN_X};
use super::{Match, V2};
use crate::fighter::GetHitVars;

pub const SWARM_MAX_TOTAL: u32 = 100;
const RESPAWN_DELAY: u32 = 90;
const SPAWN_GRACE: i32 = 40;
const SPAWN_NEAR: f32 = 600.0;
const SPAWN_FAR: f32 = 1500.0;
const SPAWN_ROOM: f32 = 30.0;
const WAIT_BAND: usize = 8;
const SPAWN_TRIES: usize = 8;
const TEAM_SPACING: f32 = 44.0;
const FIGHTERS_PER_TILE: f32 = 6.0;
const MAX_TILES: u32 = 7;
pub const ARENA_MAP_SCALE: u32 = 5;
const ROUND_TICKS: i32 = 20 * 60 * 60;

#[derive(Clone, Debug)]
pub struct Swarm {
    pub total: u32,
    pub spawned: u32,
    pub kills: u32,
    slots: Vec<Slot>,
    pub(super) duels: super::duel::Duels,
    pub teams: usize,
}

#[derive(Clone, Debug)]
struct Slot {
    fighter: usize,
    counted: bool,
    cooldown: u32,
}

impl Swarm {
    pub fn remaining(&self) -> u32 {
        self.total - self.kills
    }

    pub fn on_field(&self) -> usize {
        self.slots.len()
    }

    pub(super) fn band(&self, fighter: usize) -> usize {
        self.slots
            .iter()
            .position(|s| s.fighter == fighter)
            .unwrap_or(0)
            / WAIT_BAND
    }
}

pub fn arena_tiles(fighters: usize) -> u32 {
    let wanted = (fighters as f32 / FIGHTERS_PER_TILE).ceil().max(1.0) as u32;
    (wanted | 1).min(MAX_TILES) * ARENA_MAP_SCALE
}

impl Match {
    pub fn enable_swarm(&mut self, total: u32) {
        let foes: Vec<usize> = self
            .root_indices()
            .into_iter()
            .filter(|&i| self.fighters[i].side == 1)
            .collect();
        let players: Vec<usize> = self
            .root_indices()
            .into_iter()
            .filter(|&i| self.fighters[i].side == 0)
            .collect();
        if foes.is_empty() || players.is_empty() {
            return;
        }
        let total = total.clamp(foes.len() as u32, SWARM_MAX_TOTAL);
        let tiles = arena_tiles(players.len() + foes.len());
        self.arena_half = ARENA_HALF_WIDTH * tiles as f32;
        self.stage.bound_left = -self.arena_half;
        self.stage.bound_right = self.arena_half;
        self.timer = ROUND_TICKS;
        self.round_ticks = ROUND_TICKS;
        self.swarm = Some(Swarm {
            total,
            spawned: foes.len() as u32,
            kills: 0,
            slots: foes
                .iter()
                .map(|&fighter| Slot {
                    fighter,
                    counted: false,
                    cooldown: 0,
                })
                .collect(),
            duels: Default::default(),
            teams: 2,
        });
        let crowd = foes.len() > 1 || players.len() > 1;
        for (k, &i) in players.iter().enumerate() {
            let step = (k as f32 / 2.0).ceil() * TEAM_SPACING;
            let x = if k % 2 == 0 { -step } else { step };
            self.fighters[i].pos.x = if crowd { x } else { ARENA_P1_SPAWN_X };
            self.fighters[i].facing = 1.0;
        }
        if crowd {
            for &i in &foes {
                let (x, y) = self.spawn_point(i);
                self.place_foe(i, x, y);
            }
        } else if let Some(&i) = foes.first() {
            self.fighters[i].pos.x = ARENA_P2_SPAWN_X;
            self.fighters[i].facing = -1.0;
        }
        self.refresh_duels();
        self.update_camera();
    }

    pub fn swarm_pending(&self) -> bool {
        self.swarm.as_ref().is_some_and(|s| s.spawned < s.total)
    }

    pub(super) fn swarm_focus(&self) -> Option<(f32, f32)> {
        if self.swarm.is_none() && !self.holds_court() {
            return None;
        }
        let spread = |only_alive: bool| {
            self.roots()
                .filter(|f| f.side == 0 && !f.destroyed && (f.alive || !only_alive))
                .fold(None, |acc: Option<(f32, f32)>, f| {
                    Some(acc.map_or((f.pos.x, f.pos.x), |(lo, hi)| {
                        (lo.min(f.pos.x), hi.max(f.pos.x))
                    }))
                })
        };
        spread(true).or_else(|| spread(false))
    }

    pub(super) fn swarm_step(&mut self) {
        self.refresh_duels();
        if self.swarm.is_none() || self.round_state < 2 {
            return;
        }
        let live = self.round_state == 2;
        let mut respawn: Vec<usize> = Vec::new();
        if let Some(swarm) = self.swarm.as_mut() {
            for slot in swarm.slots.iter_mut() {
                let down =
                    !self.fighters[slot.fighter].alive || self.fighters[slot.fighter].life <= 0.0;
                if !down {
                    continue;
                }
                if !slot.counted {
                    slot.counted = true;
                    slot.cooldown = RESPAWN_DELAY;
                    swarm.kills += 1;
                } else if !live {
                    continue;
                } else if slot.cooldown > 1 {
                    slot.cooldown -= 1;
                } else if swarm.spawned < swarm.total {
                    swarm.spawned += 1;
                    slot.counted = false;
                    respawn.push(slot.fighter);
                }
            }
        }
        for i in respawn {
            let (x, y) = self.spawn_point(i);
            self.place_foe(i, x, y);
        }
    }

    fn spawn_point(&mut self, spawning: usize) -> (f32, f32) {
        let half = self.arena_half - 70.0;
        let (lo, hi) = self.swarm_focus().unwrap_or((0.0, 0.0));
        let far = SPAWN_FAR
            .max(SPAWN_NEAR + self.swarm.as_ref().map_or(0, |s| s.on_field()) as f32 * SPAWN_ROOM);
        let (mut x, mut widest) = (0.0, f32::MIN);
        for _ in 0..SPAWN_TRIES {
            let reach = SPAWN_NEAR + self.random() * (far - SPAWN_NEAR);
            let candidate = (if self.random() < 0.5 {
                lo - reach
            } else {
                hi + reach
            })
            .clamp(-half, half);
            let gap = self
                .roots()
                .filter(|f| f.alive && !f.destroyed && f.id != self.fighters[spawning].id)
                .map(|f| (f.pos.x - candidate).abs())
                .fold(f32::MAX, f32::min);
            if gap > widest {
                (x, widest) = (candidate, gap);
            }
        }
        let layout = self.arena_layout();
        let local = layout.local(x);
        let fits = |&&(l, r, _): &&(f32, f32, f32)| local >= l && local <= r;
        let choices = 1 + layout.platforms.iter().filter(fits).count();
        let pick = ((self.random() * choices as f32) as usize).min(choices - 1);
        let top = if pick == 0 {
            0.0
        } else {
            layout
                .platforms
                .iter()
                .filter(fits)
                .nth(pick - 1)
                .map_or(0.0, |p| p.2)
        };
        (x, top)
    }

    pub(super) fn place_foe(&mut self, i: usize, x: f32, y: f32) {
        self.elixir_release(i);
        let toward = self
            .roots()
            .filter(|f| f.side == 0 && f.alive)
            .map(|f| f.pos.x)
            .min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()))
            .unwrap_or(0.0);
        let in_play = self.round_state == 2;
        {
            let f = &mut self.fighters[i];
            f.destroyed = false;
            f.pos = V2 { x, y };
            f.vel = V2::default();
            f.ground_level = y;
            f.facing = if toward >= x { 1.0 } else { -1.0 };
            f.life = f.life_max;
            f.alive = true;
            f.revert_form();
            f.reset_passive_for_round();
            f.reset_potential();
            f.hit_pause = 0;
            f.hit_shake = 0;
            f.targets.clear();
            f.bind = None;
            f.hitdef_active = false;
            f.asserts = 0;
            f.angle_draw = false;
            f.draw_scale = [1.0, 1.0];
            f.sprite_transform = None;
            f.move_type = 'I';
            f.state_type = 'S';
            f.unhittable = SPAWN_GRACE;
            f.st_def = f.def.clone();
            f.ghv = GetHitVars::default();
            f.sysvars = [0; 5];
            f.ctrl = in_play;
        }
        crate::ikemen::life::reset_for_round(self, i);
        let def = self.fighters[i].def.clone();
        self.change_state(i, 0, def);
    }
}
