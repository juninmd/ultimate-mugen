use super::*;

pub const BOSS_STUN_TICKS: u32 = 3 * 60;
pub const ENGINE_STATE_BOSS_STUN: i32 = 19904;
const DIZZY_ANIM: i32 = 5300;

pub fn boss_bars(life: f32, life_max: f32) -> u32 {
    let bar = (life_max / BOSS_LIFE_FACTOR).max(1.0);
    (life.clamp(0.0, life_max.max(0.0)) / bar).ceil() as u32
}

impl BossRules {
    pub fn stunned(&self) -> bool {
        self.stun > 0
    }
}

impl Match {
    pub(super) fn boss_stun_step(&mut self) {
        let Some(mut rules) = self.boss else { return };
        let Some(i) = self.idx(rules.id) else { return };
        let f = &self.fighters[i];
        let bars = boss_bars(f.life, f.life_max);
        let standing = f.alive && f.life > 0.0;
        if self.round_state != 2 || !standing {
            rules.stun = 0;
            rules.bars = bars;
            self.boss = Some(rules);
            if standing && self.fighters[i].state_no == ENGINE_STATE_BOSS_STUN {
                self.release_boss(i);
            }
            return;
        }
        let lost_bar = bars < rules.bars;
        if lost_bar {
            rules.bars = bars;
            rules.stun = BOSS_STUN_TICKS;
        } else if rules.stun > 0 && self.pause.is_none() {
            rules.stun -= 1;
        }
        self.boss = Some(rules);
        let held = self.fighters[i].state_no == ENGINE_STATE_BOSS_STUN;
        if rules.stunned() && !held {
            self.hold_boss_stunned(i);
        } else if !rules.stunned() && held {
            self.release_boss(i);
        }
        if lost_bar {
            self.events.push(Event::BossStun { fighter: rules.id });
        }
    }

    fn hold_boss_stunned(&mut self, i: usize) {
        self.change_engine_state(i, ENGINE_STATE_BOSS_STUN);
        let f = &mut self.fighters[i];
        f.state_giver = None;
        f.bind = None;
        f.asserts = 0;
        f.sprite_transform = None;
        f.hit_pause = 0;
        f.hit_shake = 0;
        f.vel = V2::default();
        if f.anim_real != DIZZY_ANIM {
            f.anim_loop_start = f.anim().map_or(0, |anim| anim.frames.len().saturating_sub(1));
        }
    }

    fn release_boss(&mut self, i: usize) {
        let own = self.fighters[i].def.clone();
        self.change_state(i, 0, own);
        self.fighters[i].ctrl = true;
    }
}
