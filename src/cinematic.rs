mod beat;
mod config;
mod ease;
mod framing;
#[cfg(test)]
mod framing_tests;
mod rig;
#[cfg(test)]
mod tests;

use crate::gfx::*;
use ume_engine::matchs::Match;

pub use beat::{Sample, Subject};
pub use framing::standing_height;
pub use rig::Rig;

use beat::sample;
use config::{config, Config};

const TICKS_PER_SECOND: f32 = 60.0;
const READY_TICKS: i32 = 41;
const WIN_POSE_TICKS: i32 = 170;
const FADE_OUT_TICKS: f32 = 14.0;
const FADE_IN_TICKS: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Intro,
    Round,
    Ko,
    Victory,
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub phase: Phase,
    pub subject: Subject,
    pub sample: Sample,
}

impl Frame {
    pub fn covers(&self, side: usize, winner_side: i32) -> bool {
        match self.subject {
            Subject::Both => true,
            Subject::P1 => side == 0,
            Subject::P2 => side == 1,
            Subject::Winner => side as i32 == winner_side,
        }
    }
}

pub fn frame_with(m: &Match, cfg: &Config) -> Option<Frame> {
    if !cfg.enabled || m.training {
        return None;
    }
    let ticks = m.round_time.max(0);
    let (phase, beats, ticks) = match m.round_state {
        1 if m.round_no == 1 && m.intro_ticks > 0 && !m.intro_skipped => {
            (Phase::Intro, &cfg.intro, ticks)
        }
        0 if m.round_no > 1 => (Phase::Round, &cfg.round, ticks),
        1 if m.round_no > 1 => (Phase::Round, &cfg.round, READY_TICKS + ticks),
        3 if m.won_by_ko && m.winner_side >= 0 => (Phase::Ko, &cfg.ko, ticks),
        4 if m.winner_side >= 0 => (Phase::Victory, &cfg.victory, ticks),
        _ => return None,
    };
    sample(beats, ticks as f32 / TICKS_PER_SECOND).map(|(subject, sample)| Frame {
        phase,
        subject,
        sample,
    })
}

pub fn frame(m: &Match) -> Option<Frame> {
    frame_with(m, config())
}

pub fn curtain(m: &Match) -> f32 {
    let another_round = m.wins.iter().all(|&wins| wins < m.rounds_to_win);
    let ticks = m.round_time as f32;
    match m.round_state {
        _ if m.training => 0.0,
        4 if another_round => {
            ((ticks - WIN_POSE_TICKS as f32) / FADE_OUT_TICKS + 1.0).clamp(0.0, 1.0)
        }
        0 if m.round_no > 1 => (1.0 - ticks / FADE_IN_TICKS).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

pub fn draw_curtain(m: &Match) {
    let dark = curtain(m);
    if dark > 0.0 {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.0, dark),
        );
    }
}

pub fn view_for(m: &Match, side: usize) -> Sample {
    if crate::tweaks::current().reduce_motion {
        return Sample::default();
    }
    frame(m)
        .filter(|f| f.covers(side, m.winner_side))
        .map_or_else(Sample::default, |f| f.sample)
}

const CHEST: f32 = 0.55;

pub fn close_up(scale: &mut f32, feet_y: &mut f32, height: f32, view: &Sample) -> f32 {
    if view.detail <= 0.0 {
        return 0.0;
    }
    let zoom = 1.0 + view.detail;
    let full = height * *scale;
    let lean = (view.detail * 2.0).min(1.0);
    let hold = view.aim * (1.0 - lean) + CHEST * lean;
    *feet_y += (view.aim * zoom - hold) * full;
    *scale *= zoom;
    view.aim.max(f32::EPSILON)
}
