use super::sprite::draw_sprite;
use super::{ActiveEgg, EggSprite, EggStyle};
use crate::comic::{panel::Panel, INK};
use crate::gfx::*;
use crate::hud::Heads;
use crate::ui::{Align, Ui, VH, VW};

const SLANT: f32 = 16.0;

pub(crate) fn render_all(ui: &Ui, eggs: &[ActiveEgg], ribbon_top: f32, heads: Option<Heads>) {
    let mut slot = 0;
    for egg in eggs {
        match egg.style {
            EggStyle::CornerPop => draw_corner_pop(ui, egg),
            EggStyle::SpeechBubble => match &heads {
                Some(heads) => crate::hud::speech(
                    ui,
                    &egg.title,
                    egg.side,
                    heads,
                    shade(egg.color),
                    (egg.t, egg.dur - egg.t),
                ),
                None => draw_speech_bubble(ui, egg),
            },
            EggStyle::FloorRoll | EggStyle::Flyby | EggStyle::TopRibbon => {
                match egg.style {
                    EggStyle::FloorRoll => draw_floor_roll(ui, egg),
                    EggStyle::Flyby => draw_flyby(ui, egg),
                    _ => {}
                }
                draw_top_ribbon(ui, egg, ribbon_top, slot, heads.is_some());
                slot += 1;
            }
        }
    }
}

fn shade([r, g, b]: [f32; 3]) -> Color {
    Color::new(r * 0.62, g * 0.62, b * 0.62, 1.0)
}

fn envelope(t: f32, dur: f32) -> f32 {
    let fade_in = (t / 0.18).clamp(0.0, 1.0);
    let fade_out = ((dur - t) / 0.28).clamp(0.0, 1.0);
    fade_in * fade_out
}

fn ease_out_back(u: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    let x = u.clamp(0.0, 1.0) - 1.0;
    1.0 + c3 * x * x * x + c1 * x * x
}

fn draw_corner_pop(ui: &Ui, egg: &ActiveEgg) {
    let enter = ease_out_back((egg.t / 0.26).clamp(0.0, 1.0));
    let exit = ((egg.dur - egg.t) / 0.22).clamp(0.0, 1.0);
    let slide = (1.0 - enter) * 180.0 + (1.0 - exit) * 200.0;
    let bx = VW - 118.0 + slide;
    let by = VH - 92.0 + (egg.t * 14.0).sin().abs() * -6.0;
    let alpha = exit;

    let col = Color::new(egg.color[0], egg.color[1], egg.color[2], alpha);
    let tw = ui
        .measure(&egg.title, 26.0, true)
        .max(ui.measure(&egg.sub, 14.0, false));
    let bw = (tw + 38.0).max(200.0);
    let px = (bx - bw - 56.0).max(40.0);
    let py = by - 58.0;

    ui.rect(px, py, bw, 62.0, Color::new(0.08, 0.05, 0.14, 0.92 * alpha));
    ui.rect_lines(px, py, bw, 62.0, 3.0, col);
    ui.text_bold(
        &egg.title,
        px + bw * 0.5,
        py + 31.0,
        26.0,
        Color::new(1.0, 0.96, 0.72, alpha),
        Color::new(0.06, 0.03, 0.1, alpha),
        Align::Center,
    );
    if !egg.sub.is_empty() {
        ui.text(
            &egg.sub,
            px + bw * 0.5,
            py + 52.0,
            14.0,
            Color::new(0.95, 0.95, 1.0, 0.92 * alpha),
            Align::Center,
            false,
        );
    }

    draw_sprite(
        egg.sprite,
        ui.x(bx),
        ui.y(by),
        144.0 * ui.s,
        egg.t,
        alpha,
        egg.flip,
        0.0,
    );
}

fn draw_floor_roll(ui: &Ui, egg: &ActiveEgg) {
    let p = (egg.t / egg.dur).clamp(0.0, 1.0);
    let alpha = envelope(egg.t, egg.dur);
    let vx = if egg.flip {
        VW + 60.0 - p * (VW + 120.0)
    } else {
        -60.0 + p * (VW + 120.0)
    };
    let is_roller = egg.sprite == EggSprite::Tumbleweed;
    let bounce = (p * std::f32::consts::PI * if is_roller { 9.0 } else { 12.0 })
        .sin()
        .abs();
    let vy = VH - 88.0 - bounce * if is_roller { 26.0 } else { 8.0 };
    let rot = if is_roller {
        p * 14.0 * if egg.flip { -1.0 } else { 1.0 }
    } else {
        0.0
    };

    draw_sprite(
        egg.sprite,
        ui.x(vx),
        ui.y(vy),
        84.0 * ui.s,
        egg.t,
        alpha,
        egg.flip,
        rot,
    );
}

fn draw_flyby(ui: &Ui, egg: &ActiveEgg) {
    let p = (egg.t / egg.dur).clamp(0.0, 1.0);
    let alpha = envelope(egg.t, egg.dur);
    let vx = if egg.flip {
        VW + 80.0 - p * (VW + 160.0)
    } else {
        -80.0 + p * (VW + 160.0)
    };
    let vy = 210.0 + (p * std::f32::consts::PI * 4.0).sin() * 24.0;

    draw_sprite(
        egg.sprite,
        ui.x(vx),
        ui.y(vy),
        82.0 * ui.s,
        egg.t,
        alpha,
        egg.flip,
        0.0,
    );
}

fn draw_top_ribbon(ui: &Ui, egg: &ActiveEgg, top: f32, slot: usize, comic: bool) {
    let alpha = envelope(egg.t, egg.dur);
    let slide = (1.0 - ease_out_back((egg.t / 0.24).clamp(0.0, 1.0))) * -48.0;
    let tw = ui
        .measure(&egg.title, 20.0, true)
        .max(ui.measure(&egg.sub, 13.0, false));
    let has_icon = egg.sprite != EggSprite::None;
    let w = (tw + if has_icon { 92.0 } else { 44.0 }).max(240.0);
    let h = 50.0;
    let x = VW * 0.5 - w * 0.5;
    let y = top + slot as f32 * 58.0 + slide;
    let accent = Color::new(egg.color[0], egg.color[1], egg.color[2], alpha);

    if comic {
        Panel::strip(ui, (VW * 0.5, y), (w * 0.5 + SLANT, h), accent);
    } else {
        let plate = |left: f32, right: f32, color: Color| {
            ui.quad(
                [
                    vec2(left + SLANT, y),
                    vec2(right, y),
                    vec2(right - SLANT, y + h),
                    vec2(left, y + h),
                ],
                color,
            )
        };
        plate(
            x - SLANT,
            x + w + SLANT,
            Color::new(0.03, 0.03, 0.08, 0.82 * alpha),
        );
        plate(
            x - SLANT,
            x + w + SLANT,
            Color {
                a: 0.14 * alpha,
                ..accent
            },
        );
        plate(x - SLANT, x + 8.0, accent);
    }

    let text_cx = x + w * 0.5 + if has_icon { 16.0 } else { 0.0 };
    if has_icon {
        draw_sprite(
            egg.sprite,
            ui.x(x + 32.0),
            ui.y(y + h * 0.5),
            40.0 * ui.s,
            egg.t,
            alpha,
            false,
            0.0,
        );
    }
    if comic {
        ui.text(
            &egg.title,
            text_cx,
            y + 24.0,
            20.0,
            Color { a: alpha, ..INK },
            Align::Center,
            true,
        );
    } else {
        ui.text_bold(
            &egg.title,
            text_cx,
            y + 24.0,
            20.0,
            Color::new(1.0, 0.96, 0.84, alpha),
            Color::new(0.05, 0.03, 0.1, alpha),
            Align::Center,
        );
    }
    if !egg.sub.is_empty() {
        let color = if comic {
            INK
        } else {
            Color::new(0.86, 0.9, 0.98, 1.0)
        };
        ui.text(
            &egg.sub,
            text_cx,
            y + 42.0,
            13.0,
            Color {
                a: 0.9 * alpha,
                ..color
            },
            Align::Center,
            false,
        );
    }
}

const SPEECH_EDGE: f32 = 190.0;
const SPEECH_W: f32 = 320.0;
const SPEECH_ROW: f32 = 20.0;
const SPEECH_ROWS: usize = 3;

fn draw_speech_bubble(ui: &Ui, egg: &ActiveEgg) {
    let alpha = envelope(egg.t, egg.dur);
    let pop = ease_out_back((egg.t / 0.22).clamp(0.0, 1.0));
    let mut rows =
        crate::profile::wrap(&egg.title, SPEECH_W - 36.0, |s| ui.measure(s, 18.0, false));
    rows.truncate(SPEECH_ROWS);
    let tw = rows
        .iter()
        .map(|row| ui.measure(row, 18.0, false))
        .fold(ui.measure(&egg.speaker, 14.0, true), f32::max);
    let w = (tw + 36.0).clamp(220.0, SPEECH_W);
    let h = 38.0 + rows.len() as f32 * SPEECH_ROW;
    let x = if egg.side == 0 {
        SPEECH_EDGE
    } else {
        VW - w - SPEECH_EDGE
    };
    let y = 174.0 + (1.0 - pop) * -28.0;
    let accent = Color::new(egg.color[0], egg.color[1], egg.color[2], alpha);

    ui.rect(x, y, w, h, Color::new(0.07, 0.06, 0.14, 0.9 * alpha));
    ui.rect(x, y, w, 4.0, accent);
    ui.rect_lines(x, y, w, h, 2.0, Color::new(1.0, 1.0, 1.0, 0.32 * alpha));

    let align = if egg.side == 0 {
        Align::Left
    } else {
        Align::Right
    };
    let tx = if egg.side == 0 {
        x + 16.0
    } else {
        x + w - 16.0
    };
    if !egg.speaker.is_empty() {
        ui.text_bold(
            &egg.speaker,
            tx,
            y + 22.0,
            14.0,
            accent,
            Color::new(0.05, 0.03, 0.1, alpha),
            align,
        );
    }
    for (n, row) in rows.iter().enumerate() {
        ui.text(
            row,
            tx,
            y + 45.0 + n as f32 * SPEECH_ROW,
            18.0,
            Color::new(0.98, 0.98, 1.0, alpha),
            align,
            false,
        );
    }
}
