use super::{App, Screen};
use crate::gfx::*;
use std::cell::Cell;
use std::mem::{discriminant, Discriminant};

const FADE_SECONDS: f32 = 0.42;
const SHADE: f32 = 0.94;
const SLANT: f32 = 0.27;
const BAND: f32 = 0.035;

thread_local! {
    static STATE: Cell<(Option<Discriminant<Screen>>, f32)> = const { Cell::new((None, FADE_SECONDS)) };
}

fn is_fight_flow(s: &Screen) -> bool {
    matches!(s, Screen::Fight | Screen::Vs { .. })
}

fn fades(prev: &Screen, next: &Screen) -> bool {
    !is_fight_flow(next) && !matches!(prev, Screen::Fight)
}

fn eased(t: f32) -> f32 {
    let p = (t / FADE_SECONDS).clamp(0.0, 1.0);
    if p < 0.5 { 4.0 * p * p * p } else { 1.0 - (-2.0 * p + 2.0).powi(3) * 0.5 }
}

fn lead_at(t: f32, w: f32, h: f32) -> f32 {
    let (slant, band) = (h * SLANT, w * BAND);
    w + slant - (w + 2.0 * slant + band) * eased(t)
}

fn slab(x0: f32, x1: f32, slant: f32, h: f32, color: Color) {
    let (a, b, c, d) = (vec2(x0, 0.0), vec2(x1, 0.0), vec2(x1 - slant, h), vec2(x0 - slant, h));
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

fn draw_wipe(t: f32, w: f32, h: f32) {
    let lead = lead_at(t, w, h);
    let (slant, band) = (h * SLANT, w * BAND);
    if lead + band < 0.0 {
        return;
    }
    slab(-4.0, lead, slant, h, Color::new(0.01, 0.02, 0.05, SHADE));
    slab(lead, lead + band, slant, h, crate::tweaks::accent(0.95));
    slab(lead + band, lead + band + 3.0, slant, h, WHITE);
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
        if t < FADE_SECONDS {
            draw_wipe(t, screen_width(), screen_height());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wipe_covers_the_cut_and_clears_the_screen_when_done() {
        let (w, h) = (1280.0, 720.0);
        assert!(lead_at(0.0, w, h) - h * SLANT >= w);
        assert!(lead_at(FADE_SECONDS, w, h) + w * BAND <= -h * SLANT + 0.01);
        assert!(lead_at(0.1, w, h) > lead_at(0.3, w, h));
    }

    #[test]
    fn fight_flow_keeps_its_own_pacing() {
        assert!(!fades(&Screen::Title, &Screen::Fight));
        assert!(!fades(&Screen::Fight, &Screen::Title));
        assert!(fades(&Screen::Title, &Screen::Select { cur: [0; 2], picking: 0, picked: [None; 2] }));
    }
}
