use super::*;

pub const MAX_PILLARS: usize = 3;
pub const PILLAR_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const PILLAR_HEALTH: i32 = 3;
pub const PILLAR_SHAKE: i32 = 14;
const PILLAR_REACH: f32 = 66.0;
const LASER_REACH: f32 = 46.0;
const PULL_TICKS: i32 = 26;
const PULL: f32 = 0.18;
const PULL_ROOM: f32 = 70.0;
const LASER_FORCE: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pillar {
    pub x: f32,
    pub health: i32,
    pub shaken: i32,
}

impl Pillar {
    pub fn stands(&self) -> bool {
        self.health > 0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shrine {
    pillars: [Pillar; MAX_PILLARS],
    raised: bool,
    spent: bool,
    last: f32,
}

impl Shrine {
    pub(super) fn of(rite: Rite) -> Self {
        let mut shrine = Shrine {
            raised: rite == Rite::Throne,
            ..Shrine::default()
        };
        for (slot, pillar) in shrine.pillars.iter_mut().enumerate() {
            pillar.x = (slot as f32 - (MAX_PILLARS - 1) as f32 / 2.0) * PILLAR_STEP;
            pillar.health = PILLAR_HEALTH;
        }
        shrine
    }

    pub fn pillars(&self) -> &[Pillar] {
        if self.raised {
            &self.pillars
        } else {
            &[]
        }
    }

    pub fn leash(&self, crack: i32) -> Option<f32> {
        (self.spent && crack > CRACK_TICKS - PULL_TICKS).then_some(self.last)
    }

    pub fn broken(&self) -> f32 {
        let whole = PILLAR_HEALTH * self.pillars().len() as i32;
        let left: i32 = self.pillars().iter().map(|pillar| pillar.health).sum();
        (whole - left) as f32 / whole.max(1) as f32
    }

    pub fn standing(&self) -> usize {
        self.pillars()
            .iter()
            .filter(|pillar| pillar.stands())
            .count()
    }
}

impl Match {
    pub(super) fn step_shrine(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.shrine.raised || self.round_state != 2 {
            return;
        }
        for slot in 0..MAX_PILLARS {
            let pillar = ordeal.shrine.pillars[slot];
            let after = self.step_pillar(ordeal, pillar, villain);
            if pillar.stands() && !after.stands() {
                ordeal.shrine.last = after.x;
            }
            ordeal.shrine.pillars[slot] = after;
        }
        if ordeal.shrine.standing() > 0 {
            return;
        }
        if !ordeal.shrine.spent {
            self.crack_open(ordeal, villain);
            ordeal.shrine.spent = ordeal.crack > 0;
            if ordeal.shrine.spent {
                ordeal.perils = Default::default();
            }
        } else if let Some(x) = ordeal.shrine.leash(ordeal.crack) {
            let f = &mut self.fighters[villain];
            let side = if f.pos.x < x { -PULL_ROOM } else { PULL_ROOM };
            f.pos.x += (x + side - f.pos.x) * PULL;
        } else if ordeal.crack == 0 && ordeal.recoil == 0 {
            ordeal.shrine = Shrine::of(ordeal.rite);
            self.events.push(Event::Ordeal(OrdealEvent::Raised));
        }
    }

    fn step_pillar(&mut self, ordeal: &Ordeal, mut pillar: Pillar, villain: usize) -> Pillar {
        if !pillar.stands() || pillar.shaken > 0 {
            pillar.shaken = (pillar.shaken - 1).max(0);
            return pillar;
        }
        let burnt = ordeal.live_perils().any(|peril| {
            peril.kind == PerilKind::Bolt
                && peril.bites()
                && (peril.x - pillar.x).abs() <= LASER_REACH
        });
        let force = if burnt {
            LASER_FORCE
        } else {
            i32::from(self.strikes_beside(pillar.x, PILLAR_REACH, villain))
        };
        if force == 0 {
            return pillar;
        }
        pillar.shaken = if burnt {
            PILLAR_SHAKE * 3
        } else {
            PILLAR_SHAKE
        };
        pillar.health = (pillar.health - force).max(0);
        let (x, left) = (pillar.x, pillar.health);
        if left == 0 {
            self.shake_with_dir(12, 8.0, 3.0, 0.0, 0);
        }
        self.events
            .push(Event::Ordeal(OrdealEvent::Chipped { x, left }));
        pillar
    }
}
