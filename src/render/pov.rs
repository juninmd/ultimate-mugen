use super::{Gfx, MatchRenderer};
use crate::gfx::{draw_line, vec2, Color, DrawTextureParams};
use ume_engine::matchs::Match;

/// Camera adjustment for the cosmetic POV illusion.
/// Biases focus toward the local fighter and zooms in when fighters are close.
pub(super) fn camera(m: &Match, human: &[u32], zoom: f32, focus: (f32, f32)) -> (f32, (f32, f32)) {
    let (me, other) = pick_sides(m, human);
    let dist = (other.0 - me.0).abs().max(1.0);
    let close = (1.0 - (dist / 420.0)).clamp(0.0, 1.0);
    let z = (zoom * (1.10 + close * 0.18)).clamp(1.0, 2.8);
    let behind = (me.1 * 55.0).clamp(-55.0, 55.0);
    let fx = me.0 + behind + (other.0 - me.0) * 0.18;
    let fy = focus.1 * 0.55 + (me.2 - 30.0) * 0.45;
    (z, (fx, fy))
}

fn pick_sides(m: &Match, human: &[u32]) -> ((f32, f32, f32), (f32, f32, f32)) {
    let mut me = None;
    for &id in human {
        if let Some(f) = m
            .fighters
            .iter()
            .find(|f| !f.is_helper && f.id == id && f.alive)
        {
            me = Some((f.pos.x, f.facing, f.pos.y));
            break;
        }
    }
    let me = me.unwrap_or_else(|| {
        m.fighters
            .iter()
            .find(|f| !f.is_helper && f.side == 0)
            .map(|f| (f.pos.x, f.facing, f.pos.y))
            .unwrap_or((0.0, 1.0, 0.0))
    });
    let other = m
        .fighters
        .iter()
        .filter(|f| !f.is_helper)
        .filter(|f| (f.pos.x - me.0).abs() > 1.0 || (f.facing - me.1).abs() > 0.1)
        .max_by(|a, b| {
            let sa = (a.pos.x - me.0) * me.1;
            let sb = (b.pos.x - me.0) * me.1;
            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|f| (f.pos.x, f.facing, f.pos.y))
        .unwrap_or((me.0 + me.1 * 120.0, -me.1, 0.0));
    (me, other)
}

/// Draws a perspective floor grid overlay to sell the 2.5D depth illusion.
pub(super) fn draw_floor(g: &Gfx, m: &Match, shx: f32, shy: f32) {
    let s = g.view_scale;
    let floor_y = MatchRenderer::sy(m, 0.0) + shy;
    let top_y = floor_y - 10.0;
    let bottom_y = floor_y + 140.0;
    let cx = g.ox + (m.view_w / 2.0 + (0.0 - m.camera.x) * 0.15 + shx) * s;
    let vanish_y = g.oy + (top_y - 40.0) * s;
    let left = g.ox - 80.0 * s;
    let right = g.ox + (m.view_w + 80.0) * s;
    let line = Color::new(0.75, 0.90, 1.0, 0.10);
    let line2 = Color::new(0.55, 0.80, 1.0, 0.07);
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let bx = left + (right - left) * t;
        draw_line(
            bx,
            g.oy + bottom_y * s,
            cx + (bx - cx) * 0.18,
            vanish_y,
            1.5,
            line,
        );
    }
    for i in 0..8 {
        let t = i as f32 / 7.0;
        let p = t * t;
        let y = g.oy + (top_y + (bottom_y - top_y) * p) * s;
        let spread = 0.18 + p * 0.82;
        let lx = cx + (left - cx) * spread;
        let rx = cx + (right - cx) * spread;
        draw_line(lx, y, rx, y, 1.0, if i % 2 == 0 { line } else { line2 });
    }
}

/// Draws the local player's limbs at screen edges during attacks (POV illusion).
pub(super) fn draw_limbs(g: &mut Gfx, m: &Match, human: &[u32]) {
    let Some(fid) = human.first().copied() else {
        return;
    };
    let Some(f) = m.fighters.iter().find(|f| !f.is_helper && f.id == fid) else {
        return;
    };
    if !f.alive {
        return;
    }
    if !(f.hitdef_active || f.move_contact > 0) {
        return;
    }
    let Some(fr) = f.sprite_frame() else { return };
    let fr = &*fr;
    let Some(tex) = g.sprite_tex(f.sprite_def(), (fr.group, fr.index), &f.remap) else {
        return;
    };
    let s = g.view_scale;
    let vw = m.view_w * s;
    let vh = m.view_h * s;
    let (ox, oy) = (g.ox, g.oy);
    let facing_right = f.facing >= 0.0;
    let anchor_x = if facing_right {
        ox - vw * 0.08
    } else {
        ox + vw * 0.62
    };
    let anchor_y = oy + vh * 0.52;
    let w = 220.0 * s;
    let h = 260.0 * s;
    let c = Color::new(1.0, 1.0, 1.0, 0.26);
    let params = DrawTextureParams {
        dest_size: Some(vec2(w, h)),
        flip_x: !facing_right,
        ..Default::default()
    };
    tex.draw(anchor_x, anchor_y, c, params.clone());
    let c2 = Color::new(0.9, 0.95, 1.0, 0.10);
    let params2 = DrawTextureParams {
        dest_size: Some(vec2(w * 1.05, h * 1.05)),
        flip_x: !facing_right,
        ..Default::default()
    };
    tex.draw(anchor_x - 8.0 * s, anchor_y - 5.0 * s, c2, params2);
}
