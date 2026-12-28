use super::strikes::touching;
use super::{Danger, ObjectEvent, REHIT_TICKS};
use crate::matchs::Match;

pub const DOWNED_TICKS: i32 = 46;
const GROUNDED: f32 = -2.0;

impl Danger {
    pub fn is_standing(&self) -> bool {
        self.downed == 0
    }

    fn body(&self) -> [f32; 4] {
        let feet = -self.altitude;
        [
            self.x - self.half_width,
            feet - self.height,
            self.x + self.half_width,
            feet,
        ]
    }

    fn can_be_struck(&self) -> bool {
        self.grit > 0 && self.warn == 0 && self.sore == 0 && self.downed == 0
    }
}

impl Match {
    pub(super) fn strike_passersby(&mut self, a: usize, reach: [f32; 4], from: f32) -> bool {
        let mut connected = false;
        for di in 0..self.objects.dangers.len() {
            let d = &self.objects.dangers[di];
            if !d.can_be_struck()
                || !self.lanes_touch(from, d.lane, d.depth)
                || touching(reach, d.body()).is_none()
            {
                continue;
            }
            let fighter = self.fighters[a].root;
            let d = &mut self.objects.dangers[di];
            d.grit -= 1;
            d.sore = REHIT_TICKS;
            d.hold = 0;
            let downed = d.grit == 0;
            if downed {
                d.downed = DOWNED_TICKS;
            }
            let (kind, x, lane) = (d.kind, d.x, d.lane);
            self.objects.emit(ObjectEvent::DangerStruck {
                kind,
                fighter,
                x,
                lane,
                downed,
            });
            connected = true;
        }
        connected
    }

    pub fn quake(&mut self, harm: f32, lift: f32) {
        let mut struck = 0;
        for fi in 0..self.fighters.len() {
            let f = &self.fighters[fi];
            let steady = f.is_helper
                || f.destroyed
                || f.ikemen.standby
                || !f.alive
                || f.unhittable > 0
                || f.state_type == 'L'
                || f.pos.y < GROUNDED;
            if steady {
                continue;
            }
            let floor = self.hazard_floor(fi);
            let f = &mut self.fighters[fi];
            f.life = (f.life - f.life_max * harm).max(floor);
            self.launch_fighter(fi, 0.0, -lift);
            struck += 1;
        }
        self.shake_with_dir(26, 6.0, 5.0, 0.0, 0);
        self.objects.emit(ObjectEvent::Quaked { struck });
    }
}
