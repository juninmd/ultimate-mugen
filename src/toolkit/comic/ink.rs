use super::{tone, INK};
use crate::gfx::*;
use crate::ui::Ui;

const BEAT: f32 = 0.085;
const BLOOD: Color = Color::new(0.72, 0.05, 0.1, 1.0);
const LINES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub ground: Color,
    pub figures: Color,
    pub lines: Color,
    step: f32,
}

pub fn frame(since_the_blow: f32) -> Option<Ink> {
    match (since_the_blow / BEAT).floor() as i32 {
        0 => Some(Ink {
            ground: INK,
            figures: WHITE,
            lines: BLOOD,
            step: 0.0,
        }),
        1 => Some(Ink {
            ground: BLOOD,
            figures: INK,
            lines: INK,
            step: 1.0,
        }),
        _ => None,
    }
}

impl Ink {
    pub fn focus(&self, ui: &Ui, center: (f32, f32)) {
        tone::focus_lines(ui, center, 210.0, LINES, self.step, self.lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_is_drawn_in_two_quick_frames_and_never_on_a_white_screen() {
        assert!(frame(-0.01).is_none() && frame(BEAT * 2.1).is_none() && frame(99.0).is_none());
        for t in [0.01, BEAT + 0.01] {
            let ground = frame(t).unwrap().ground;
            assert!(ground.r * 0.3 + ground.g * 0.6 + ground.b * 0.1 < 0.3);
        }
    }
}
