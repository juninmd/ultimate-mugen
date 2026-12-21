use crate::gfx::*;
use crate::render::Gfx;
use crate::ui::{hex, Ui};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{BASE_H, BASE_W, BOSS_LIFE_FACTOR};

const WIDTH: f32 = 236.0;
const BAR_H: f32 = 5.0;
const LAYER_COLORS: [&str; 4] = ["#ff3d5a", "#ff8a2a", "#c04dff", "#3dc9ff"];

pub(crate) struct Layers {
    pub count: u32,
    pub fill: f32,
}

pub(crate) fn layers(life: f32, life_max: f32) -> Layers {
    let layer = (life_max / BOSS_LIFE_FACTOR).max(1.0);
    let life = life.clamp(0.0, life_max);
    let count = (life / layer).ceil() as u32;
    let fill = if count == 0 { 0.0 } else { ((life - (count - 1) as f32 * layer) / layer).clamp(0.0, 1.0) };
    Layers { count, fill }
}

pub(super) fn draw(ui: &Ui, g: &Gfx, boss: &Fighter) {
    let s = g.view_scale;
    let x = (BASE_W - WIDTH) / 2.0;
    let y = BASE_H - 7.0;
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
        draw_text_ex(t, left + s * 0.5, p.y + s * 0.5, TextParams { font: Some(&ui.display), font_size, color: Color::new(0.05, 0.0, 0.08, 0.9), ..Default::default() });
        draw_text_ex(t, left, p.y, TextParams { font: Some(&ui.display), font_size, color: c, ..Default::default() });
    };
    let Layers { count, fill } = layers(boss.life, boss.life_max);
    rect(x - 3.0, y - 9.0, WIDTH + 6.0, BAR_H + 11.0, Color::new(0.04, 0.0, 0.06, 0.78));
    rect(x - 3.0, y - 9.0, WIDTH + 6.0, 0.8, hex("#ff4d6d"));
    let title = format!("{} · {}", crate::i18n::tr3("CHEFE", "BOSS", "JEFE"), boss.def.display_name.to_uppercase());
    label(&title, x, y - 2.2, 5.2, hex("#ffd0d6"), false);
    label(&format!("x{count}"), x + WIDTH, y - 2.2, 6.0, hex("#ffffff"), true);
    let (by, bh) = (y - 0.5, BAR_H);
    rect(x - 0.8, by - 0.8, WIDTH + 1.6, bh + 1.6, Color::new(0.0, 0.0, 0.0, 0.92));
    let color = |k: u32| hex(LAYER_COLORS[(k as usize) % LAYER_COLORS.len()]);
    let under = if count > 1 { color(count - 2) } else { Color::new(0.22, 0.04, 0.08, 1.0) };
    rect(x, by, WIDTH, bh, under);
    if count > 0 {
        rect(x, by, WIDTH * fill, bh, color(count - 1));
        rect(x, by, WIDTH * fill, bh * 0.4, Color::new(1.0, 1.0, 1.0, 0.3));
    }
}

#[cfg(test)]
mod tests {
    use super::layers;

    #[test]
    fn a_full_boss_shows_one_hundred_stacked_bars() {
        let full = layers(100_000.0, 100_000.0);
        assert_eq!(full.count, 100);
        assert_eq!(full.fill, 1.0);
    }

    #[test]
    fn the_top_bar_drains_before_the_count_drops() {
        let hurt = layers(99_500.0, 100_000.0);
        assert_eq!(hurt.count, 100);
        assert!((hurt.fill - 0.5).abs() < 1e-4);
        let last = layers(250.0, 100_000.0);
        assert_eq!(last.count, 1);
        assert!((last.fill - 0.25).abs() < 1e-4);
        assert_eq!(layers(0.0, 100_000.0).count, 0);
    }
}
