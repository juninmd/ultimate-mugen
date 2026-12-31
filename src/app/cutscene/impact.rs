use super::direction::{Effect, Shot};
use crate::comic::ink::{self, Ink};
use crate::ui::{Ui, VH, VW};

pub(super) const HIT_AT: f32 = 0.55;
const CLASH_AT: f32 = 0.45;

pub(super) fn at(effect: Effect, t: f32) -> Option<Ink> {
    let hit = match effect {
        Effect::Strike => HIT_AT,
        Effect::Clash => CLASH_AT,
        _ => return None,
    };
    ink::frame(t - hit)
}

pub(super) fn backdrop(ink: &Ink, ui: &Ui, center: (f32, f32)) {
    ui.rect(0.0, 0.0, VW, VH, ink.ground);
    ink.focus(ui, center);
}

pub(super) fn center(shot: &Shot, project: impl Fn(f32, f32) -> (f32, f32)) -> (f32, f32) {
    let count = shot.cast.len().max(1) as f32;
    let sum = shot
        .cast
        .iter()
        .map(|a| project(a.at.x, a.at.y - a.at.h * 0.55))
        .fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    (sum.0 / count, sum.1 / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_strike_and_a_clash_are_drawn_in_ink() {
        assert!(
            at(Effect::Strike, HIT_AT - 0.01).is_none()
                && at(Effect::Strike, HIT_AT + 0.01).is_some()
        );
        assert!(
            at(Effect::Clash, CLASH_AT + 0.01).is_some()
                && at(Effect::Calm, HIT_AT + 0.01).is_none()
        );
    }
}
