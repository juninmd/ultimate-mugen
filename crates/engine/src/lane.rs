use crate::fighter::V2;
use crate::matchs::{Event, Match, StageInfo};

mod bowling;
mod depth;
mod stride;
mod tactics;

pub use stride::{Stride, STEP};
pub use tactics::{ai_brawler_step, ai_lane_bits};

pub const LANE_REACH: f32 = 14.0;
pub const LANE_ALIGN: f32 = 6.0;
pub const SCROLL_SPEED: f32 = 14.0;
pub const EXIT_REACH: f32 = 28.0;
const FOE_JOG: f32 = 2.6;

#[derive(Clone, Debug)]
pub struct LaneRules {
    pub active: bool,
    pub far: f32,
    pub near: f32,
    pub show_foe_hud: bool,
    pub target_x: f32,
    pub bound_span: f32,
    pub gate: bool,
}

impl Default for LaneRules {
    fn default() -> Self {
        LaneRules {
            active: false,
            far: -20.0,
            near: 10.0,
            show_foe_hud: true,
            target_x: 0.0,
            bound_span: 0.0,
            gate: false,
        }
    }
}

impl LaneRules {
    pub fn is_scrolling(&self, stage: &StageInfo) -> bool {
        self.active
            && !self.gate
            && self.bound_span > 0.0
            && stage.bound_left < self.target_x - self.bound_span - 0.5
    }
}

impl Match {
    pub fn lane_of(&self, i: usize) -> f32 {
        let f = &self.fighters[i];
        if !f.is_helper || f.drift.loose {
            return f.lane;
        }
        self.idx(f.root)
            .map(|r| self.fighters[r].lane)
            .unwrap_or(f.lane)
    }

    pub fn same_lane(&self, a: usize, b: usize) -> bool {
        !self.lanes.active || (self.lane_of(a) - self.lane_of(b)).abs() <= LANE_REACH
    }

    pub fn is_lane_scrolling(&self) -> bool {
        self.lanes.is_scrolling(&self.stage)
    }

    fn lane_gate_hold(&mut self) -> bool {
        if !self.lanes.gate {
            return false;
        }
        let hero_at_exit = self.fighters.iter().any(|f| {
            !f.is_helper
                && !f.destroyed
                && f.side == 0
                && f.pos.x >= self.stage.bound_right - EXIT_REACH
        });
        if hero_at_exit {
            self.lanes.gate = false;
            return false;
        }
        self.round_time = 0;
        self.timer = if self.round_ticks > 0 {
            self.round_ticks
        } else {
            99 * 60
        };
        for f in self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && !f.destroyed && f.side != 0)
        {
            f.vel = V2::default();
            f.ctrl = false;
        }
        true
    }

    pub(crate) fn lane_scroll_step(&mut self) -> bool {
        if self.lanes.active
            && !self.lanes.show_foe_hud
            && self.round_state == 3
            && self.winner_side == 0
        {
            self.announce = None;
            self.slow_mo = self.slow_mo.min(5);
            let settled = self.roots().all(|f| {
                f.ikemen.standby
                    || if f.alive {
                        f.move_type != 'H' && (f.ctrl || f.state_no == 0 || f.state_no == 20)
                    } else {
                        f.state_no == 5150 || f.state_no == 5110
                    }
            });
            if (settled && self.round_time > 10) || self.round_time > 85 {
                if !self.match_over {
                    self.match_over = true;
                    self.events.push(Event::MatchOver(0));
                }
            }
        }
        if self.lane_gate_hold() {
            return false;
        }
        if !self.is_lane_scrolling() {
            return false;
        }
        self.round_time = 0;
        self.timer = if self.round_ticks > 0 {
            self.round_ticks
        } else {
            99 * 60
        };
        let center = self.lanes.target_x;
        let target_left = center - self.lanes.bound_span;
        let hero_target_x = self.stage.p1x;
        let remaining = (center - self.camera.x).max(0.0);
        let pace = (remaining * 0.18).clamp(4.5, SCROLL_SPEED);
        let next_left = (self.stage.bound_left + pace).min(target_left);
        let next_cam = (self.camera.x + pace).min(center);
        let foe_entry = center + self.view_w * 0.36;
        let mut hero_arrived = true;
        let mut foe_slot = 0usize;
        for f in self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && !f.destroyed)
        {
            if f.side == 0 {
                if f.pos.x < hero_target_x {
                    f.pos.x = (f.pos.x + pace * 0.85).min(hero_target_x);
                }
                f.facing = 1.0;
                if f.pos.x < hero_target_x - 1.0 {
                    hero_arrived = false;
                }
            } else {
                let goal = foe_entry + foe_slot as f32 * 26.0;
                foe_slot += 1;
                if remaining < self.view_w * 0.85 && f.pos.x > goal {
                    f.pos.x = (f.pos.x - FOE_JOG).max(goal);
                }
                f.vel = V2::default();
                f.facing = -1.0;
                f.ctrl = false;
            }
        }
        let arrived = next_left >= target_left - 0.5 && next_cam >= center - 0.5 && hero_arrived;
        if arrived {
            self.stage.bound_left = target_left;
            self.stage.bound_right = center + self.lanes.bound_span;
            self.camera.x = center;
            for i in 0..self.fighters.len() {
                if self.fighters[i].is_helper || self.fighters[i].destroyed {
                    continue;
                }
                if self.fighters[i].side != 0 {
                    self.fighters[i].cmd.active.clear();
                    self.fighters[i].vel = V2::default();
                }
                self.fighters[i].ctrl = true;
            }
        } else {
            self.stage.bound_left = next_left.min(target_left - 1.0);
            self.camera.x = next_cam;
        }
        true
    }
}
