use super::{GetHitVars, HitDefData};

impl GetHitVars {
    pub fn record_blow(
        &mut self,
        hd: &HitDefData,
        air: bool,
        down: bool,
        dir: f32,
        standing_push: Option<f32>,
    ) {
        self.animtype = if air { hd.air_animtype } else { hd.animtype };
        self.groundtype = hd.ground_type;
        self.airtype = hd.air_type;
        self.kind = if air { 3 } else { hd.ground_type };
        self.fall = if air { hd.air_fall } else { hd.fall };
        (self.hittime, self.slidetime, self.ctrltime) = (
            if down {
                hd.down_hit_time
            } else if air {
                hd.air_hit_time
            } else {
                hd.ground_hit_time
            },
            hd.ground_slide_time,
            hd.ground_hit_time,
        );
        let [x, y] = if down {
            hd.down_vel
        } else if air {
            hd.air_vel
        } else {
            hd.ground_vel
        };
        self.xvel = x * dir * standing_push.unwrap_or(1.0);
        self.yvel = if standing_push.is_some() { 0.0 } else { y };
        (self.yaccel, self.xaccel) = (hd.yaccel, hd.xaccel * dir);
        (self.hit_id, self.chainid) = (hd.id, hd.chain_id.unwrap_or(-1));
        self.fall_env_shake = hd.fall_env_shake;
        (self.down_bounce, self.wall_bounce) = (hd.down_bounce, hd.wall_bounce);
        self.fall_xvel = hd.fall_xvel.map_or(self.xvel, |x| x * dir);
        self.fall_yvel = hd.fall_yvel;
        (self.fall_recover, self.fall_recover_time) = (hd.fall_recover, hd.fall_recover_time);
        (self.fall_damage, self.fall_kill, self.kill) = (hd.fall_damage, hd.fall_kill, hd.kill);
    }

    pub fn readable_damage(&self, hit_shake: i32) -> f32 {
        if self.damage_once && hit_shake > 0 {
            0.0
        } else {
            self.damage
        }
    }

    pub fn spend_overridden_damage(&mut self) {
        if std::mem::take(&mut self.damage_once) {
            self.damage = 0.0;
        }
    }
}
