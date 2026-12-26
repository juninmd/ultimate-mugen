use super::*;

pub const BOSS_RAGE_LIFE: f32 = 0.5;
pub const BOSS_FINAL_LIFE: f32 = 0.2;
pub const BOSS_RAGE_ATTACK: f32 = 1.25;
pub const BOSS_FINAL_SPEED: u32 = BOSS_SPEED_FACTOR + 1;
const PHASE_SHAKE_TICKS: i32 = 30;
const PHASE_SHAKE: f32 = 4.0;

pub fn boss_phase_for(life: f32, life_max: f32) -> u8 {
    let ratio = if life_max > 0.0 { life / life_max } else { 1.0 };
    if ratio <= BOSS_FINAL_LIFE {
        2
    } else if ratio <= BOSS_RAGE_LIFE {
        1
    } else {
        0
    }
}

impl Match {
    pub fn boss_phase(&self) -> u8 {
        self.boss.map_or(0, |rules| rules.phase)
    }

    pub(super) fn boss_phase_step(&mut self) {
        let Some(rules) = self.boss else { return };
        let Some(i) = self.idx(rules.id) else { return };
        let f = &self.fighters[i];
        if !f.alive || f.life <= 0.0 || self.round_state != 2 {
            return;
        }
        let target = boss_phase_for(f.life, f.life_max);
        for phase in rules.phase + 1..=target {
            self.enter_boss_phase(i, phase);
        }
    }

    fn enter_boss_phase(&mut self, i: usize, phase: u8) {
        if phase == 1 {
            self.fighters[i].attack_mul *= BOSS_RAGE_ATTACK;
        }
        if let Some(rules) = self.boss.as_mut() {
            rules.phase = phase;
            if phase >= 2 {
                rules.speed = rules.speed.max(BOSS_FINAL_SPEED);
            }
        }
        self.do_shake(PHASE_SHAKE_TICKS, PHASE_SHAKE);
        self.events.push(Event::BossPhase {
            fighter: self.fighters[i].id,
            phase,
        });
    }
}
