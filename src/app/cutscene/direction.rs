use super::fate::{DETHRONED, VERDICT};
use super::interlude::{AFTER, DAWN, WATCH};
use super::plates::Set;
use super::possession::{FREED, POSSESSION, TOGETHER};
use crate::app::arcade::AUDIENCE;

#[path = "fate_scenes.rs"]
mod fate_scenes;
#[path = "interlude_scenes.rs"]
mod interlude_scenes;
#[path = "possession_scenes.rs"]
mod possession_scenes;
#[path = "scenes.rs"]
mod scenes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Hero,
    Boss,
    Ally,
    Rival,
    Shade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Calm,
    Rush,
    Clash,
    Strike,
    Awaken,
    Shards,
    Dawn,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub x: f32,
    pub y: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Actor {
    pub role: Role,
    pub pose: i32,
    pub travel: Option<(i32, Spot, f32)>,
    pub at: Spot,
    pub flip: bool,
    pub hold: bool,
    pub shadow: bool,
}

#[derive(Clone)]
pub(super) struct Shot {
    pub plate: &'static str,
    pub becomes: Option<&'static str>,
    pub view: [View; 2],
    pub secs: f32,
    pub cast: Vec<Actor>,
    pub effect: Effect,
    pub titled: bool,
}

#[derive(Clone)]
pub(super) struct Beat {
    pub kind: u8,
    pub page: usize,
    pub pages: usize,
    pub who: u8,
    pub turn: usize,
    pub ally: bool,
    pub form: usize,
}

pub(super) const IDLE: i32 = 0;
pub(super) const WALK: i32 = 20;
const DASH: i32 = 100;
const SIT: i32 = 11;
const KNEEL: i32 = 170;
const WIN: i32 = 181;
const INTRO: i32 = 190;
const TAUNT: i32 = 195;
const POWER: i32 = 196;
const REACH: i32 = 200;
pub(super) const STRIKE: i32 = 1000;
pub(super) const SLASH: i32 = 210;
const REEL: i32 = 5002;
const FLOOR: f32 = 566.0;
const GROUND: f32 = 640.0;

const fn view(x: f32, y: f32, zoom: f32) -> View {
    View { x, y, zoom }
}

const fn spot(x: f32, y: f32, h: f32) -> Spot {
    Spot { x, y, h }
}

fn actor(role: Role, pose: i32, at: Spot) -> Actor {
    Actor {
        role,
        pose,
        travel: None,
        at,
        flip: matches!(role, Role::Boss | Role::Shade),
        hold: false,
        shadow: false,
    }
}

impl Actor {
    fn from(mut self, pose: i32, start: Spot, secs: f32) -> Self {
        self.travel = Some((pose, start, secs));
        self
    }

    fn held(mut self) -> Self {
        self.hold = true;
        self
    }

    fn turned(mut self) -> Self {
        self.flip = !self.flip;
        self
    }

    fn shadowed(mut self) -> Self {
        self.shadow = true;
        self
    }
}

fn shot(plate: &'static str, from: View, to: View, secs: f32, cast: Vec<Actor>) -> Shot {
    Shot {
        plate,
        becomes: None,
        view: [from, to],
        secs,
        cast,
        effect: Effect::Calm,
        titled: false,
    }
}

impl Shot {
    fn with(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    fn titled(mut self) -> Self {
        self.titled = true;
        self
    }

    fn into(mut self, plate: &'static str) -> Self {
        self.becomes = Some(plate);
        self
    }
}

pub(super) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn boss_form(boss: &str, kind: u8, page: usize) -> usize {
    let total = crate::boss::phases(boss).max(1);
    match (kind, page) {
        (0..=2, _) | (6..=9, _) | (TOGETHER, 0) => 1,
        (TOGETHER | FREED, _) => 2.min(total),
        (3, 0..=2) => 1,
        (3, _) => 2.min(total),
        (4, 0..=3) => 2.min(total),
        (4, _) => 3.min(total),
        (AUDIENCE, 0..=1) => 2.min(total),
        (AUDIENCE, _) => (total - 1).max(1),
        (21, 0..=2) => (total - 1).max(1),
        (5, 0..=1) | (21, _) => total,
        _ => 1,
    }
}

fn with_ally(mut cast: Vec<Actor>, beat: &Beat, at: Spot) -> Vec<Actor> {
    if beat.ally {
        cast.insert(0, actor(Role::Ally, IDLE, at));
    }
    cast
}

fn hero_close(plate: &'static str, pose: i32) -> Shot {
    shot(
        plate,
        view(560.0, 330.0, 1.45),
        view(520.0, 330.0, 1.62),
        7.0,
        vec![actor(Role::Hero, pose, spot(410.0, 612.0, 420.0))],
    )
}

fn boss_close(plate: &'static str, pose: i32) -> Shot {
    shot(
        plate,
        view(720.0, 330.0, 1.45),
        view(760.0, 330.0, 1.62),
        7.0,
        vec![actor(Role::Boss, pose, spot(870.0, 616.0, 440.0))],
    )
}

fn face_off(plate: &'static str, boss_pose: i32, beat: &Beat) -> Shot {
    let cast = vec![
        actor(Role::Boss, boss_pose, spot(910.0, FLOOR, 350.0)),
        actor(Role::Hero, IDLE, spot(400.0, FLOOR, 330.0)),
    ];
    shot(
        plate,
        view(640.0, 380.0, 1.28),
        view(640.0, 360.0, 1.0),
        5.0,
        with_ally(cast, beat, spot(205.0, FLOOR - 10.0, 315.0)),
    )
}

pub(super) fn direct(beat: &Beat, set: &Set) -> Shot {
    match beat.kind {
        0 => scenes::prologue(beat, set),
        1 => scenes::before_the_boss(beat, set),
        3 => scenes::first_awakening(beat, set),
        4 => scenes::last_awakening(beat, set),
        5 => scenes::downfall(beat, set),
        7 => scenes::reinforcement(beat, set),
        10 => scenes::rival(beat, set),
        WATCH..=AFTER | DAWN => interlude_scenes::interlude(beat, set),
        POSSESSION..=FREED => possession_scenes::possession(beat, set),
        VERDICT..=DETHRONED => fate_scenes::fate(beat, set),
        21 => scenes::last_trial(beat, set),
        AUDIENCE => scenes::audience(beat, set),
        _ => scenes::ending(beat, set),
    }
}

#[cfg(test)]
#[path = "direction_tests.rs"]
mod tests;
