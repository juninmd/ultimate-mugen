use super::{Match, PauseState};

const PILOT_MARGIN: f32 = 48.0;
const PILOT_HEADROOM: f32 = 96.0;
const AWAKENING_TICKS: i32 = 60;
const CROWD_SHAKE_TICKS: i32 = 14;
const CROWD_SHAKE: f32 = 3.0;

impl Match {
    pub fn crowded(&self) -> bool {
        self.power_arena || self.num_players() > 2
    }

    pub(crate) fn add_slow_mo(&mut self, ticks: i32) {
        if !self.crowded() {
            self.slow_mo = self.slow_mo.max(ticks);
        }
    }

    pub(super) fn awakening_flare(&mut self, i: usize) {
        if self.crowded() {
            let f = &mut self.fighters[i];
            f.unhittable = f.unhittable.max(AWAKENING_TICKS);
            if f.piloted {
                self.do_shake(CROWD_SHAKE_TICKS, CROWD_SHAKE);
            }
            return;
        }
        self.pause = Some(PauseState {
            by: self.fighters[i].id,
            time: AWAKENING_TICKS,
            move_time: AWAKENING_TICKS,
            is_super: true,
            darken: true,
            unhittable: true,
            p2_def_mul: 1.0,
            pause_bg: true,
            ..Default::default()
        });
        self.do_shake(40, 5.0);
    }

    fn piloted_span(&self) -> Option<(f32, f32, f32, f32)> {
        if !self.crowded() {
            return None;
        }
        self.roots()
            .filter(|f| f.piloted && f.alive && !f.destroyed && !f.ikemen.standby)
            .fold(None, |span, f| {
                let (x, y) = (f.pos.x, f.pos.y);
                Some(
                    span.map_or((x, x, y, y), |(lo, hi, top, low): (f32, f32, f32, f32)| {
                        (lo.min(x), hi.max(x), top.min(y), low.max(y))
                    }),
                )
            })
    }

    pub(super) fn keep_pilots_framed(&mut self, free_vertical: bool) {
        let Some((lo, hi, top, low)) = self.piloted_span() else {
            return;
        };
        let half = self.view_w / 2.0;
        let margin = PILOT_MARGIN.min(half * 0.5);
        let (min_x, max_x) = (hi - half + margin, lo + half - margin);
        let want_x = if min_x <= max_x {
            self.camera.x.clamp(min_x, max_x)
        } else {
            (lo + hi) * 0.5
        };
        self.camera.x = want_x;
        if !free_vertical {
            self.camera.x =
                crate::clamp::ordered(self.camera.x, self.stage.bound_left, self.stage.bound_right);
            return;
        }
        let zoffset = self.stage.zoffset;
        let (min_y, max_y) = (
            low + zoffset - self.view_h + margin,
            top + zoffset - PILOT_HEADROOM.min(self.view_h * 0.4),
        );
        let want_y = if min_y <= max_y {
            self.camera.y.clamp(min_y, max_y)
        } else {
            (min_y + max_y) * 0.5
        };
        self.camera.y = want_y;
    }
}
