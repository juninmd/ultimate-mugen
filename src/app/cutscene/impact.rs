use super::direction::{Effect, Shot};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::ui::{Ui, VH, VW};

pub(super) const HIT_AT: f32 = 0.55;
const CLASH_AT: f32 = 0.45;
const BEAT: f32 = 0.085;
const BLOOD: Color = Color::new(0.72, 0.05, 0.1, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Impact {
    pub ground: Color,
    pub figures: Color,
    pub lines: Color,
    step: f32,
}

pub(super) fn at(effect: Effect, t: f32) -> Option<Impact> {
    let hit = match effect {
        Effect::Strike => HIT_AT,
        Effect::Clash => CLASH_AT,
        _ => return None,
    };
    match ((t - hit) / BEAT).floor() as i32 {
        _ if t < hit => None,
        0 => Some(Impact { ground: INK, figures: WHITE, lines: BLOOD, step: 0.0 }),
        1 => Some(Impact { ground: BLOOD, figures: INK, lines: INK, step: 1.0 }),
        _ => None,
    }
}

impl Impact {
    pub(super) fn backdrop(&self, ui: &Ui, center: (f32, f32)) {
        ui.rect(0.0, 0.0, VW, VH, self.ground);
        tone::focus_lines(ui, center, 210.0, 64, self.step, self.lines);
    }
}

pub(super) fn center(shot: &Shot, project: impl Fn(f32, f32) -> (f32, f32)) -> (f32, f32) {
    let count = shot.cast.len().max(1) as f32;
    let sum = shot.cast.iter().map(|a| project(a.at.x, a.at.y - a.at.h * 0.55)).fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    (sum.0 / count, sum.1 / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_is_drawn_in_two_quick_frames_and_never_on_a_white_screen() {
        assert!(at(Effect::Strike, HIT_AT - 0.01).is_none() && at(Effect::Strike, HIT_AT + BEAT * 2.1).is_none());
        assert!(at(Effect::Calm, HIT_AT + 0.01).is_none() && at(Effect::Strike, 99.0).is_none());
        for t in [HIT_AT + 0.01, HIT_AT + BEAT + 0.01] {
            let ground = at(Effect::Strike, t).unwrap().ground;
            assert!(ground.r * 0.3 + ground.g * 0.6 + ground.b * 0.1 < 0.3);
        }
    }
}
