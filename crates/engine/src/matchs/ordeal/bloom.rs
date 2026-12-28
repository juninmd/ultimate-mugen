use super::*;

pub const MAX_TREES: usize = 3;
pub const TREE_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const TREE_REST: i32 = 300;
pub const EYE_HALF: f32 = 125.0;
pub const VEIL: i32 = 200;
pub const FLAYED: i64 = 30;
const TREE_REACH: f32 = 70.0;
const DRIFT: f32 = 1.1;
const PULL: f32 = 6.5;
const PULL_TICKS: i32 = 300;
const WANDER_TICKS: i32 = 420;
const BLOW: i32 = 22;
const BLOW_REST: i32 = 11;
const MEND_EVERY: i64 = 3;
const SKIN_ROOM: f32 = 14.0;
const HARM: f32 = 0.006;
const EDGE: f32 = 200.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tree {
    pub x: f32,
    pub rest: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub x: f32,
    pub goal: f32,
    pub pulled: i32,
    left: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bloom {
    trees: [Tree; MAX_TREES],
    pub eye: Option<Eye>,
    pub veil: i32,
    blows: i32,
    rest: i32,
}

impl Bloom {
    pub(super) fn of(rite: Rite) -> Self {
        let mut bloom = Bloom {
            veil: VEIL,
            ..Bloom::default()
        };
        if rite == Rite::Bloom {
            bloom.eye = Some(Eye {
                x: 0.0,
                goal: 0.0,
                pulled: 0,
                left: WANDER_TICKS,
            });
        }
        for (slot, tree) in bloom.trees.iter_mut().enumerate() {
            tree.x = (slot as f32 - (MAX_TREES - 1) as f32 / 2.0) * TREE_STEP;
        }
        bloom
    }

    pub fn trees(&self) -> &[Tree] {
        if self.eye.is_some() {
            &self.trees
        } else {
            &[]
        }
    }

    pub fn calm_at(&self, x: f32) -> bool {
        self.eye.is_none_or(|eye| (eye.x - x).abs() <= EYE_HALF)
    }

    pub fn stripped(&self) -> f32 {
        if self.eye.is_some() {
            1.0 - self.veil as f32 / VEIL as f32
        } else {
            0.0
        }
    }
}

impl Match {
    pub(super) fn strip_petals(&mut self, a: usize, villain: usize) -> bool {
        if self.fighters[a].is_helper || !self.stands_against(a, villain) {
            return false;
        }
        let x = self.fighters[villain].pos.x;
        let Some(ordeal) = self.ordeal.as_mut() else {
            return false;
        };
        let bloom = &mut ordeal.bloom;
        let veiled = bloom.eye.is_some() && ordeal.crack == 0 && ordeal.recoil == 0;
        if !veiled || !bloom.calm_at(x) {
            return false;
        }
        if bloom.rest == 0 {
            bloom.rest = BLOW_REST;
            bloom.blows += 1;
        }
        true
    }

    pub(super) fn step_bloom(&mut self, ordeal: &mut Ordeal, villain: usize) {
        let Some(mut eye) = ordeal.bloom.eye else {
            return;
        };
        if self.round_state != 2 {
            return;
        }
        let bloom = &mut ordeal.bloom;
        bloom.rest = (bloom.rest - 1).max(0);
        for slot in 0..MAX_TREES {
            let tree = &mut ordeal.bloom.trees[slot];
            if tree.rest > 0 {
                tree.rest -= 1;
                continue;
            }
            let x = tree.x;
            if self.strikes_beside(x, TREE_REACH, villain) {
                ordeal.bloom.trees[slot].rest = TREE_REST;
                eye.goal = x;
                eye.pulled = PULL_TICKS;
                self.events
                    .push(Event::Ordeal(OrdealEvent::Shaken { x }));
            }
        }
        self.drift_eye(&mut eye);
        ordeal.bloom.eye = Some(eye);
        self.wear_petals(ordeal, villain);
        if self.game_time % FLAYED == 0 && ordeal.crack == 0 {
            self.flay_outsiders(&ordeal.bloom, villain);
        }
    }

    fn drift_eye(&mut self, eye: &mut Eye) {
        let speed = if eye.pulled > 0 { PULL } else { DRIFT };
        let gap = eye.goal - eye.x;
        eye.x += gap.clamp(-speed, speed);
        eye.left -= 1;
        if eye.pulled > 0 {
            eye.pulled -= 1;
            eye.left = WANDER_TICKS;
        } else if eye.left <= 0 {
            let reach = self.arena_half - EDGE;
            eye.goal = (self.random() * 2.0 - 1.0) * reach;
            eye.left = WANDER_TICKS;
        }
    }

    fn wear_petals(&mut self, ordeal: &mut Ordeal, villain: usize) {
        let f = &self.fighters[villain];
        let (fighter, x) = (f.id, f.pos.x);
        let blows = std::mem::take(&mut ordeal.bloom.blows);
        if ordeal.crack > 0 || ordeal.recoil > 0 {
            ordeal.bloom.veil = VEIL;
            return;
        }
        if blows > 0 {
            ordeal.bloom.veil -= blows * BLOW;
            let left = ordeal.bloom.veil;
            self.events
                .push(Event::Ordeal(OrdealEvent::Chipped { x, left }));
        }
        if ordeal.bloom.calm_at(x) {
            if ordeal.bloom.veil == VEIL {
                self.events
                    .push(Event::Ordeal(OrdealEvent::Bared { fighter, x }));
            }
            ordeal.bloom.veil -= 1;
        } else if self.game_time % MEND_EVERY == 0 {
            ordeal.bloom.veil = (ordeal.bloom.veil + 1).min(VEIL);
        }
        if ordeal.bloom.veil <= 0 {
            ordeal.bloom.veil = 0;
            self.crack_open(ordeal, villain);
        }
    }

    fn flay_outsiders(&mut self, bloom: &Bloom, villain: usize) {
        for i in 0..self.fighters.len() {
            let f = &self.fighters[i];
            let safe = !self.stands_against(i, villain)
                || f.unhittable > 0
                || bloom.calm_at(f.pos.x - SKIN_ROOM) || bloom.calm_at(f.pos.x + SKIN_ROOM);
            if safe {
                continue;
            }
            let f = &mut self.fighters[i];
            f.life = (f.life - f.life_max * HARM).max(f.life.min(1.0));
            let (fighter, x) = (f.id, f.pos.x);
            self.events
                .push(Event::Ordeal(OrdealEvent::Flayed { fighter, x }));
        }
    }
}
