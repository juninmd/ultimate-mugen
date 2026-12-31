use super::catalog;
use super::life::scene::{blink, bounce, cell_of, tumble};
use crate::gfx::*;
use crate::poly;
use crate::story::objects_art::{in_front_of_fighters, View};
use crate::story::objects_textures::with_texture;
use std::f32::consts::TAU;
use ume_engine::stage_objects::{Breakable, Course, Danger};

const WARNING: Color = Color::new(1.0, 0.36, 0.12, 1.0);
const HAZARD: Color = Color::new(1.0, 0.86, 0.24, 1.0);
const FUSE: Color = Color::new(1.0, 0.82, 0.25, 1.0);
const NIGHT: Color = Color::new(0.01, 0.01, 0.05, 1.0);
const BAND: f32 = 8.0;
const CHEVRON_GAP: f32 = 46.0;
const GLOW_RADIUS: f32 = 92.0;
const RIM: usize = 40;

fn tinted(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, alpha)
}

pub(crate) fn draw_marks(view: &View) {
    for danger in view
        .m
        .objects
        .dangers
        .iter()
        .filter(|d| d.warn > 0 && !d.quiet)
    {
        let pulse = 0.5 + 0.5 * (danger.warn as f32 * 0.42).sin();
        match danger.course {
            Course::Rolls { speed, .. } => road_mark(view, danger, speed.signum(), pulse),
            Course::Falls => landing_mark(view, danger, pulse),
        }
    }
}

fn road_mark(view: &View, danger: &Danger, way: f32, pulse: f32) {
    let half = view.m.view_w * 0.5 + 12.0;
    let x = view.m.camera.x;
    let corners = [
        (x - half, -BAND),
        (x + half, -BAND),
        (x + half, BAND),
        (x - half, BAND),
    ];
    let band = corners.map(|(x, y)| view.point(x, danger.lane + y));
    poly::solid(&band, tinted(WARNING, 0.3 + 0.22 * pulse));
    for edge in [-BAND, BAND] {
        let line = [
            (x - half, edge - 0.8),
            (x + half, edge - 0.8),
            (x + half, edge + 0.8),
            (x - half, edge + 0.8),
        ];
        poly::solid(
            &line.map(|(x, y)| view.point(x, danger.lane + y)),
            tinted(HAZARD, 0.8),
        );
    }
    let slide = (danger.warned - danger.warn) as f32 * 2.2 % CHEVRON_GAP;
    let count = (half * 2.0 / CHEVRON_GAP) as i32 + 1;
    for k in 0..count {
        let tip = x - way * half + way * (k as f32 * CHEVRON_GAP + slide);
        let arrow = [(0.0, -6.0), (18.0, 0.0), (0.0, 6.0)]
            .map(|(dx, dy)| view.point(tip + way * dx, danger.lane + dy));
        poly::solid(&arrow, tinted(HAZARD, 0.7 + 0.3 * pulse));
    }
}

fn landing_mark(view: &View, danger: &Danger, pulse: f32) {
    let s = view.g.view_scale;
    let p = view.point(danger.x, danger.lane);
    let wide = (danger.half_width + 8.0) * s;
    let near = danger.warning();
    draw_ellipse(
        p.x,
        p.y,
        wide,
        wide * 0.34,
        0.0,
        tinted(WARNING, 0.38 + 0.24 * pulse),
    );
    draw_ellipse(
        p.x,
        p.y,
        wide * near,
        wide * near * 0.34,
        0.0,
        Color::new(0.1, 0.0, 0.02, 0.5),
    );
}

pub(crate) fn draw_dangers(view: &View, front: bool) {
    for danger in view.m.objects.dangers.iter().filter(|d| d.in_sight()) {
        if in_front_of_fighters(view.m, danger.x, danger.lane) != front {
            continue;
        }
        let Some(thing) = catalog().thing(danger.kind) else {
            continue;
        };
        if !view.on_screen(danger.x, thing.size[0] * 0.5) {
            continue;
        }
        view.shadow(danger.x, danger.lane, thing.size[0] * 0.44, 1.0);
        let (flip, turn) = match danger.course {
            Course::Rolls { .. } if thing.spins => (false, danger.x / (thing.size[1] * 0.5)),
            Course::Rolls { speed, .. } => (speed < 0.0, tumble(danger)),
            Course::Falls => (false, 0.0),
        };
        let hop = bounce(danger);
        let feet = view.point(danger.x, danger.lane + danger.lift() - hop);
        let color = Color::new(1.0, 1.0, 1.0, blink(danger));
        let frame = cell_of(danger, thing);
        let s = view.g.view_scale;
        let (w, h) = (thing.size[0] * s, thing.size[1] * s);
        with_texture(&thing.sprite, |texture| {
            let cell = texture.width() / thing.frames.max(1) as f32;
            draw_texture_ex(
                texture,
                feet.x - w * 0.5,
                feet.y - h,
                color,
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    source: Some(Rect::new(cell * frame, 0.0, cell, texture.height())),
                    flip_x: flip,
                    rotation: turn,
                    ..Default::default()
                },
            );
        });
    }
}

pub(crate) fn draw_fuse(view: &View, b: &Breakable) {
    if !b.defusable || b.broken || b.fuse <= 0 {
        return;
    }
    let s = view.g.view_scale;
    let at = view.point(b.x, b.lane - b.height - 14.0);
    let left = (b.fuse as f32 / 720.0).min(1.0);
    let blink = left < 0.35 && (b.fuse / 6) % 2 == 0;
    let (w, h) = (44.0 * s, 5.0 * s);
    draw_rectangle(
        at.x - w * 0.5 - s,
        at.y - s,
        w + 2.0 * s,
        h + 2.0 * s,
        Color::new(0.04, 0.02, 0.06, 0.9),
    );
    draw_rectangle(
        at.x - w * 0.5,
        at.y,
        w * left,
        h,
        if blink {
            WHITE
        } else if left < 0.35 {
            WARNING
        } else {
            FUSE
        },
    );
}

pub(crate) fn darken(view: &View) {
    let dark = view.m.objects.dark;
    if dark < 0.02 {
        return;
    }
    let Some(hero) = view.m.fighters.iter().find(|f| !f.is_helper && f.side == 0) else {
        return;
    };
    let s = view.g.view_scale;
    let center = view.point(hero.pos.x, hero.pos.y + hero.lane - 34.0);
    let (near, far) = (GLOW_RADIUS * s, (screen_width() + screen_height()) * 1.2);
    let mut vertices = Vec::with_capacity(RIM * 3 + 1);
    let mut indices = Vec::with_capacity(RIM * 15);
    vertices.push(Vertex::new(
        center.x,
        center.y,
        0.0,
        0.0,
        0.0,
        tinted(NIGHT, 0.0),
    ));
    for (radius, alpha) in [(near * 0.5, dark * 0.12), (near, dark), (far, dark)] {
        for k in 0..RIM {
            let angle = k as f32 * TAU / RIM as f32;
            let (x, y) = (
                center.x + angle.cos() * radius,
                center.y + angle.sin() * radius * if radius == far { 1.0 } else { 0.86 },
            );
            vertices.push(Vertex::new(x, y, 0.0, 0.0, 0.0, tinted(NIGHT, alpha)));
        }
    }
    for k in 0..RIM {
        let next = (k + 1) % RIM;
        let at = |ring: usize, k: usize| (1 + ring * RIM + k) as u16;
        indices.extend([0, at(0, k), at(0, next)]);
        for ring in 0..2 {
            indices.extend([
                at(ring, k),
                at(ring + 1, k),
                at(ring + 1, next),
                at(ring, k),
                at(ring + 1, next),
                at(ring, next),
            ]);
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}
