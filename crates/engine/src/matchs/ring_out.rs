use super::power_arena::ENGINE_STATE_ARENA_EXIT;
use super::Match;

pub const RING_OUT_MAX_LAUNCH: f32 = 2.5;
const FORCED_FALL_BELOW: f32 = 0.35;
const FORCED_LIFT: f32 = 4.0;

pub fn launch_scale(life: f32, life_max: f32) -> f32 {
    let lost = 1.0 - (life / life_max.max(1.0)).clamp(0.0, 1.0);
    1.0 + (RING_OUT_MAX_LAUNCH - 1.0) * lost * lost
}

impl Match {
    pub fn enable_ring_out(&mut self) {
        self.ring_out = self.power_arena;
    }

    pub(super) fn ring_out_launch(&mut self, d: usize, guarded: bool) {
        if !self.ring_out {
            return;
        }
        let f = &mut self.fighters[d];
        f.life = f.life.max(1.0);
        f.alive = true;
        if guarded || f.is_helper {
            return;
        }
        let k = launch_scale(f.life, f.life_max);
        let lift = -FORCED_LIFT * k * f.lscl;
        let g = &mut f.ghv;
        g.xvel *= k;
        g.fall_xvel *= k;
        if f.life <= f.life_max * FORCED_FALL_BELOW {
            g.fall = true;
            g.yvel = g.yvel.min(lift);
            g.fall_yvel = g.fall_yvel.min(lift);
        }
    }

    pub(super) fn ring_out_step(&mut self) {
        if !self.ring_out {
            return;
        }
        for f in self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.state_no != ENGINE_STATE_ARENA_EXIT)
        {
            if f.life < 1.0 && !f.destroyed {
                f.life = 1.0;
                f.alive = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{launch_scale, RING_OUT_MAX_LAUNCH};

    #[test]
    fn launches_grow_as_life_drains() {
        assert_eq!(launch_scale(1000.0, 1000.0), 1.0);
        assert!(launch_scale(500.0, 1000.0) > 1.0);
        assert!(launch_scale(100.0, 1000.0) > launch_scale(500.0, 1000.0));
        assert_eq!(launch_scale(0.0, 1000.0), RING_OUT_MAX_LAUNCH);
        assert_eq!(launch_scale(10.0, 0.0), 1.0);
    }
}
