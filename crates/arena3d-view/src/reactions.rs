use crate::bursts::{Bursts, Lie};
use crate::dice::Dice;
use crate::paint::{hex, Tone};
use crate::rail::Rail;
use crate::rig::Rig;
use crate::sparks::{Sparks, Spray, SPRAY};
use glam::Vec3;
use ume_arena3d::{Event, EventKind, MoveId, ShotKind, World};

const WARM: Tone = hex(0xffe2b8);
const PALE: Tone = hex(0xcfe9ee);
const STONE: Tone = hex(0xcdb49e);
const DUST: Tone = hex(0xc9a898);
const SEA: Tone = hex(0xbffcf2);
const WHITE: Tone = hex(0xffffff);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Swing,
    Heavy,
    Wave,
    Charge,
    Hit,
    Crush,
    Block,
    Parry,
    Crash,
    Vanish,
    Dodge,
    Jump,
    Land,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Banner {
    Special(usize),
    Behind,
    PerfectGuard,
    GuardBroken,
    PerfectDodge,
    NoEnergy,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Sound(Sfx),
    Say(Banner),
    Combo { hits: u32, damage: f32 },
}

#[derive(Default)]
pub struct Fx {
    pub sparks: Sparks,
    pub bursts: Bursts,
    pub quake: [f32; ume_arena3d::PILLARS],
    pub dealt: [f32; 2],
}

pub struct Scene<'a> {
    pub world: &'a World,
    pub fx: &'a mut Fx,
    pub rail: &'a mut Rail,
    pub rigs: &'a mut [Rig; 2],
    pub dice: &'a mut Dice,
    pub cues: &'a mut Vec<Cue>,
}

fn swing(id: MoveId) -> Sfx {
    match id {
        MoveId::Special => Sfx::Charge,
        MoveId::Wave => Sfx::Wave,
        MoveId::Light1 | MoveId::Light2 | MoveId::AirLight | MoveId::AirLight2 => Sfx::Swing,
        _ => Sfx::Heavy,
    }
}

impl Scene<'_> {
    fn spray(&mut self, at: Vec3, tone: Tone, spray: Spray) {
        self.fx.sparks.spray(self.dice, at, tone, spray);
    }

    fn star(&mut self, at: Vec3, tone: Tone, scale: f32) {
        self.fx.bursts.star(self.dice, at, tone, scale);
    }

    fn ring(&mut self, at: Vec3, tone: Tone, scale: f32, span: f32, lie: Lie) {
        self.fx.bursts.ring(at, tone, scale, span, lie);
    }

    fn chunks(&mut self, at: Vec3, count: usize, tone: Tone, bulk: f32) {
        self.fx.sparks.chunks(self.dice, at, count, tone, bulk, 0.4 + bulk * 3.0);
    }

    fn sound(&mut self, sfx: Sfx) {
        self.cues.push(Cue::Sound(sfx));
    }

    fn say(&mut self, banner: Banner) {
        self.cues.push(Cue::Say(banner));
    }

    pub fn react(&mut self, event: Event) {
        match event.fighter {
            Some(id) => self.fighter_event(event.kind, id),
            None => self.arena_event(event.kind),
        }
    }

    fn arena_event(&mut self, kind: EventKind) {
        match kind {
            EventKind::Chip { pillar } => {
                self.fx.quake[pillar] = 1.0;
                let p = self.world.pillars[pillar];
                self.chunks(Vec3::new(p.x, 0.5, p.z), 5, STONE, 1.0);
                self.sound(Sfx::Hit);
            }
            EventKind::Break { pillar } => {
                let p = self.world.pillars[pillar];
                self.chunks(Vec3::new(p.x, 0.4, p.z), 26, STONE, 1.0);
                self.rail.jolt(0.4);
                self.sound(Sfx::Crash);
            }
            EventKind::Fizzle { kind, at } => self.fizzle(kind, Vec3::from(at), WHITE),
            _ => {}
        }
    }

    fn fizzle(&mut self, kind: ShotKind, at: Vec3, tone: Tone) {
        let count = if kind == ShotKind::Special { 40 } else { 14 };
        self.spray(at + Vec3::Y * 1.1, tone, Spray { count, ..SPRAY });
    }

    fn fighter_event(&mut self, kind: EventKind, id: usize) {
        let f = &self.world.fighters[id];
        let (yaw, combo) = (f.yaw, f.combo);
        let feet = Vec3::new(f.x, f.y + 0.06, f.z);
        let at = feet + Vec3::Y * 0.94;
        let glow = self.rigs[id].look.glow;
        let facing = Lie::Upright(yaw);
        match kind {
            EventKind::Attack(move_id) => self.sound(swing(move_id)),
            EventKind::Hit { target, at, damage, behind, power, angle } => self.hit(id, target, Vec3::from(at), [damage, power, angle], behind, combo),
            EventKind::Block { at } => {
                let at = Vec3::from(at);
                self.spray(at, PALE, Spray { count: 9, speed: 6.0, ..SPRAY });
                self.ring(at, PALE, 1.1, 0.18, facing);
                self.sound(Sfx::Block);
            }
            EventKind::Parry { at } => {
                let at = Vec3::from(at);
                self.star(at, PALE, 2.6);
                self.ring(at, WHITE, 3.0, 0.32, facing);
                self.rail.jolt(0.4);
                self.sound(Sfx::Parry);
                self.say(Banner::PerfectGuard);
            }
            EventKind::Crush { at } => {
                self.spray(Vec3::from(at), PALE, Spray { count: 30, speed: 10.0, ..SPRAY });
                self.rail.jolt(0.6);
                self.sound(Sfx::Crash);
                self.say(Banner::GuardBroken);
            }
            EventKind::Perfect => {
                self.ring(at, glow, 2.8, 0.32, facing);
                self.sound(Sfx::Vanish);
                if id == 0 {
                    self.say(Banner::PerfectDodge);
                }
            }
            EventKind::Dodge => {
                self.spray(feet, WARM, Spray { count: 8, speed: 3.5, lift: 0.6, life: 0.3, ..SPRAY });
                self.sound(Sfx::Dodge);
            }
            EventKind::Vanish => {
                self.spray(at, glow, Spray { count: 22, speed: 6.0, ..SPRAY });
                self.ring(at, glow, 1.8, 0.32, facing);
                self.sound(Sfx::Vanish);
            }
            EventKind::Appear => {
                self.spray(at, glow, Spray { count: 16, speed: 5.0, ..SPRAY });
                self.rigs[id].settle();
            }
            EventKind::Jump => {
                self.ring(feet, WARM, 1.1, 0.22, Lie::Flat);
                self.sound(Sfx::Jump);
            }
            EventKind::Land => {
                self.ring(feet, WARM, 0.9, 0.2, Lie::Flat);
                self.sound(Sfx::Land);
            }
            EventKind::Ground { power } => self.ground(feet, power > 9.0),
            EventKind::Slam => {
                self.rail.jolt(0.7);
                self.sound(Sfx::Crash);
                self.rigs[id].flash = 0.4;
                self.star(at, WARM, 2.6);
            }
            EventKind::Wall => self.spray(at, SEA, Spray { count: 40, speed: 9.0, lift: 5.0, life: 0.7, thick: 0.06, aim: None }),
            EventKind::Charge => self.say(Banner::Special(id)),
            EventKind::Shoot(ShotKind::Special) => {
                self.rail.jolt(0.9);
                self.ring(feet, glow, 5.0, 0.5, Lie::Flat);
                self.chunks(feet, 12, DUST, 0.55);
                self.sound(Sfx::Heavy);
            }
            EventKind::Fizzle { kind, at } => self.fizzle(kind, Vec3::from(at), glow),
            EventKind::Denied if id == 0 => {
                self.sound(Sfx::Denied);
                self.say(Banner::NoEnergy);
            }
            _ => {}
        }
    }

    fn ground(&mut self, feet: Vec3, hard: bool) {
        self.ring(feet, WARM, if hard { 2.6 } else { 1.4 }, 0.32, Lie::Flat);
        self.chunks(feet, if hard { 7 } else { 2 }, DUST, 0.5);
        if hard {
            self.rail.jolt(0.45);
            self.sound(Sfx::Crash);
        }
    }

    fn hit(&mut self, id: usize, target: usize, at: Vec3, [damage, power, angle]: [f32; 3], behind: bool, combo: u32) {
        let heavy = power > 0.09;
        let glow = self.rigs[id].look.glow;
        let pick = |strong: f32, weak: f32| if heavy { strong } else { weak };
        self.star(at, WARM, pick(2.9, 1.7));
        self.spray(at, glow, Spray { count: pick(26.0, 13.0) as usize, speed: pick(12.0, 8.0), aim: Some(angle), ..SPRAY });
        self.spray(at, WHITE, Spray { count: pick(10.0, 5.0) as usize, speed: 5.0, ..SPRAY });
        if heavy {
            self.ring(at, glow, 2.6, 0.32, Lie::Upright(angle));
        }
        self.rigs[target].flash = pick(0.45, 0.25);
        self.rail.jolt(pick(0.62, 0.26));
        self.sound(if heavy { Sfx::Crush } else { Sfx::Hit });
        self.fx.dealt[id] = if combo > 1 { self.fx.dealt[id] + damage } else { damage };
        if id == 0 {
            self.cues.push(Cue::Combo { hits: combo, damage: self.fx.dealt[id] });
            if behind {
                self.say(Banner::Behind);
            }
        }
    }
}
