use super::*;

pub const MAX_PERILS: usize = 8;
pub const ROD_STEP: f32 = super::ARENA_HALF_WIDTH / 2.0;
pub const VENT_STEP: f32 = super::ARENA_HALF_WIDTH / 3.0;
pub(super) const FIRST_REST: i32 = 240;
pub(super) const REST_AFTER_GLOBE: i32 = 45;
const RESTS: [i32; 3] = [540, 440, 360];
const VENT_RESTS: [i32; 3] = [330, 300, 270];
const SEA_RESTS: [i32; 3] = [380, 330, 280];
const CROWN_RESTS: [i32; 3] = [360, 310, 260];
const WINTER_RESTS: [i32; 3] = [400, 340, 280];
const NIGHT_RESTS: [i32; 3] = [420, 360, 300];
const DAWN_RESTS: [i32; 3] = [440, 380, 320];
const DUSK_RESTS: [i32; 3] = [420, 360, 300];
const SPRING_RESTS: [i32; 3] = [430, 370, 310];
const COURT_RESTS: [i32; 3] = [520, 440, 380];
const WAVE_GAP: i32 = 66;
const BOLT_GAP: i32 = 20;
const VENT_GAP: i32 = 110;
const ARM_GAP: i32 = 42;
const LASER_GAP: i32 = 96;
const ICICLE_GAP: i32 = 34;
const CLAW_GAP: i32 = 38;
const LOTUS_GAP: i32 = 40;
const CUT_GAP: i32 = 32;
const SWORD_GAP: i32 = 36;
const DECREE_GAP: i32 = 44;
const LASER_START: f32 = 130.0;
const WAVE_START: f32 = 250.0;
const KINDS: [PerilKind; 3] = [PerilKind::Ray, PerilKind::Blade, PerilKind::Bolt];

fn rage(life: f32, life_max: f32) -> usize {
    match life / life_max.max(1.0) {
        share if share > 0.66 => 0,
        share if share > 0.33 => 1,
        _ => 2,
    }
}

fn rod_behind(x: f32, dir: f32) -> f32 {
    let start = x - dir * WAVE_START;
    dir * (start * dir / ROD_STEP).floor() * ROD_STEP
}

impl Ordeal {
    fn queue(&mut self, kind: PerilKind, delay: i32) {
        if let Some(slot) = self.perils.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(Peril::new(self.rite, kind, delay));
        }
    }

    fn queue_waves(&mut self, waves: usize) -> i32 {
        let mut delay = 1;
        for turn in 0..waves {
            let wave = KINDS[(self.volleys as usize + turn) % 2];
            self.queue(wave, delay);
            delay += WAVE_GAP;
        }
        delay + WAVE_GAP * i32::from(waves > 0)
    }

    fn queue_hail(&mut self, rage: usize, rests: [i32; 3], gap: i32) {
        self.rest = rests[rage];
        let mut delay = self.queue_waves(rage.max(1));
        for _ in 0..2 + rage {
            self.queue(PerilKind::Bolt, delay);
            delay += gap;
        }
    }

    fn queue_judgement(&mut self, rage: usize) {
        self.rest = CROWN_RESTS[rage];
        let waves = rage.max(usize::from(self.volleys > 1));
        let mut delay = self.queue_waves(waves);
        for _ in 0..=rage.div_ceil(2) {
            self.queue(PerilKind::Bolt, delay);
            delay += LASER_GAP;
        }
    }

    fn queue_decree(&mut self, rage: usize) {
        self.rest = COURT_RESTS[rage];
        let mut delay = 1;
        for _ in 0..=rage {
            self.queue(PerilKind::Bolt, delay);
            delay += DECREE_GAP;
        }
    }

    fn queue_eruption(&mut self, rage: usize) {
        self.rest = VENT_RESTS[rage];
        let waves = rage.max(usize::from(self.volleys > 1));
        let mut delay = self.queue_waves(waves);
        for _ in 0..=rage / 2 {
            self.queue(PerilKind::Bolt, delay);
            delay += VENT_GAP;
        }
    }
}

impl Match {
    pub(super) fn plan_volley(&mut self, ordeal: &mut Ordeal, villain: usize) {
        ordeal.rest -= 1;
        if ordeal.rest > 0
            || ordeal.recoil > 0
            || ordeal.crack > 0
            || ordeal.toll.duel.is_some()
            || ordeal.perils.iter().any(Option::is_some)
        {
            return;
        }
        let hurt = rage(self.fighters[villain].life, self.fighters[villain].life_max);
        let rage = (hurt + self.round_no.max(1) as usize - 1).min(RESTS.len() - 1);
        ordeal.volleys += 1;
        match ordeal.rite {
            Rite::Caldera => return ordeal.queue_eruption(rage),
            Rite::Deck => return ordeal.queue_hail(rage, SEA_RESTS, ARM_GAP),
            Rite::Throne => return ordeal.queue_judgement(rage),
            Rite::Whiteout => return ordeal.queue_hail(rage, WINTER_RESTS, ICICLE_GAP),
            Rite::Moonless => return ordeal.queue_hail(rage, NIGHT_RESTS, CLAW_GAP),
            Rite::Mirage => return ordeal.queue_hail(rage, DAWN_RESTS, LOTUS_GAP),
            Rite::Toll => return ordeal.queue_hail(rage, DUSK_RESTS, CUT_GAP),
            Rite::Bloom => return ordeal.queue_hail(rage, SPRING_RESTS, SWORD_GAP),
            Rite::Court => return ordeal.queue_decree(rage),
            Rite::Tempest => {}
        }
        let first = if ordeal.volleys <= KINDS.len() as u32 {
            ordeal.volleys as usize - 1
        } else {
            (self.random() * KINDS.len() as f32) as usize % KINDS.len()
        };
        ordeal.rest = RESTS[rage];
        let mut delay = 1;
        for turn in 0..=rage {
            let kind = KINDS[(first + turn) % KINDS.len()];
            if kind == PerilKind::Bolt {
                for _ in 0..4 {
                    ordeal.queue(kind, delay);
                    delay += BOLT_GAP;
                }
                delay += BOLT_GAP;
            } else {
                ordeal.queue(kind, delay);
                delay += WAVE_GAP;
            }
        }
    }

    pub(super) fn place_peril(&mut self, rite: Rite, peril: &mut Peril, villain: usize) -> bool {
        let targets = (0..self.fighters.len())
            .filter(|&i| self.stands_against(i, villain))
            .count();
        if targets == 0 {
            return false;
        }
        let pick = (self.random() * targets as f32) as usize % targets;
        let target = (0..self.fighters.len())
            .filter(|&i| self.stands_against(i, villain))
            .nth(pick)
            .unwrap_or(0);
        let x = self.fighters[target].pos.x;
        if peril.kind == PerilKind::Bolt {
            peril.dir = if self.random() < 0.5 { -1.0 } else { 1.0 };
            let run_up = if peril.nature.sweep > 0.0 {
                LASER_START
            } else {
                0.0
            };
            peril.x = rite.spot(x) - peril.dir * run_up;
        } else {
            peril.dir = if self.fighters[villain].pos.x > x {
                -1.0
            } else {
                1.0
            };
            peril.x = rod_behind(x, peril.dir);
            if peril.x.abs() > self.arena_half {
                peril.dir = -peril.dir;
                peril.x = rod_behind(x, peril.dir);
            }
        }
        self.events.push(Event::Ordeal(OrdealEvent::Warned {
            kind: peril.kind,
            x: peril.x,
        }));
        true
    }
}
