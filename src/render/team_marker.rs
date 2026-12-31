use super::{Gfx, MatchRenderer};
use crate::gfx::*;
use crate::ui::Ui;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const RING_SEGMENTS: usize = 32;
const RING_RADIUS: f32 = 24.0;
const RING_SQUASH: f32 = 0.27;
const RING_PROFILE: [(f32, f32); 5] =
    [(0.0, 0.3), (0.72, 0.3), (0.8, 1.0), (1.0, 1.0), (1.16, 0.0)];

fn team_fight(m: &Match) -> bool {
    m.roots().count() > 2
}

pub(super) fn shown(m: &Match, f: &Fighter) -> bool {
    f.alive
        && !f.destroyed
        && !f.ikemen.standby
        && !f.has_assert(ume_engine::flags::asf::INVISIBLE)
        && !(m.lanes.active && f.side == 1)
}

pub(super) fn team_color(team: usize, a: f32) -> Color {
    let [r, g, b] = crate::hud::team_tint(team);
    Color::new(r, g, b, a)
}

pub(super) fn draw_rings(g: &Gfx, m: &Match, human: &[u32], shx: f32, shy: f32) {
    if !team_fight(m) || m.swarm.is_some() || m.power_arena {
        return;
    }
    let s = g.view_scale;
    let pulse = 0.85 + 0.15 * (m.game_time as f32 * 0.12).sin();
    for f in m.roots().filter(|f| shown(m, f)) {
        let hgt = (-f.pos.y).max(0.0);
        let lift = (1.0 - hgt / 220.0).max(0.4);
        let mine = human.contains(&f.id);
        let alpha = if mine { pulse } else { 0.88 } * lift;
        let r = RING_RADIUS * f.lscl.max(0.5) * (1.0 - hgt / 260.0).max(0.6) * s;
        let cx = g.ox + (MatchRenderer::sx(m, f.pos.x) + shx) * s;
        let cy = g.oy + (MatchRenderer::sy(m, f.lane) + shy) * s;
        draw_mesh(&ring(
            cx,
            cy,
            r * 1.06,
            Color::new(0.02, 0.02, 0.06, alpha * 0.55),
        ));
        draw_mesh(&ring(cx, cy, r, team_color(f.faction, alpha)));
    }
}

pub(super) fn ring(cx: f32, cy: f32, r: f32, c: Color) -> Mesh {
    let mut vertices = Vec::with_capacity(RING_PROFILE.len() * RING_SEGMENTS);
    for (k, a) in RING_PROFILE {
        let col = Color::new(c.r, c.g, c.b, c.a * a);
        for j in 0..RING_SEGMENTS {
            let t = j as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
            vertices.push(Vertex::new(
                cx + t.cos() * r * k,
                cy + t.sin() * r * k * RING_SQUASH,
                0.0,
                0.0,
                0.0,
                col,
            ));
        }
    }
    let mut indices = Vec::with_capacity((RING_PROFILE.len() - 1) * RING_SEGMENTS * 6);
    for band in 0..RING_PROFILE.len() - 1 {
        for j in 0..RING_SEGMENTS {
            let (a, b) = (
                (band * RING_SEGMENTS + j) as u16,
                (band * RING_SEGMENTS + (j + 1) % RING_SEGMENTS) as u16,
            );
            let (c2, d) = (a + RING_SEGMENTS as u16, b + RING_SEGMENTS as u16);
            indices.extend([a, b, c2, b, d, c2]);
        }
    }
    Mesh {
        vertices,
        indices,
        texture: None,
    }
}

pub(super) fn draw_overhead(g: &Gfx, m: &Match, human: &[u32], ui: &Ui, shx: f32, shy: f32) {
    if !team_fight(m) {
        return;
    }
    let s = g.view_scale;
    for f in m.roots().filter(|f| shown(m, f)) {
        let hgt = stand_height(f).unwrap_or(f.def.c("size.height", 60.0) as f32 * f.lscl) + 9.0;
        let cx = g.ox + (MatchRenderer::sx(m, f.pos.x) + shx) * s;
        let cy = g.oy + (MatchRenderer::sy(m, f.pos.y + f.lane - hgt) + shy) * s;
        let slot = human.iter().position(|&h| h == f.id);
        let (w, h) = if slot.is_some() {
            (28.0 * s, 3.4 * s)
        } else {
            (22.0 * s, 2.8 * s)
        };
        let ratio = (f.life / f.life_max).clamp(0.0, 1.0);
        let team = team_color(f.faction, 1.0);
        let edge = s * 0.9;
        if m.boss.is_none_or(|rules| rules.id != f.id) {
            draw_rectangle(
                cx - w / 2.0 - edge,
                cy - edge,
                w + edge * 2.0,
                h + edge * 2.0,
                team,
            );
            draw_rectangle(cx - w / 2.0, cy, w, h, Color::new(0.03, 0.03, 0.08, 0.9));
            draw_rectangle(cx - w / 2.0, cy, w * ratio, h, team);
        }
        let label = slot.map(|k| if k == 0 { "P1" } else { "P2" });
        pointer(
            (cx, cy - edge),
            s,
            m.game_time,
            label,
            team,
            ui,
            Heading::Down,
        );
    }
}

fn stand_height(f: &Fighter) -> Option<f32> {
    let def = f.sprite_def();
    let fr = def.anims.get(&0)?.frames.first()?;
    let spr = def.sprites.get(&(fr.group, fr.index))?;
    let ys = def.c("size.yscale", 1.0) as f32;
    let ky = spr.scale * f.lscl * ys * f.sprite_scale()[1] * fr.yscale;
    let top = spr.axis_y * ky - fr.y * f.lscl * ys;
    (top > 8.0).then_some(top)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Heading {
    Down,
    Up,
}

pub(super) fn pointer(
    (cx, cy): (f32, f32),
    s: f32,
    time: i64,
    label: Option<&str>,
    team: Color,
    ui: &Ui,
    heading: Heading,
) {
    let way = if heading == Heading::Down { 1.0 } else { -1.0 };
    let bob = if label.is_some() {
        (time as f32 * 0.25).sin() * 1.4 * s
    } else {
        0.0
    };
    let a = if label.is_some() { 4.2 * s } else { 3.0 * s };
    let ty = cy + (bob - 1.2 * s - a * 0.4) * way;
    let ink = Color::new(0.02, 0.02, 0.06, 0.9);
    let o = (s * 0.7).max(1.0);
    let (wide, tip) = (ty - (a + o * 0.6) * way, ty + (a * 0.4 + o) * way);
    draw_triangle(
        vec2(cx - a - o, wide),
        vec2(cx + a + o, wide),
        vec2(cx, tip),
        ink,
    );
    draw_triangle(
        vec2(cx - a, ty - a * way),
        vec2(cx + a, ty - a * way),
        vec2(cx, ty + a * 0.4 * way),
        team,
    );
    let Some(label) = label else { return };
    let fs = (7.0 * s).max(10.0) as u16;
    let d = measure_text(label, Some(&ui.display), fs, 1.0);
    let x = cx - d.width / 2.0;
    let y = if heading == Heading::Down {
        ty - a - 1.5 * s
    } else {
        ty + a + 1.5 * s + d.height
    };
    for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o)] {
        draw_text_ex(
            label,
            x + dx,
            y + dy,
            TextParams {
                font: Some(&ui.display),
                font_size: fs,
                color: ink,
                ..Default::default()
            },
        );
    }
    draw_text_ex(
        label,
        x,
        y,
        TextParams {
            font: Some(&ui.display),
            font_size: fs,
            color: team,
            ..Default::default()
        },
    );
}
