use super::ObjectEvent;
use crate::fighter::GetHitVars;
use crate::matchs::Match;

pub const MAX_DANGERS: usize = 16;
const MAX_STRUCK: usize = 8;
const FALL_TICKS: i32 = 14;
const FALL_HEIGHT: f32 = 300.0;
const REST_TICKS: i32 = 26;
const HEAD_ROOM: f32 = 0.6;
const LANE_SLACK: f32 = 4.0;
const DOWNED_DRAG: f32 = 0.93;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Course {
    Rolls { speed: f32, until: f32 },
    Falls,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Danger {
    pub kind: u16,
    pub course: Course,
    pub x: f32,
    pub lane: f32,
    pub half_width: f32,
    pub height: f32,
    pub depth: f32,
    pub harm: f32,
    pub warn: i32,
    pub warned: i32,
    pub age: i32,
    pub launch: [f32; 2],
    pub gentle: bool,
    pub quiet: bool,
    pub grit: i32,
    pub altitude: f32,
    pub hold: i32,
    pub downed: i32,
    pub sore: i32,
    struck: [u32; MAX_STRUCK],
    hits: usize,
}

impl Danger {
    pub fn new(kind: u16, course: Course, x: f32, lane: f32, warn: i32) -> Self {
        let warn = warn.max(1);
        Danger {
            kind,
            course,
            x,
            lane,
            half_width: 20.0,
            height: 40.0,
            depth: 6.0,
            harm: 0.1,
            warn,
            warned: warn,
            age: 0,
            launch: [3.4, -5.6],
            gentle: false,
            quiet: false,
            grit: 0,
            altitude: 0.0,
            hold: 0,
            downed: 0,
            sore: 0,
            struck: [0; MAX_STRUCK],
            hits: 0,
        }
    }

    pub fn warning(&self) -> f32 {
        1.0 - self.warn as f32 / self.warned as f32
    }

    pub fn lift(&self) -> f32 {
        match self.course {
            Course::Falls => -self.drop_height() * (self.warn.min(FALL_TICKS) as f32 / FALL_TICKS as f32),
            Course::Rolls { .. } => -self.altitude,
        }
    }

    fn drop_height(&self) -> f32 {
        if self.altitude > 0.0 {
            self.altitude
        } else {
            FALL_HEIGHT
        }
    }

    pub fn in_sight(&self) -> bool {
        self.warn
            <= if self.course == Course::Falls {
                FALL_TICKS
            } else {
                0
            }
    }

    fn over(&self) -> bool {
        if self.downed == 1 {
            return true;
        }
        match self.course {
            Course::Falls => self.age > REST_TICKS,
            Course::Rolls { speed, until } => (self.x - until) * speed.signum() >= 0.0,
        }
    }

    fn biting(&self) -> bool {
        !self.gentle && self.downed == 0 && self.warn == 0 && (self.course != Course::Falls || self.age <= 2)
    }

    fn advance(&mut self) {
        self.age += 1;
        self.sore = (self.sore - 1).max(0);
        self.hold = (self.hold - 1).max(0);
        if self.downed > 1 {
            self.downed -= 1;
        }
        if let (0, Course::Rolls { speed, .. }) = (self.hold, &mut self.course) {
            if self.downed > 0 {
                *speed *= DOWNED_DRAG;
            }
            self.x += *speed;
        }
    }

    fn strikes_once(&mut self, id: u32) -> bool {
        if self.hits >= MAX_STRUCK || self.struck[..self.hits].contains(&id) {
            return false;
        }
        self.struck[self.hits] = id;
        self.hits += 1;
        true
    }
}

impl Match {
    pub(super) fn step_dangers(&mut self) {
        for di in 0..self.objects.dangers.len() {
            let landed = {
                let d = &mut self.objects.dangers[di];
                if d.warn > 0 {
                    d.warn -= 1;
                    d.warn == 0 && !d.gentle
                } else {
                    d.advance();
                    false
                }
            };
            if landed {
                let d = &self.objects.dangers[di];
                let (kind, x, lane, falls) = (d.kind, d.x, d.lane, d.course == Course::Falls);
                self.objects.emit(ObjectEvent::DangerArrived {
                    kind,
                    x,
                    lane,
                    falls,
                });
            }
            if self.objects.dangers[di].biting() {
                self.danger_bites(di);
            }
        }
        self.objects.dangers.retain(|d| !d.over());
    }

    fn danger_bites(&mut self, di: usize) {
        for fi in 0..self.fighters.len() {
            let d = &self.objects.dangers[di];
            let f = &self.fighters[fi];
            if f.is_helper
                || f.destroyed
                || f.ikemen.standby
                || !f.alive
                || f.unhittable > 0
                || f.state_type == 'L'
            {
                continue;
            }
            let beside = (f.pos.x - d.x).abs() > d.half_width + 8.0;
            let above = f.pos.y < -d.height * HEAD_ROOM;
            let aside = (self.lane_of(fi) - d.lane).abs() > d.depth + LANE_SLACK;
            if beside || above || aside {
                continue;
            }
            let (kind, id, x, lane) = (d.kind, f.id, d.x, d.lane);
            let (harm, launch, course) = (d.harm, d.launch, d.course);
            if !self.objects.dangers[di].strikes_once(id) {
                continue;
            }
            let push = match course {
                Course::Rolls { speed, .. } => speed.signum(),
                Course::Falls => {
                    if self.fighters[fi].pos.x >= x {
                        1.0
                    } else {
                        -1.0
                    }
                }
            };
            let floor = self.hazard_floor(fi);
            let share = if floor > 0.0 {
                harm
            } else {
                (harm * 5.0).min(0.7)
            };
            let f = &mut self.fighters[fi];
            f.life = (f.life - f.life_max * share).max(floor);
            if launch != [0.0, 0.0] {
                self.launch_fighter(fi, push * launch[0], launch[1]);
                self.shake_with_dir(8, 7.0, 3.6, 0.0, 0);
            }
            self.objects.emit(ObjectEvent::DangerHit {
                kind,
                fighter: id,
                x,
                lane,
            });
        }
    }

    pub(super) fn hazard_floor(&self, fi: usize) -> f32 {
        if self.lanes.active && self.fighters[fi].side != self.objects.collector_side {
            0.0
        } else {
            1.0
        }
    }

    pub(super) fn launch_fighter(&mut self, fi: usize, vx: f32, vy: f32) {
        let f = &mut self.fighters[fi];
        f.vel.x = vx;
        f.vel.y = vy;
        f.hit_shake = f.hit_shake.max(6);
        if vy < -0.5 {
            let def = f.def.clone();
            f.ghv = GetHitVars::default();
            f.ghv.fall = true;
            f.ghv.yaccel = f.c("movement.yaccel", 0.44);
            f.ghv.xvel = vx;
            f.ghv.yvel = vy;
            f.ctrl = false;
            f.move_type = 'H';
            self.change_state(fi, 5030, def);
        }
    }
}
