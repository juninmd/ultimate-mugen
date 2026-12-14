use super::*;
use std::cell::Cell;

const IDLE_SECONDS: f32 = 25.0;
const DEMO_SECONDS: f32 = 50.0;
const ANY: u32 =
    nav::UP | nav::DOWN | nav::LEFT | nav::RIGHT | nav::OK | nav::BACK | nav::START | nav::AUX;

#[derive(Clone, Copy)]
struct Demo {
    mode: Mode,
    sel: (usize, usize, usize),
    age: f32,
}

thread_local! {
    static IDLE: Cell<f32> = const { Cell::new(0.0) };
    static DEMO: Cell<Option<Demo>> = const { Cell::new(None) };
}

fn pick(seed: u64, len: usize, avoid: Option<usize>) -> usize {
    let mut k = (seed.wrapping_mul(6_364_136_223_846_793_005) >> 33) as usize % len.max(1);
    if Some(k) == avoid && len > 1 {
        k = (k + 1) % len;
    }
    k
}

fn idle_expired(idle: f32, dt: f32, touched: bool, limit: f32) -> (f32, bool) {
    let idle = if touched { 0.0 } else { idle + dt };
    (if idle >= limit { 0.0 } else { idle }, idle >= limit)
}

fn idle_limit() -> Option<f32> {
    static LIMIT: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| {
        #[cfg(target_arch = "wasm32")]
        let params = crate::query_params();
        #[cfg(not(target_arch = "wasm32"))]
        let params: Vec<(String, String)> = Vec::new();
        if let Some((_, v)) = params.iter().find(|(k, _)| k == "attract") {
            return v.parse::<f32>().ok().filter(|s| *s > 0.0);
        }
        let automated = crate::smoke::requested()
            || params.iter().any(|(k, _)| k.starts_with("e2e"))
            || std::env::args().any(|a| a.starts_with("--shots") || a.starts_with("--qa"));
        (!automated).then_some(IDLE_SECONDS)
    })
}

impl App {
    fn attract_touched(&self) -> bool {
        self.c.pressed(ANY)
            || is_mouse_button_pressed(MouseButton::Left)
            || !touches().is_empty()
            || get_last_key_pressed().is_some()
    }

    pub(super) fn attract_idle(&mut self) -> bool {
        let Some(limit) = idle_limit() else {
            return false;
        };
        let touched = self.attract_touched();
        let (idle, start) = idle_expired(IDLE.with(Cell::get), get_frame_time(), touched, limit);
        IDLE.with(|c| c.set(idle));
        if !start {
            return false;
        }
        let pool: Vec<usize> = self
            .playable()
            .into_iter()
            .filter(|&i| !self.reg.chars[i].mugen)
            .collect();
        let stages: Vec<usize> = (0..self.reg.stages.len())
            .filter(|&i| !self.reg.stages[i].mugen)
            .collect();
        if pool.len() < 2 || stages.is_empty() {
            return false;
        }
        let seed = (get_time() * 1000.0) as u64;
        let a = pick(seed, pool.len(), None);
        let b = pick(seed ^ 0x9e37, pool.len(), Some(a));
        DEMO.with(|d| {
            d.set(Some(Demo {
                mode: self.mode,
                sel: self.sel,
                age: 0.0,
            }))
        });
        self.set_mode(Mode::Watch);
        self.sel = (
            pool[a],
            pool[b],
            stages[pick(seed ^ 0x51ed, stages.len(), None)],
        );
        self.go(Screen::Vs { t: 0.0, step: 0 });
        true
    }

    pub(super) fn attract_running(&mut self) -> bool {
        let Some(mut demo) = DEMO.with(Cell::get) else {
            return false;
        };
        demo.age += get_frame_time();
        DEMO.with(|d| d.set(Some(demo)));
        let over = self.session.as_ref().is_some_and(|s| s.over.is_some());
        if !(over || demo.age > DEMO_SECONDS || self.attract_touched()) {
            return false;
        }
        DEMO.with(|d| d.set(None));
        IDLE.with(|c| c.set(0.0));
        self.audio.stop_music();
        self.session = None;
        self.set_mode(demo.mode);
        self.sel = demo.sel;
        self.go(Screen::Title);
        true
    }

    pub(super) fn attract_banner(&self) {
        if DEMO.with(Cell::get).is_none()
            || !matches!(self.screen, Screen::Fight | Screen::Vs { .. })
        {
            return;
        }
        let ui = &self.ui;
        let blink = 0.55 + 0.45 * (ui.t * 3.0).sin().abs();
        let top = banner_top(matches!(self.screen, Screen::Vs { .. }));
        ui.quad(
            [
                vec2(VW * 0.5 - 170.0, top),
                vec2(VW * 0.5 + 182.0, top),
                vec2(VW * 0.5 + 170.0, top + 38.0),
                vec2(VW * 0.5 - 182.0, top + 38.0),
            ],
            Color::new(0.02, 0.02, 0.06, 0.78),
        );
        let label = crate::i18n::tr3(
            "DEMO · PRESSIONE START",
            "DEMO · PRESS START",
            "DEMO · PULSA START",
        );
        ui.text(
            label,
            VW * 0.5,
            top + 27.0,
            20.0,
            alpha(crate::tweaks::accent(1.0), blink),
            Align::Center,
            true,
        );
    }
}

fn banner_top(on_vs: bool) -> f32 {
    if on_vs { VH - 44.0 } else { 104.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_starts_only_after_a_quiet_stretch() {
        assert_eq!(idle_expired(10.0, 0.5, false, IDLE_SECONDS), (10.5, false));
        assert_eq!(
            idle_expired(IDLE_SECONDS - 0.1, 0.2, false, IDLE_SECONDS),
            (0.0, true)
        );
        assert_eq!(
            idle_expired(IDLE_SECONDS - 0.1, 0.2, true, IDLE_SECONDS),
            (0.0, false)
        );
    }

    #[test]
    fn vs_banner_sits_in_the_free_bottom_strip() {
        assert!(banner_top(true) > 672.0 && banner_top(true) + 38.0 <= VH);
        assert!(banner_top(false) > 90.0);
    }

    #[test]
    fn rivals_differ_when_the_roster_allows() {
        for seed in 0..64 {
            let a = pick(seed, 5, None);
            assert_ne!(pick(seed, 5, Some(a)), a);
            assert!(a < 5);
        }
        assert_eq!(pick(7, 1, Some(0)), 0);
    }
}
