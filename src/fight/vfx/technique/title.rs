use super::set::{paint, ramp, Set};
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::INK;
use crate::fight::vfx::awakening::pen::{mix, Rgb, WHITE};
use crate::gfx::*;
use crate::ui::Align;

const BAR: f32 = 46.0;
const LARGEST: f32 = 62.0;
const ROOM: f32 = 980.0;

pub(super) fn bars(set: &Set, color: Rgb) {
    let half = set.half_wide() + 40.0;
    let tall = BAR * ramp(set.t, 0.0, 0.16);
    let up = set.ui.oy / set.ui.s + 40.0;
    set.ink(1.0, |pen| {
        for (y0, y1, line) in [(-up, tall, tall), (720.0 - tall, 720.0 + up, 720.0 - tall)] {
            pen.quad(
                [
                    vec2(-half, y0),
                    vec2(half, y0),
                    vec2(half, y1),
                    vec2(-half, y1),
                ],
                [[0.0; 3]; 4],
                [1.0; 4],
            );
            pen.stroke(
                vec2(-half, line),
                vec2(half, line),
                [2.5; 2],
                color,
                [0.9, 0.2],
            );
        }
    });
}

pub(super) fn card(set: &Set, name: &str, owner: &str, color: Rgb, from: f32) {
    let since = set.t - from;
    if since <= 0.0 {
        return;
    }
    let ui = set.ui;
    let size = (LARGEST * ROOM / ui.measure(name, LARGEST, true).max(1.0)).min(LARGEST);
    let wide = ui.measure(name, size, true) * 0.99;
    let x = if set.dir > 0.0 { 56.0 } else { 1224.0 - wide };
    let fill = paint(mix(color, WHITE, 0.72), 1.0);
    let align = if set.dir > 0.0 {
        Align::Left
    } else {
        Align::Right
    };
    let anchor = if set.dir > 0.0 { 58.0 } else { 1222.0 };
    ui.text_bold(
        owner,
        anchor,
        636.0 - size,
        21.0,
        paint(color, ramp(since, 0.0, 0.2)),
        INK,
        align,
    );
    sfx(
        ui,
        &Sfx {
            text: name,
            x,
            y: 648.0,
            size,
            slope: 0.0,
            fill,
            edge: INK,
        },
        if set.calm { 9.0 } else { since * 2.0 },
    );
}

pub(super) fn syllables(set: &Set, parts: &[(&str, f32)], color: Rgb, until: f32) {
    if set.t >= until {
        return;
    }
    let Some((i, (text, from))) = parts
        .iter()
        .enumerate()
        .rev()
        .find(|(_, (_, from))| set.t >= *from)
    else {
        return;
    };
    let size = 74.0 + 16.0 * i as f32;
    let x = MIDDLE_LEFT + i as f32 * 150.0;
    let x = if set.dir > 0.0 {
        x
    } else {
        1280.0 - x - set.ui.measure(text, size, true)
    };
    sfx(
        set.ui,
        &Sfx {
            text,
            x,
            y: 190.0,
            size,
            slope: -0.05,
            fill: paint(mix(color, WHITE, 0.6), 1.0),
            edge: INK,
        },
        (set.t - from) * 3.0,
    );
}

const MIDDLE_LEFT: f32 = 330.0;
