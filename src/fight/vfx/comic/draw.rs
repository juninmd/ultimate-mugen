use super::Word;
use crate::comic::{burst, lettering, INK};
use crate::gfx::*;
use crate::poly::with_a;
use crate::ui::{Ui, VW};
use crate::vfx::Vfx;

pub(super) const LIFE: f32 = 0.62;
pub(super) const LOUDEST: f32 = 58.0;
const QUIETEST: f32 = 34.0;
const FADE: f32 = 0.16;
const PACE: f32 = 2.4;
const DRIFT: f32 = 26.0;
const SPLASH: f32 = 0.42;
const SAFE: (f32, f32, f32) = (24.0, 196.0, 560.0);
const SLOPE: f32 = -0.13;

pub(super) fn size_for(damage: f32) -> f32 {
    (QUIETEST + damage * 0.09).min(LOUDEST)
}

fn place(at: Vec2, dir: f32, wide: f32, size: f32) -> (f32, f32) {
    let middle = at.x + dir * (wide * 0.5 + size * 0.7);
    let (edge, top, bottom) = SAFE;
    let room = wide * 0.5 + edge;
    (
        middle.clamp(room, (VW - room).max(room)),
        at.y.clamp(top, bottom),
    )
}

fn write(ui: &Ui, word: &Word, at: Vec2) {
    let seen = ((LIFE - word.age) / FADE).clamp(0.0, 1.0);
    let wide = ui.measure(word.text, word.size, true) * 1.04;
    let (x, y) = place(at, word.dir, wide, word.size);
    let y = y - DRIFT * crate::comic::ease_out(word.age / LIFE);
    let opened = crate::comic::spring_in(word.age / 0.16);
    let reach = (
        (wide * 0.62 + word.size * 0.35) * opened,
        word.size * 1.02 * opened,
    );
    burst::splash(
        ui,
        (x, y - word.size * 0.34),
        reach,
        with_a(word.fill, SPLASH * seen),
    );
    let letters = lettering::Sfx {
        text: word.text,
        x: x - wide * 0.5,
        y: y - SLOPE * wide * 0.5,
        size: word.size,
        slope: SLOPE,
        fill: with_a(word.fill, 0.95 * seen),
        edge: with_a(INK, 0.9 * seen),
    };
    let since = if crate::tweaks::current().reduce_motion {
        LIFE
    } else {
        word.age
    };
    lettering::sfx(ui, &letters, since * PACE);
}

impl Vfx {
    pub(crate) fn draw_comic(&self, tp: &impl Fn(f32, f32) -> Vec2, ui: &Ui) {
        for word in &self.comic.words {
            write(ui, word, ui.to_virtual(tp(word.at.0, word.at.1)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_stays_on_screen_and_below_the_life_bars() {
        for at in [vec2(-300.0, -80.0), vec2(1600.0, 900.0), vec2(640.0, 300.0)] {
            for dir in [-1.0, 1.0] {
                let (x, y) = place(at, dir, 220.0, LOUDEST);
                assert!(x - 110.0 >= 0.0 && x + 110.0 <= VW);
                assert!((SAFE.1..=SAFE.2).contains(&y));
            }
        }
    }

    #[test]
    fn a_stronger_hit_is_written_larger_up_to_a_limit() {
        assert!(size_for(90.0) < size_for(180.0));
        assert_eq!(size_for(5000.0), LOUDEST);
    }
}
