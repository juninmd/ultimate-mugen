use super::direction::{Effect, Role, Shot, View};
use super::impact::HIT_AT;
use crate::app::App;
use crate::gfx::*;
use crate::poly;
use crate::ui::{VH, VW};
use std::f32::consts::TAU;

const GOLD: Color = Color::new(1.0, 0.85, 0.35, 1.0);
const CYAN: Color = Color::new(0.1, 0.92, 1.0, 1.0);

pub(super) fn project(view: &View, x: f32, y: f32) -> (f32, f32) {
    (
        (x - view.x) * view.zoom + VW / 2.0,
        (y - view.y) * view.zoom + VH / 2.0,
    )
}

pub(super) fn cue(effect: Effect) -> Option<&'static str> {
    match effect {
        Effect::Clash | Effect::Strike => Some("hitheavy"),
        Effect::Awaken => Some("super"),
        Effect::Shards => Some("ko"),
        Effect::Calm | Effect::Rush | Effect::Dawn => None,
    }
}

pub(super) fn tremor(effect: Effect, t: f32) -> (f32, f32) {
    let force = match effect {
        Effect::Awaken => 9.0 * (1.0 - t / 3.4).max(0.0),
        Effect::Strike if t >= HIT_AT => 13.0 * (1.0 - (t - HIT_AT) / 0.7).max(0.0),
        Effect::Clash => 3.0,
        _ => 0.0,
    };
    ((t * 47.0).sin() * force, (t * 61.0 + 1.3).sin() * force)
}

fn faded(color: Color, a: f32) -> Color {
    Color::new(color.r, color.g, color.b, a)
}

fn hue(shot: &Shot) -> Color {
    let plate = shot.becomes.unwrap_or(shot.plate);
    if plate.contains("void") || plate.contains("storm") {
        CYAN
    } else {
        GOLD
    }
}

fn streak(app: &App, a: Vec2, b: Vec2, width: f32, color: Color) {
    let d = b - a;
    let len = (d.x * d.x + d.y * d.y).sqrt().max(0.001);
    let side = vec2(-d.y, d.x) * (width * 0.5 * app.ui.s / len);
    app.ui.quad([a + side, b + side, b - side, a - side], color);
}

fn screen(app: &App, x: f32, y: f32) -> Vec2 {
    vec2(app.ui.x(x), app.ui.y(y))
}

pub(super) fn behind(app: &App, shot: &Shot, view: &View, t: f32) {
    match shot.effect {
        Effect::Rush | Effect::Clash => rush_lines(app, t, faded(hue(shot), 0.22)),
        Effect::Strike if t < HIT_AT + 0.5 => rush_lines(app, t, faded(GOLD, 0.3)),
        Effect::Awaken => shockwaves(app, shot, view, t),
        Effect::Dawn => sun_shafts(app, t),
        _ => {}
    }
}

pub(super) fn in_front(app: &App, shot: &Shot, view: &View, t: f32) {
    let middle = |role: Role| {
        shot.cast
            .iter()
            .find(|a| a.role == role)
            .map(|a| project(view, a.at.x, a.at.y - a.at.h * 0.5))
    };
    match (
        shot.effect,
        middle(Role::Hero),
        middle(Role::Boss).or(middle(Role::Shade)),
    ) {
        (Effect::Clash, Some(a), Some(b)) => {
            spark(app, (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, t, hue(shot))
        }
        (Effect::Strike, Some(a), Some(b)) if t >= HIT_AT => {
            burst(app, (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, t - HIT_AT)
        }
        (Effect::Shards, _, Some(b)) => shards(app, b.0, b.1, t),
        _ => {}
    }
    if shot.effect == Effect::Awaken {
        app.ui.motes(60, 0.8);
    }
}

fn rush_lines(app: &App, t: f32, color: Color) {
    for i in 0..14 {
        let f = i as f32;
        let y = 70.0 + (f * 97.0) % 600.0;
        let x = VW + 260.0 - (t * (1500.0 + f * 60.0) + f * 173.0) % (VW + 520.0);
        streak(
            app,
            screen(app, x, y),
            screen(app, x + 240.0, y),
            2.5,
            color,
        );
    }
}

fn spark(app: &App, x: f32, y: f32, t: f32, color: Color) {
    let beat = (t * 14.0).sin().abs();
    let (s, at) = (app.ui.s, screen(app, x, y));
    poly::ring(at, (45.0 + beat * 60.0) * s, 3.5 * s, faded(color, 0.8));
    poly::circle(at, (12.0 + beat * 16.0) * s, Color::new(1.0, 1.0, 1.0, 0.7));
    for i in 0..8 {
        let angle = i as f32 * TAU / 8.0 + (t * 5.0).floor();
        let ray = vec2(angle.cos(), angle.sin()) * s;
        streak(
            app,
            at + ray * (20.0 + beat * 30.0),
            at + ray * (70.0 + beat * 90.0),
            2.5,
            faded(color, 0.8),
        );
    }
}

fn burst(app: &App, x: f32, y: f32, t: f32) {
    let k = (t / 1.1).min(1.0);
    if k >= 1.0 {
        return;
    }
    let (s, at) = (app.ui.s, screen(app, x, y));
    poly::circle(at, (40.0 + k * 130.0) * s, faded(GOLD, 0.45 * (1.0 - k)));
    for ring in 0..3 {
        poly::ring(
            at,
            (60.0 + k * (260.0 + ring as f32 * 160.0)) * s,
            (9.0 - ring as f32 * 2.0) * (1.0 - k) * s,
            faded(GOLD, 0.9 * (1.0 - k)),
        );
    }
    for i in 0..16 {
        let ray = vec2((i as f32 * TAU / 16.0).cos(), (i as f32 * TAU / 16.0).sin()) * s;
        streak(
            app,
            at + ray * (60.0 + k * 180.0),
            at + ray * (120.0 + k * 420.0),
            4.0 * (1.0 - k),
            faded(GOLD, 0.8 * (1.0 - k)),
        );
    }
}

fn shockwaves(app: &App, shot: &Shot, view: &View, t: f32) {
    let (x, y) = shot.cast.first().map_or(project(view, 640.0, 210.0), |a| {
        project(view, a.at.x, a.at.y - a.at.h * 0.5)
    });
    let (s, at, color) = (app.ui.s, screen(app, x, y), hue(shot));
    for wave in 0..3 {
        let k = (t * 0.55 + wave as f32 / 3.0).fract();
        poly::ring(
            at,
            (90.0 + k * 620.0) * s,
            (6.0 * (1.0 - k) + 0.5) * s,
            faded(color, 0.5 * (1.0 - k)),
        );
    }
}

fn shards(app: &App, x: f32, y: f32, t: f32) {
    let spread = (t / 2.4).min(1.0);
    for i in 0..14 {
        let f = i as f32;
        let angle = f * 2.399;
        let reach = (30.0 + (f * 37.0) % 150.0) * spread;
        let at = screen(
            app,
            x + angle.cos() * reach * 1.5,
            y - 40.0 + angle.sin() * reach - 60.0 * spread,
        );
        let turn = t * 2.2 + f;
        let blade = vec2(turn.cos(), turn.sin()) * (8.0 + f % 4.0 * 3.0) * app.ui.s;
        streak(
            app,
            at - blade,
            at + blade,
            4.0,
            faded(CYAN, 0.75 * (1.0 - spread * 0.4)),
        );
    }
}

fn sun_shafts(app: &App, t: f32) {
    for i in 0..5 {
        let f = i as f32;
        let x = 180.0 + f * 230.0 + (t * 0.25 + f).sin() * 26.0;
        let a = 0.05 + 0.03 * (t * 0.7 + f * 1.9).sin();
        let shaft = [
            screen(app, x, 0.0),
            screen(app, x + 90.0, 0.0),
            screen(app, x - 60.0, VH),
            screen(app, x - 260.0, VH),
        ];
        poly::grad_v(&shaft, faded(GOLD, a.max(0.0) * 1.6), faded(GOLD, 0.0));
    }
}
