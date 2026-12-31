use super::*;

#[cfg(test)]
mod seek_tests;
#[cfg(test)]
mod tests;

pub(super) const BAR: (f32, f32, f32, f32) = (180.0, 596.0, 920.0, 112.0);
const TIMELINE: (f32, f32, f32, f32) = (220.0, 610.0, 840.0, 16.0);
const BTN_X: f32 = 220.0;
const BTN_Y: f32 = 656.0;
const BTN_H: f32 = 42.0;
const BTN_GAP: f32 = 8.0;
const BTN_W: [f32; 7] = [140.0, 64.0, 64.0, 64.0, 112.0, 140.0, 208.0];
const ENDED: (f32, f32, f32, f32) = (370.0, 464.0, 540.0, 116.0);
const ENDED_RESTART: (f32, f32, f32, f32) = (480.0, 530.0, 160.0, 40.0);
const ENDED_EXIT: (f32, f32, f32, f32) = (640.0, 530.0, 160.0, 40.0);
const GOLD: &str = "#ffcc33";
const MUTED: &str = "#a49cc0";
const LIGHT: &str = "#f2eeff";
const INK: &str = "#0b0718";
pub(super) const SEEK_TICKS: isize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Control {
    Pause,
    Resume,
    Speed(f32),
    Step,
    Seek(isize),
    Restart,
    Exit,
}

impl Control {
    #[cfg(test)]
    pub(super) fn hit(x: f32, y: f32) -> Option<Control> {
        button_rects().into_iter().find_map(|(control, rect)| {
            let (bx, by, bw, bh) = rect;
            (x >= bx && x <= bx + bw && y >= by && y <= by + bh).then_some(control)
        })
    }
}
mod draw;
mod input;
pub(super) use draw::draw;
pub(super) use input::keys;

#[derive(Clone, Copy, Default)]
pub(super) struct Keys {
    pub(super) back: bool,
    pub(super) restart: bool,
    pub(super) pause: bool,
    pub(super) speed1: bool,
    pub(super) speed2: bool,
    pub(super) speed4: bool,
    pub(super) step: bool,
    pub(super) seek_back: bool,
    pub(super) seek_fwd: bool,
}

pub(super) fn button_rects() -> [(Control, (f32, f32, f32, f32)); 7] {
    let controls = [
        Control::Pause,
        Control::Speed(1.0),
        Control::Speed(2.0),
        Control::Speed(4.0),
        Control::Step,
        Control::Restart,
        Control::Exit,
    ];
    let mut x = BTN_X;
    std::array::from_fn(|i| {
        let w = BTN_W[i];
        let rect = (x, BTN_Y, w, BTN_H);
        x += w + BTN_GAP;
        (controls[i], rect)
    })
}

pub(super) fn timeline_rect() -> (f32, f32, f32, f32) {
    TIMELINE
}

fn ended_buttons() -> [(Control, (f32, f32, f32, f32)); 2] {
    [
        (Control::Restart, ENDED_RESTART),
        (Control::Exit, ENDED_EXIT),
    ]
}

#[cfg(test)]
fn ended_hit(x: f32, y: f32) -> Option<Control> {
    ended_buttons().into_iter().find_map(|(control, rect)| {
        let (bx, by, bw, bh) = rect;
        (x >= bx && x <= bx + bw && y >= by && y <= by + bh).then_some(control)
    })
}

pub(super) fn fraction(tick: usize, total: usize) -> f32 {
    if total == 0 {
        return 0.0;
    }
    (tick as f32 / total as f32).clamp(0.0, 1.0)
}

pub(super) fn tick_at(fraction: f32, total: usize) -> usize {
    if total == 0 || fraction.is_nan() {
        return 0;
    }
    let f = fraction.clamp(0.0, 1.0);
    let scaled = (f * total as f32).round();
    if scaled >= total as f32 {
        total
    } else {
        scaled.max(0.0) as usize
    }
}

pub(super) fn ended(tick: usize, total: usize) -> bool {
    total > 0 && tick >= total
}

pub(super) fn seek_target(tick: usize, delta: isize, total: usize) -> usize {
    tick.saturating_add_signed(delta).min(total)
}

pub(super) fn chained_seek_target(
    tick: usize,
    pending: Option<usize>,
    delta: isize,
    total: usize,
) -> usize {
    seek_target(pending.unwrap_or(tick).min(total), delta, total)
}

fn play_pause(paused: bool) -> Control {
    if paused {
        Control::Resume
    } else {
        Control::Pause
    }
}
