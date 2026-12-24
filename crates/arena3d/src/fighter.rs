use crate::angles::{approach, heading};
use crate::clip::Clip;
use crate::intent::{Action, Intent};
use crate::moves::{Move, MoveId, FIGHTER_HEIGHT};
use crate::ring::Ring;
use crate::world::STEP;

const BUFFER: f32 = 0.2;
const DODGE_SAFE: [f32; 2] = [0.02, 0.26];
const SPECIAL_SAFE: f32 = 1.3;
pub const FULL_LIFE: f32 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Guard,
    Air,
    Dodge,
    Attack,
    Recover,
    Hurt,
    Stagger,
    Launch,
    Down,
    Rise,
    Ko,
    Pose,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anim {
    pub clip: Clip,
    pub speed: f32,
    pub looped: bool,
    pub from: f32,
    pub fade: f32,
    pub seq: u32,
}

#[derive(Clone, Debug)]
pub struct Fighter {
    pub id: usize,
    pub wins: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub yaw: f32,
    pub legs: f32,
    pub hp: f32,
    pub energy: f32,
    pub guard: f32,
    pub combo: u32,
    pub combo_timer: f32,
    pub state: State,
    pub t: f32,
    pub anim: Anim,
    pub move_id: Option<MoveId>,
    pub(crate) clip_time: f32,
    pub(crate) struck: u8,
    pub(crate) released: bool,
    pub connected: bool,
    pub(crate) juggle: u32,
    pub(crate) walled: bool,
    pub(crate) bounced: bool,
    pub(crate) invulnerable: f32,
    pub(crate) jumps: i32,
    pub(crate) air_dodged: i32,
    pub(crate) guard_time: f32,
    pub(crate) block_stun: f32,
    pub(crate) stun: f32,
    pub(crate) rest: f32,
    pub(crate) chain: Option<MoveId>,
    pub(crate) landing: f32,
    pub(crate) sprint: bool,
    pub(crate) dodged: bool,
    pub(crate) dodge_angle: f32,
    pub(crate) forward: bool,
    pub(crate) buffer: Option<(Action, f32)>,
}

impl Fighter {
    pub(crate) fn new(id: usize, wins: u32, energy: f32, seq: u32, x: f32, z: f32) -> Fighter {
        Fighter {
            id, wins, x, y: 0.0, z, vx: 0.0, vy: 0.0, vz: 0.0, yaw: (-x).atan2(-z), legs: 0.0, hp: FULL_LIFE, energy, guard: 100.0,
            combo: 0, combo_timer: 0.0, state: State::Idle, t: 0.0, move_id: None, clip_time: 0.0, struck: 0, released: false,
            anim: Anim { clip: Clip::Idle, speed: 1.0, looped: true, from: 0.0, fade: 0.2, seq },
            connected: false, juggle: 0, walled: false, bounced: false, invulnerable: 0.0, jumps: 0, air_dodged: -1, guard_time: 0.0,
            block_stun: 0.0, stun: 0.0, rest: 0.0, chain: None, landing: 0.0, sprint: false, dodged: false, dodge_angle: 0.0,
            forward: false, buffer: None,
        }
    }

    pub fn grounded(&self) -> bool {
        self.y <= 0.001
    }

    pub fn spec(&self) -> Option<&'static Move> {
        self.move_id.map(MoveId::spec)
    }

    pub fn charging(&self) -> Option<f32> {
        let charge = self.spec()?.charge;
        (self.state == State::Attack && self.t < charge).then(|| self.t / charge)
    }

    pub(crate) fn play(&mut self, clip: Clip, speed: f32, looped: bool, from: f32, fade: f32) {
        self.anim = Anim { clip, speed, looped, from, fade, seq: self.anim.seq + 1 };
    }

    pub(crate) fn keep(&mut self, clip: Clip, speed: f32, fade: f32) {
        if self.anim.clip == clip {
            self.anim.speed = speed;
        } else {
            self.play(clip, speed, true, 0.0, fade);
        }
    }

    pub(crate) fn enter(&mut self, state: State) {
        self.state = state;
        self.t = 0.0;
        if state != State::Attack {
            self.move_id = None;
        }
    }

    pub fn celebrate(&mut self) {
        self.enter(State::Pose);
        self.play(Clip::Victory, 1.0, true, 0.0, 0.3);
    }

    pub fn fall(&mut self) {
        self.enter(State::Ko);
        self.play(Clip::Defeat, 1.1, false, 0.0, 0.08);
    }

    pub fn bearing(&self, rival: &Fighter) -> f32 {
        (rival.x - self.x).atan2(rival.z - self.z)
    }

    pub fn gap(&self, rival: &Fighter) -> f32 {
        (rival.x - self.x).hypot(rival.z - self.z)
    }

    pub(crate) fn turn(&mut self, target: f32, rate: f32) {
        self.yaw = approach(self.yaw, target, rate * STEP);
    }

    pub(crate) fn drive(&mut self, angle: f32, speed: f32) {
        let [x, z] = heading(angle);
        (self.vx, self.vz) = (x * speed, z * speed);
    }

    pub(crate) fn drift(&mut self, rate: f32) {
        let k = (-rate * STEP).exp();
        self.vx *= k;
        self.vz *= k;
    }

    pub(crate) fn remember(&mut self, intent: &Intent, dt: f32) {
        if let Some(action) = intent.pressed() {
            self.buffer = Some((action, BUFFER));
        } else if let Some((action, left)) = self.buffer {
            self.buffer = (left > dt).then_some((action, left - dt));
        }
    }

    pub(crate) fn waiting(&self) -> Option<Action> {
        self.buffer.map(|(action, _)| action)
    }

    pub(crate) fn take(&mut self, wanted: &[Action]) -> Option<Action> {
        let action = self.waiting().filter(|a| wanted.contains(a))?;
        self.buffer = None;
        Some(action)
    }

    pub(crate) fn step(&mut self, rival: &mut Fighter, ring: &mut Ring, intent: &Intent) {
        self.t += STEP;
        self.remember(intent, STEP);
        self.invulnerable = (self.invulnerable - STEP).max(0.0);
        if self.combo_timer > 0.0 {
            self.combo_timer -= STEP;
            if self.combo_timer <= 0.0 {
                self.combo = 0;
            }
        }
        if self.state != State::Guard {
            self.guard = (self.guard + 14.0 * STEP).min(100.0);
        }
        self.gain(1.6 * STEP);
        self.act(rival, ring, intent);
        self.travel(ring);
    }

    pub(crate) fn gain(&mut self, energy: f32) {
        self.energy = (self.energy + energy).min(100.0);
    }

    pub(crate) fn safe(&self) -> bool {
        self.invulnerable > 0.0
            || matches!(self.state, State::Down | State::Rise | State::Ko)
            || (self.state == State::Dodge && self.t >= DODGE_SAFE[0] && self.t <= DODGE_SAFE[1])
            || (self.state == State::Attack && self.move_id == Some(MoveId::Special) && self.t < SPECIAL_SAFE)
    }

    pub(crate) fn center(&self) -> f32 {
        self.y + FIGHTER_HEIGHT * 0.55
    }
}
