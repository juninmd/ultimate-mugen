use crate::gfx::*;
use crate::ui::{hex, Align};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, BOSS_LIFE_FACTOR};

const LAYER_COLORS: [&str; 4] = ["#ff3d5a", "#ff8a2a", "#c04dff", "#3dc9ff"];

#[derive(Clone, Copy)]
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

impl Layers {
    pub(super) fn top(&self) -> Color {
        color(self.count.saturating_sub(1))
    }

    pub(super) fn under(&self) -> Option<Color> {
        (self.count > 1).then(|| color(self.count - 2))
    }
}

fn color(layer: u32) -> Color {
    hex(LAYER_COLORS[layer as usize % LAYER_COLORS.len()])
}

pub(super) fn stack(m: &Match, f: &Fighter) -> Option<Layers> {
    m.boss.filter(|rules| rules.id == f.id).map(|_| layers(f.life, f.life_max))
}

pub(super) fn shown_ratio(f: &Fighter, stack: Option<&Layers>) -> f32 {
    stack.map_or((f.life / f.life_max).max(0.0), |l| l.fill)
}

pub(super) fn draw_count<T: Fn(&str, f32, f32, f32, Color, Align)>(outlined: &T, stack: Option<&Layers>, x: f32, y: f32) {
    if let Some(l) = stack.filter(|l| l.count > 1) {
        outlined(&format!("x{}", l.count), x, y, 7.5, WHITE, Align::Left);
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

    #[test]
    fn the_last_bar_has_nothing_underneath() {
        assert!(layers(1_500.0, 100_000.0).under().is_some());
        assert!(layers(500.0, 100_000.0).under().is_none());
        assert!(layers(0.0, 100_000.0).under().is_none());
    }
}
