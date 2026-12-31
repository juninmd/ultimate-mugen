use super::*;
use crate::input::k;
use crate::stage_objects::{Course, Danger};

pub const GRUDGE_KIND: u16 = u16::MAX;
const LAST_BREATH_HEAL: f32 = 0.2;
const BLAST_REACH: f32 = 86.0;
const BLAST_HARM: f32 = 0.05;
const WAVE_SPEED: f32 = 4.6;
const WAVE_HEIGHT: f32 = 34.0;
const RAIN_SHARDS: i32 = 3;
const RAIN_GAP: i32 = 22;
const RAIN_WARNING: i32 = 34;
const RAIN_SPREAD: f32 = 30.0;
const STEP_BEHIND: f32 = 38.0;

impl Match {
    pub(super) fn unleash_grudge(&mut self, i: usize, technique: Technique, rule: GrudgeRule) {
        match technique {
            Technique::Wave => self.grudge_wave(i, rule),
            Technique::ShadowStep => self.grudge_shadow_step(i),
            Technique::Rain => self.grudge_rain(i, rule),
            Technique::LastBreath => self.grudge_last_breath(i),
        }
    }

    fn grudge_danger(
        &self,
        i: usize,
        course: Course,
        x: f32,
        warn: i32,
        rule: GrudgeRule,
    ) -> Danger {
        let f = &self.fighters[i];
        let mut danger = Danger::new(GRUDGE_KIND, course, x, f.lane, warn);
        danger.quiet = true;
        danger.spares = Some(f.side);
        danger.harm = 0.06 + 0.01 * rule.level as f32;
        danger
    }

    fn grudge_wave(&mut self, i: usize, rule: GrudgeRule) {
        let (x, facing) = (self.fighters[i].pos.x, self.fighters[i].facing);
        let ways: &[f32] = if rule.level >= 4 {
            &[1.0, -1.0]
        } else {
            &[1.0]
        };
        for way in ways {
            let toward = facing * way;
            let until = x + toward * self.view_w * 1.2;
            let mut wave = self.grudge_danger(
                i,
                Course::Rolls {
                    speed: toward * WAVE_SPEED,
                    until,
                },
                x + toward * 26.0,
                1,
                rule,
            );
            wave.half_width = 12.0;
            wave.height = WAVE_HEIGHT;
            wave.depth = 10.0;
            wave.launch = [2.4, -4.6];
            self.objects.threaten(wave);
        }
    }

    fn grudge_rain(&mut self, i: usize, rule: GrudgeRule) {
        let Some(target) = self.grudge_target(i) else {
            return;
        };
        let (x, lane, facing) = (
            self.fighters[target].pos.x,
            self.fighters[target].lane,
            self.fighters[target].facing,
        );
        for shard in 0..RAIN_SHARDS + i32::from(rule.level >= 4) {
            let spread =
                [0.0, -RAIN_SPREAD, RAIN_SPREAD, -2.0 * RAIN_SPREAD][shard as usize % 4] * facing;
            let mut drop = self.grudge_danger(
                i,
                Course::Falls,
                x + spread,
                RAIN_WARNING + RAIN_GAP * shard,
                rule,
            );
            drop.lane = lane;
            drop.half_width = 13.0;
            drop.height = 60.0;
            drop.launch = [1.6, -4.2];
            self.objects.threaten(drop);
        }
    }

    fn grudge_shadow_step(&mut self, i: usize) {
        let Some(target) = self.grudge_target(i) else {
            return;
        };
        let (tx, lane, facing) = (
            self.fighters[target].pos.x,
            self.fighters[target].lane,
            self.fighters[target].facing,
        );
        let (left, right) = (self.stage.bound_left + 12.0, self.stage.bound_right - 12.0);
        let behind = tx - facing * STEP_BEHIND;
        let x = if behind < left || behind > right {
            tx + facing * STEP_BEHIND
        } else {
            behind
        };
        let f = &mut self.fighters[i];
        f.pos = V2 {
            x: crate::clamp::ordered(x, left, right),
            y: 0.0,
        };
        f.lane = lane;
        f.facing = if tx >= f.pos.x { 1.0 } else { -1.0 };
        f.assert_input = (k::Y, 2);
    }

    fn grudge_last_breath(&mut self, i: usize) {
        let f = &mut self.fighters[i];
        f.life = (f.life + f.life_max * LAST_BREATH_HEAL).min(f.life_max);
        let (x, lane, side) = (f.pos.x, f.lane, f.side);
        self.shake_with_dir(12, 8.0, 4.0, 0.0, 0);
        for at in 0..self.fighters.len() {
            let f = &self.fighters[at];
            let near = (f.pos.x - x).abs() <= BLAST_REACH
                && f.pos.y >= -BLAST_REACH
                && (f.lane - lane).abs() <= 24.0;
            if f.side == side || f.is_helper || f.destroyed || !f.alive || f.unhittable > 0 || !near
            {
                continue;
            }
            let push = if f.pos.x >= x { 1.0 } else { -1.0 };
            let f = &mut self.fighters[at];
            f.life = (f.life - f.life_max * BLAST_HARM).max(1.0);
            self.launch_fighter(at, push * 4.2, -5.0);
        }
    }
}
