use super::*;

pub const MAX_BEAMS: usize = 3;
pub const MAX_MIRRORS: usize = 3;
pub const MIRROR_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const BEAM_HALF: f32 = 84.0;
pub const DULL_TICKS: i32 = 480;
pub const MOON_HITS: u8 = 3;
const BEAM_SPEED: f32 = 1.9;
const STARTS: [(f32, f32); MAX_BEAMS] = [(0.267, 1.0), (0.867, -1.0), (-0.667, 1.0)];
const MIRROR_REACH: f32 = 70.0;
const GLINT_SPEED: f32 = 36.0;
const GLINT_LIFE: i32 = 110;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beam {
    pub x: f32,
    pub dir: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mirror {
    pub x: f32,
    pub dull: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glint {
    pub from: f32,
    pub x: f32,
    pub dir: f32,
    pub age: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moon {
    beams: [Beam; MAX_BEAMS],
    mirrors: [Mirror; MAX_MIRRORS],
    pub glint: Option<Glint>,
    pub bared: bool,
    risen: bool,
}

impl Moon {
    pub(super) fn of(rite: Rite) -> Self {
        let mut moon = Moon {
            risen: rite == Rite::Moonless,
            ..Moon::default()
        };
        let span = rite.half() - BEAM_HALF;
        for (beam, (at, dir)) in moon.beams.iter_mut().zip(STARTS) {
            *beam = Beam { x: at * span, dir };
        }
        for (slot, mirror) in moon.mirrors.iter_mut().enumerate() {
            mirror.x = (slot as f32 - (MAX_MIRRORS - 1) as f32 / 2.0) * MIRROR_STEP;
        }
        moon
    }

    pub fn beams(&self) -> &[Beam] {
        if self.risen {
            &self.beams
        } else {
            &[]
        }
    }

    pub fn mirrors(&self) -> &[Mirror] {
        if self.risen {
            &self.mirrors
        } else {
            &[]
        }
    }

    pub fn lights(&self, x: f32) -> bool {
        self.beams()
            .iter()
            .any(|beam| (beam.x - x).abs() <= BEAM_HALF)
    }
}

impl Match {
    pub(super) fn step_moon(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.moon.risen || self.round_state != 2 {
            return;
        }
        let last = self.arena_half - BEAM_HALF;
        for beam in ordeal.moon.beams.iter_mut() {
            beam.x += beam.dir * BEAM_SPEED;
            if beam.x.abs() >= last {
                beam.dir = -beam.x.signum();
            }
        }
        for slot in 0..MAX_MIRRORS {
            let mirror = ordeal.moon.mirrors[slot];
            ordeal.moon.mirrors[slot] = self.step_mirror(&mut ordeal.moon, mirror, villain);
        }
        self.step_glint(ordeal, villain);
        let (fighter, x) = (self.fighters[villain].id, self.fighters[villain].pos.x);
        let bared = ordeal.moon.lights(x);
        if bared && !ordeal.moon.bared && ordeal.crack == 0 {
            self.events
                .push(Event::Ordeal(OrdealEvent::Bared { fighter, x }));
        }
        ordeal.moon.bared = bared;
    }

    fn step_mirror(&mut self, moon: &mut Moon, mut mirror: Mirror, villain: usize) -> Mirror {
        if mirror.dull > 0 {
            mirror.dull -= 1;
            return mirror;
        }
        let struck = moon.glint.is_none()
            && moon.lights(mirror.x)
            && self.strikes_beside(mirror.x, MIRROR_REACH, villain);
        if !struck {
            return mirror;
        }
        let x = mirror.x;
        let dir = if self.fighters[villain].pos.x < x {
            -1.0
        } else {
            1.0
        };
        mirror.dull = DULL_TICKS;
        moon.glint = Some(Glint {
            from: x,
            x,
            dir,
            age: 0,
        });
        self.events
            .push(Event::Ordeal(OrdealEvent::Fired { x, dir }));
        mirror
    }

    fn step_glint(&mut self, ordeal: &mut Ordeal, villain: usize) {
        let Some(mut glint) = ordeal.moon.glint.take() else {
            return;
        };
        let foe = self.fighters[villain].pos.x;
        glint.age += 1;
        glint.dir = if foe < glint.from { -1.0 } else { 1.0 };
        let reached = (foe - glint.x) * glint.dir <= GLINT_SPEED;
        glint.x = if reached {
            foe
        } else {
            glint.x + glint.dir * GLINT_SPEED
        };
        if reached {
            self.crack_open(ordeal, villain);
        }
        if ordeal.crack == 0 && glint.age < GLINT_LIFE {
            ordeal.moon.glint = Some(glint);
        }
    }
}
