use crate::matchs::Match;

const BOWL_MIN_SPEED: f32 = 3.2;
const BOWL_RANGE_X: f32 = 28.0;
const BOWL_RANGE_Y: f32 = 52.0;
const BOWL_DAMAGE: f32 = 28.0;
const BOWL_VEL_X: f32 = -3.8;
const BOWL_VEL_Y: f32 = -5.2;
const BOWL_UNHITTABLE: i32 = 12;
const BOWL_SCORE: f64 = 150.0;
const MAX_BOWLS_PER_TICK: usize = 8;

impl Match {
    pub(crate) fn lane_bowling_step(&mut self) {
        if !self.lanes.active || self.round_state != 2 || self.pause.is_some() {
            return;
        }
        let mut hits = [(0usize, 0usize); MAX_BOWLS_PER_TICK];
        let mut len = 0usize;
        for a in 0..self.fighters.len() {
            let fa = &self.fighters[a];
            let flying = !fa.is_helper
                && !fa.destroyed
                && fa.move_type == 'H'
                && (fa.ghv.fall || fa.state_type == 'A')
                && fa.vel.x.abs() >= BOWL_MIN_SPEED * fa.lscl
                && fa.hit_pause == 0
                && fa.hit_shake == 0;
            if !flying {
                continue;
            }
            for d in 0..self.fighters.len() {
                if d == a || len >= MAX_BOWLS_PER_TICK {
                    continue;
                }
                if hits[..len].iter().any(|&(_, prev)| prev == d) {
                    continue;
                }
                let fd = &self.fighters[d];
                let standing = !fd.is_helper
                    && !fd.destroyed
                    && fd.alive
                    && fd.faction == fa.faction
                    && fd.move_type != 'H'
                    && fd.unhittable == 0
                    && !fd.ikemen.standby;
                if !standing || !self.same_lane(a, d) {
                    continue;
                }
                let dx = (fa.pos.x - fd.pos.x).abs();
                let dy = (fa.pos.y - fd.pos.y).abs();
                if dx <= BOWL_RANGE_X * fd.lscl && dy <= BOWL_RANGE_Y * fd.lscl {
                    hits[len] = (a, d);
                    len += 1;
                }
            }
        }
        for &(a, d) in &hits[..len] {
            let (ax, attacker_id) = (self.fighters[a].pos.x, self.fighters[a].last_hit_by);
            let own = self.fighters[d].def.clone();
            {
                let fd = &mut self.fighters[d];
                fd.facing = if ax >= fd.pos.x { 1.0 } else { -1.0 };
                fd.life = (fd.life - BOWL_DAMAGE).max(0.0);
                if fd.life <= 0.0 {
                    fd.alive = false;
                }
                fd.move_type = 'H';
                fd.state_type = 'A';
                fd.ctrl = false;
                fd.ghv.fall = true;
                fd.vel.x = BOWL_VEL_X * fd.lscl;
                fd.vel.y = BOWL_VEL_Y * fd.lscl;
                fd.hit_shake = 4;
                fd.unhittable = BOWL_UNHITTABLE;
                fd.last_hit_by = attacker_id;
            }
            self.change_state(d, 5050, own);
            if let Some(aid) = attacker_id {
                if let Some(att) = self.fighters.iter_mut().find(|f| f.id == aid) {
                    att.combo_count += 1;
                    att.combo_damage += BOWL_DAMAGE;
                    att.combo_timer = att.combo_timer.max(90);
                    att.score += BOWL_SCORE;
                    att.score_total += BOWL_SCORE;
                }
            }
            self.shake(6, 12.0, 3.5, 0.0);
            self.sound(d, 5, 0, false, Some("hitheavy"));
        }
    }
}
