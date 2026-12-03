use super::{App, Screen};
use crate::gfx::*;
use std::cell::Cell;
use std::mem::{discriminant, Discriminant};

const FADE_SECONDS: f32 = 0.22;
const START_ALPHA: f32 = 0.85;

thread_local! {
    static STATE: Cell<(Option<Discriminant<Screen>>, f32)> = const { Cell::new((None, FADE_SECONDS)) };
}

fn is_fight_flow(s: &Screen) -> bool {
    matches!(s, Screen::Fight | Screen::Vs { .. })
}

fn fades(prev: &Screen, next: &Screen) -> bool {
    !is_fight_flow(next) && !matches!(prev, Screen::Fight)
}

fn alpha_at(t: f32) -> f32 {
    let k = (1.0 - t / FADE_SECONDS).clamp(0.0, 1.0);
    START_ALPHA * k * k
}

impl App {
    pub(super) fn screen_fade_tick(&mut self, dt: f32) {
        let now = discriminant(&self.screen);
        let (prev, mut t) = STATE.with(Cell::get);
        if prev != Some(now) {
            t = if self.settings.impact > 0 && prev.is_some() && !is_fight_flow(&self.screen) { 0.0 } else { FADE_SECONDS };
        } else {
            t += dt;
        }
        STATE.with(|s| s.set((Some(now), t)));
        let a = alpha_at(t);
        if a > 0.004 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, a));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_is_dark_at_the_cut_and_gone_when_done() {
        assert!(alpha_at(0.0) > 0.8);
        assert_eq!(alpha_at(FADE_SECONDS), 0.0);
        assert!(alpha_at(0.05) > alpha_at(0.1));
    }

    #[test]
    fn fight_flow_keeps_its_own_pacing() {
        assert!(!fades(&Screen::Title, &Screen::Fight));
        assert!(!fades(&Screen::Fight, &Screen::Title));
        assert!(fades(&Screen::Title, &Screen::Select { cur: [0; 2], picking: 0, picked: [None; 2] }));
    }
}
