use super::team_marker::{ring, shown, team_color};
use super::{Gfx, MatchRenderer};
use crate::gfx::*;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const HERO_RADIUS: f32 = 24.0;
const FOE_RADIUS: f32 = 21.0;
const IN_REACH: Color = Color::new(1.0, 0.5, 0.1, 0.95);

pub(super) fn draw(g: &Gfx, m: &Match, human: &[u32], shx: f32, shy: f32) {
    if !m.lanes.active || m.lanes.gate || m.round_state != 2 {
        return;
    }
    let Some(hero) = m
        .fighters
        .iter()
        .position(|f| human.contains(&f.id) && shown(m, f))
    else {
        return;
    };
    let s = g.view_scale;
    let at = |f: &Fighter| {
        (
            g.ox + (MatchRenderer::sx(m, f.pos.x) + shx) * s,
            g.oy + (MatchRenderer::sy(m, f.lane) + shy) * s,
        )
    };
    if m.roots().count() <= 2 {
        let (x, y) = at(&m.fighters[hero]);
        draw_mesh(&ring(x, y, HERO_RADIUS * s, team_color(0, 0.7)));
    }
    for (i, foe) in m.fighters.iter().enumerate() {
        let standing = !foe.is_helper && foe.side == 1 && foe.alive && !foe.destroyed;
        if !standing {
            continue;
        }
        let (x, y) = at(foe);
        if m.same_lane(hero, i) {
            draw_mesh(&ring(x, y, FOE_RADIUS * foe.lscl.max(0.5) * s, IN_REACH));
        }
        if !m.lanes.show_foe_hud && foe.life < foe.life_max - 0.5 {
            let ratio = (foe.life / foe.life_max.max(1.0)).clamp(0.0, 1.0);
            let (bw, bh) = (24.0 * s, 2.8 * s);
            let (bx, by) = (x - bw * 0.5, y + 6.0 * s);
            draw_rectangle(
                bx - s * 0.6,
                by - s * 0.6,
                bw + s * 1.2,
                bh + s * 1.2,
                Color::new(0.03, 0.02, 0.05, 0.9),
            );
            draw_rectangle(bx, by, bw, bh, Color::new(0.2, 0.05, 0.05, 0.9));
            let fill = if ratio < 0.3 {
                Color::new(1.0, 0.32, 0.32, 0.95)
            } else {
                Color::new(1.0, 0.62, 0.12, 0.95)
            };
            draw_rectangle(bx, by, bw * ratio, bh, fill);
        }
    }
}
