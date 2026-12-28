use super::*;

pub const MAX_PERILS: usize = 8;
pub const ROD_STEP: f32 = super::ARENA_HALF_WIDTH / 2.0;
pub(super) const FIRST_REST: i32 = 240;
pub(super) const REST_AFTER_GLOBE: i32 = 45;
const RESTS: [i32; 3] = [540, 440, 360];
const WAVE_GAP: i32 = 66;
const BOLT_GAP: i32 = 20;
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

impl Storm {
    fn queue(&mut self, kind: PerilKind, delay: i32) {
        if let Some(slot) = self.perils.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(Peril::new(kind, delay));
        }
    }
}

impl Match {
    pub(super) fn plan_volley(&mut self, storm: &mut Storm, villain: usize) {
        storm.rest -= 1;
        if storm.rest > 0 || storm.recoil > 0 || storm.perils.iter().any(Option::is_some) {
            return;
        }
        let hurt = rage(self.fighters[villain].life, self.fighters[villain].life_max);
        let rage = (hurt + self.round_no.max(1) as usize - 1).min(RESTS.len() - 1);
        let first = if storm.volleys < KINDS.len() as u32 {
            storm.volleys as usize
        } else {
            (self.random() * KINDS.len() as f32) as usize % KINDS.len()
        };
        storm.volleys += 1;
        storm.rest = RESTS[rage];
        let mut delay = 1;
        for turn in 0..=rage {
            let kind = KINDS[(first + turn) % KINDS.len()];
            if kind == PerilKind::Bolt {
                for _ in 0..4 {
                    storm.queue(kind, delay);
                    delay += BOLT_GAP;
                }
                delay += BOLT_GAP;
            } else {
                storm.queue(kind, delay);
                delay += WAVE_GAP;
            }
        }
    }

    pub(super) fn place_peril(&mut self, peril: &mut Peril, villain: usize) -> bool {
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
            peril.x = x;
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
        self.events.push(Event::Storm(StormEvent::Warned {
            kind: peril.kind,
            x: peril.x,
        }));
        true
    }
}
