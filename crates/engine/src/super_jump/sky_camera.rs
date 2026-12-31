use crate::fighter::Fighter;
use crate::matchs::Match;

const FEET_LINE: f32 = 0.62;
const FOLLOW: f32 = 0.3;
const HEAD_ROOM: f32 = 34.0;
const FOOT_ROOM: f32 = 26.0;

impl Match {
    pub fn view_top(&self) -> f32 {
        self.camera.y - self.sky_lift
    }

    fn sky_star(&self) -> Option<&Fighter> {
        if self.round_state > 2 || self.power_arena || self.ring3d.is_some() {
            return None;
        }
        let human = self.roots().any(|f| f.piloted && f.alive);
        self.roots()
            .filter(|f| f.super_jumping() && f.alive && (f.piloted || !human))
            .min_by(|a, b| a.pos.y.total_cmp(&b.pos.y))
    }

    pub(crate) fn lift_to_the_sky(&mut self) {
        let wanted = self.sky_star().map(|f| {
            let feet = f.pos.y - self.camera.y + self.stage.zoffset;
            (feet, f.height_top())
        });
        let Some((feet, height)) = wanted else {
            self.sky_lift = if self.sky_lift < 0.5 {
                0.0
            } else {
                self.sky_lift * (1.0 - FOLLOW)
            };
            return;
        };
        let target = (self.view_h * FEET_LINE - feet).max(0.0);
        let eased = self.sky_lift + (target - self.sky_lift) * FOLLOW;
        let lowest = (height + HEAD_ROOM - feet).max(0.0);
        let highest = (self.view_h - FOOT_ROOM - feet).max(lowest);
        self.sky_lift = eased.clamp(lowest, highest);
    }
}
