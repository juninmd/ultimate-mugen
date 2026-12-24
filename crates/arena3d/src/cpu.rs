use crate::angles::heading;
use crate::fighter::{Fighter, State};
use crate::intent::Intent;
use crate::moves::{MoveId, PURSUIT_COST, SPECIAL_COST, WAVE_COST};
use crate::ring::Shot;
use crate::world::{World, STEP};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Training,
    Easy,
    Normal,
    Hard,
}

struct Temper {
    think: f32,
    guard: f32,
    dodge: f32,
    press: f32,
    combo: f32,
    punish: f32,
    special: f32,
}

impl Level {
    fn temper(self) -> Option<&'static Temper> {
        match self {
            Level::Training => None,
            Level::Easy => Some(&Temper { think: 0.42, guard: 0.18, dodge: 0.1, press: 0.4, combo: 0.45, punish: 0.35, special: 0.3 }),
            Level::Normal => Some(&Temper { think: 0.24, guard: 0.45, dodge: 0.28, press: 0.65, combo: 0.75, punish: 0.7, special: 0.6 }),
            Level::Hard => Some(&Temper { think: 0.12, guard: 0.68, dodge: 0.5, press: 0.85, combo: 0.95, punish: 0.95, special: 0.9 }),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Approach,
    Circle,
    Retreat,
}

pub struct Cpu {
    level: Level,
    seed: u32,
    timer: f32,
    guarding: f32,
    side: f32,
    mode: Mode,
}

fn steer(intent: &mut Intent, angle: f32, forward: f32, side: f32) {
    let [s, c] = heading(angle);
    let (x, z) = (s * forward + c * side, c * forward - s * side);
    let length = x.hypot(z).max(1.0);
    (intent.x, intent.z) = (x / length, z / length);
}

impl Cpu {
    pub fn new(level: Level, seed: u32) -> Cpu {
        Cpu { level, seed, timer: 0.0, guarding: 0.0, side: 1.0, mode: Mode::Approach }
    }

    fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn chance(&mut self, p: f32) -> bool {
        self.roll() < p
    }

    pub fn decide(&mut self, world: &World, id: usize) -> Intent {
        let mut intent = Intent::default();
        let Some(temper) = self.level.temper() else {
            return intent;
        };
        let (me, foe) = (&world.fighters[id], &world.fighters[1 - id]);
        let gap = me.gap(foe);
        self.guarding = (self.guarding - STEP).max(0.0);
        intent.guard = self.guarding > 0.0;
        if !intent.guard {
            self.walk(&mut intent, me.bearing(foe), gap);
        }
        self.timer -= STEP;
        if self.timer > 0.0 {
            return intent;
        }
        self.timer = temper.think * (0.7 + self.roll() * 0.6);
        if !self.react(temper, me, foe, &world.ring.shots, &mut intent) {
            self.press(temper, me, foe, &mut intent);
        }
        intent
    }

    fn walk(&self, intent: &mut Intent, angle: f32, gap: f32) {
        let (forward, side) = match self.mode {
            Mode::Approach => (if gap > 1.9 { 1.0 } else { 0.0 }, if gap < 4.0 { self.side * 0.35 } else { 0.0 }),
            Mode::Circle if gap > 5.0 => (0.6, self.side),
            Mode::Circle => (if gap < 3.0 { -0.5 } else { 0.0 }, self.side),
            Mode::Retreat => (-0.8, self.side * 0.6),
        };
        steer(intent, angle, forward, side);
    }

    fn react(&mut self, temper: &Temper, me: &Fighter, foe: &Fighter, shots: &[Shot], intent: &mut Intent) -> bool {
        let gap = me.gap(foe);
        let shot = shots.iter().any(|s| s.owner == foe.id && (s.at[0] - me.x).hypot(s.at[2] - me.z) < 6.5);
        let swinging = foe.state == State::Attack && gap < 3.4;
        if shot || swinging {
            if self.chance(temper.dodge * if shot { 1.7 } else { 1.0 }) {
                steer(intent, me.bearing(foe), if swinging { -0.2 } else { 0.2 }, self.side);
                intent.dash = true;
                return true;
            }
            if self.chance(temper.guard) {
                self.guarding = 0.3 + self.roll() * 0.4;
                intent.guard = true;
                return true;
            }
        }
        let open = matches!(foe.state, State::Stagger | State::Recover);
        if open && gap < 3.6 && self.chance(temper.punish) {
            intent.special = me.energy >= SPECIAL_COST;
            intent.heavy = !intent.special;
            return true;
        }
        false
    }

    fn press(&mut self, temper: &Temper, me: &Fighter, foe: &Fighter, intent: &mut Intent) {
        let gap = me.gap(foe);
        if me.state == State::Attack && me.connected && self.chance(temper.combo) {
            if me.move_id == Some(MoveId::Heavy) {
                intent.dash = me.energy >= PURSUIT_COST && self.chance(0.5);
                intent.jump = !intent.dash;
            } else {
                intent.light = true;
            }
            return;
        }
        if me.state == State::Air && gap < 2.8 {
            intent.heavy = self.chance(0.4);
            intent.light = !intent.heavy;
            return;
        }
        if matches!(foe.state, State::Down | State::Rise) {
            self.mode = Mode::Circle;
            return;
        }
        if self.chance(0.3) {
            self.side = -self.side;
        }
        self.mode = if self.chance(temper.press) {
            Mode::Approach
        } else if self.chance(0.7) {
            Mode::Circle
        } else {
            Mode::Retreat
        };
        if me.energy >= SPECIAL_COST && gap < 8.0 && foe.state != State::Dodge && self.chance(temper.special * 0.25) {
            intent.special = true;
        } else if gap < 2.9 && self.chance(temper.press) {
            intent.heavy = self.chance(0.3);
            intent.light = !intent.heavy;
        } else if gap > 5.0 && me.energy >= WAVE_COST * 2.0 && self.chance(0.28) {
            intent.wave = true;
        } else if gap > 4.5 && self.chance(0.3) {
            steer(intent, me.bearing(foe), 1.0, self.side * 0.3);
            intent.dash = true;
        } else if gap < 6.0 && self.chance(0.06) {
            steer(intent, me.bearing(foe), 1.0, 0.0);
            intent.jump = true;
        }
    }
}
