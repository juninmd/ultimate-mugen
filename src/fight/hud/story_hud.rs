use crate::gfx::*;
use crate::i18n::tr3;
use crate::render::Gfx;
use crate::ui::{hex, Ui};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, BASE_W};

const PANEL_HEIGHT: f32 = 21.0;
const TARGET_HEIGHT: f32 = 18.0;
const MARGIN: f32 = 6.0;

pub(super) fn draw_boss_bar(ui: &Ui, g: &Gfx, boss: &Fighter) {
    let s = g.view_scale;
    let x = BASE_W / 2.0 + 24.0;
    let width = BASE_W / 2.0 - 24.0 - MARGIN;
    let y = 5.0;
    let at = |px: f32, py: f32| vec2(g.ox + px * s, g.oy + py * s);
    let rect = |px: f32, py: f32, w: f32, h: f32, c: Color| {
        let p = at(px, py);
        draw_rectangle(p.x, p.y, w * s, h * s, c);
    };
    let label = |t: &str, px: f32, py: f32, size: f32, c: Color, right: bool| {
        let font_size = (size * s).max(9.0) as u16;
        let dim = measure_text(t, Some(&ui.display), font_size, 1.0);
        let p = at(px, py);
        let left = if right { p.x - dim.width } else { p.x };
        draw_text_ex(
            t,
            left + s * 0.5,
            p.y + s * 0.5,
            TextParams {
                font: Some(&ui.display),
                font_size,
                color: Color::new(0.05, 0.0, 0.08, 0.9),
                ..Default::default()
            },
        );
        draw_text_ex(
            t,
            left,
            p.y,
            TextParams {
                font: Some(&ui.display),
                font_size,
                color: c,
                ..Default::default()
            },
        );
    };
    rect(
        x - 2.0,
        y - 2.0,
        width + 4.0,
        PANEL_HEIGHT + 4.0,
        Color::new(0.04, 0.0, 0.06, 0.82),
    );
    rect(x - 2.0, y - 2.0, width + 4.0, 1.2, hex("#ff4d6d"));
    label(
        &tr3("VILÃO DA FASE", "STAGE VILLAIN", "VILLANO DE FASE"),
        x + 3.0,
        y + 7.5,
        6.0,
        hex("#ff9aa9"),
        false,
    );
    label(
        &boss.def.display_name.to_uppercase(),
        x + width - 3.0,
        y + 7.5,
        7.0,
        hex("#ffffff"),
        true,
    );
    let ratio = (boss.life / boss.life_max.max(1.0)).clamp(0.0, 1.0);
    let (bx, by, bw, bh) = (x + 3.0, y + 11.5, width - 6.0, 6.5);
    rect(
        bx - 1.0,
        by - 1.0,
        bw + 2.0,
        bh + 2.0,
        Color::new(0.0, 0.0, 0.0, 0.9),
    );
    rect(bx, by, bw, bh, Color::new(0.22, 0.04, 0.08, 1.0));
    let fill = if ratio < 0.25 {
        hex("#ffb02e")
    } else {
        hex("#ff3d5a")
    };
    rect(bx, by, bw * ratio, bh, fill);
    rect(
        bx,
        by,
        bw * ratio,
        bh * 0.4,
        Color::new(1.0, 1.0, 1.0, 0.28),
    );
    super::life_art::draw_boss_frame(&at, s, bx, by, bw, bh);
}

fn pick_target(m: &Match) -> Option<&Fighter> {
    let hero = m.roots().find(|f| f.side == 0);
    if let Some(tid) = hero.and_then(|h| h.combo_target) {
        if let Some(f) = m
            .roots()
            .find(|f| f.id == tid && f.side == 1 && !f.destroyed)
        {
            return Some(f);
        }
    }
    let hero_idx = m.fighters.iter().position(|f| !f.is_helper && f.side == 0);
    let hero_x = hero.map_or(0.0, |h| h.pos.x);
    m.fighters
        .iter()
        .enumerate()
        .filter(|(_, f)| !f.is_helper && !f.destroyed && f.side == 1 && f.alive)
        .min_by(|(ia, a), (ib, b)| {
            let key = |i: usize, f: &Fighter| {
                let hit = u8::from(f.move_type != 'H');
                let hurt = u8::from(f.life >= f.life_max - 0.5);
                let lane = u8::from(!hero_idx.is_some_and(|h| m.same_lane(h, i)));
                let dx = (f.pos.x - hero_x).abs();
                (hit, hurt, lane, dx.to_bits())
            };
            key(*ia, a).cmp(&key(*ib, b))
        })
        .map(|(_, f)| f)
}

pub(super) fn draw_target_bar(ui: &Ui, g: &Gfx, m: &Match) {
    let remaining = m
        .roots()
        .filter(|f| f.side == 1 && f.alive && !f.destroyed)
        .count();
    let s = g.view_scale;
    let width = BASE_W / 2.0 - 38.0 - MARGIN;
    let x = BASE_W - MARGIN - width;
    let y = 5.0;
    let at = |px: f32, py: f32| vec2(g.ox + px * s, g.oy + py * s);
    let rect = |px: f32, py: f32, w: f32, h: f32, c: Color| {
        let p = at(px, py);
        draw_rectangle(p.x, p.y, w * s, h * s, c);
    };
    let label = |t: &str, px: f32, py: f32, size: f32, c: Color, right: bool| {
        let font_size = (size * s).max(9.0) as u16;
        let dim = measure_text(t, Some(&ui.display), font_size, 1.0);
        let p = at(px, py);
        let left = if right { p.x - dim.width } else { p.x };
        draw_text_ex(
            t,
            left + s * 0.5,
            p.y + s * 0.5,
            TextParams {
                font: Some(&ui.display),
                font_size,
                color: Color::new(0.05, 0.0, 0.08, 0.9),
                ..Default::default()
            },
        );
        draw_text_ex(
            t,
            left,
            p.y,
            TextParams {
                font: Some(&ui.display),
                font_size,
                color: c,
                ..Default::default()
            },
        );
    };
    if m.lanes.gate || remaining == 0 {
        let pill_w = 88.0;
        let px = BASE_W - MARGIN - pill_w;
        rect(
            px - 1.5,
            y - 1.5,
            pill_w + 3.0,
            14.0,
            Color::new(0.04, 0.05, 0.08, 0.84),
        );
        rect(px - 1.5, y - 1.5, pill_w + 3.0, 1.2, hex("#ffcc33"));
        let go = tr3("AVANCE >>>", "GO >>>", "AVANZA >>>");
        label(&go, px + pill_w - 4.0, y + 8.5, 7.0, hex("#ffe066"), true);
        return;
    }
    let Some(foe) = pick_target(m) else { return };
    let count_text = if remaining == 1 {
        tr3("1 INIMIGO", "1 FOE", "1 ENEMIGO").to_string()
    } else {
        format!("{remaining} {}", tr3("INIMIGOS", "FOES", "ENEMIGOS"))
    };
    rect(
        x - 1.5,
        y - 1.5,
        width + 3.0,
        TARGET_HEIGHT + 3.0,
        Color::new(0.04, 0.03, 0.07, 0.8),
    );
    rect(x - 1.5, y - 1.5, width + 3.0, 1.1, hex("#ff9f43"));
    label(&count_text, x + 3.0, y + 6.8, 5.6, hex("#ffd180"), false);
    label(
        &foe.def.display_name.to_uppercase(),
        x + width - 3.0,
        y + 6.8,
        6.4,
        hex("#ffffff"),
        true,
    );
    let ratio = (foe.life / foe.life_max.max(1.0)).clamp(0.0, 1.0);
    let (bx, by, bw, bh) = (x + 3.0, y + 10.2, width - 6.0, 5.2);
    rect(
        bx - 1.0,
        by - 1.0,
        bw + 2.0,
        bh + 2.0,
        Color::new(0.0, 0.0, 0.0, 0.9),
    );
    rect(bx, by, bw, bh, Color::new(0.2, 0.06, 0.06, 1.0));
    let fill = if ratio < 0.3 {
        hex("#ff5252")
    } else {
        hex("#ff9f1c")
    };
    rect(bx, by, bw * ratio, bh, fill);
    rect(
        bx,
        by,
        bw * ratio,
        bh * 0.4,
        Color::new(1.0, 1.0, 1.0, 0.28),
    );
}
