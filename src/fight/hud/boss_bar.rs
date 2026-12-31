use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::{hex, Align};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{bars_left, BossRules, Match, BOSS_LIFE_FACTOR};

const PHASE_LABEL_GAP: f32 = 16.0;
const LAYER_COLORS: [&str; 4] = ["#ff3d5a", "#ff8a2a", "#c04dff", "#3dc9ff"];

#[derive(Clone, Copy)]
pub(crate) struct Layers {
    pub count: u32,
    pub fill: f32,
}

pub(crate) fn layers(life: f32, life_max: f32, bars: u32) -> Layers {
    let layer = (life_max / bars.max(1) as f32).max(1.0);
    let life = life.clamp(0.0, life_max);
    let count = bars_left(life, life_max, bars);
    let fill = if count == 0 {
        0.0
    } else {
        ((life - (count - 1) as f32 * layer) / layer).clamp(0.0, 1.0)
    };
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
    let bars = if m.boss.is_some_and(|rules| rules.id == f.id) {
        BOSS_LIFE_FACTOR as u32
    } else {
        f.life_bars
    };
    (bars > 1).then(|| layers(f.life, f.life_max, bars))
}

pub(super) fn shown_ratio(f: &Fighter, stack: Option<&Layers>) -> f32 {
    stack.map_or((f.life / f.life_max).max(0.0), |l| l.fill)
}

pub(super) fn draw_count<T: Fn(&str, f32, f32, f32, Color, Align)>(
    outlined: &T,
    stack: Option<&Layers>,
    x: f32,
    y: f32,
) {
    if let Some(l) = stack.filter(|l| l.count > 1) {
        outlined(&format!("x{}", l.count), x, y, 7.5, WHITE, Align::Left);
    }
}

pub(crate) fn phase_label(phase: u8) -> Option<(&'static str, Color)> {
    match phase {
        0 => None,
        1 => Some((tr3("FURIOSO", "ENRAGED", "FURIOSO"), hex("#ff8a2a"))),
        _ => Some((
            tr3("FORMA FINAL", "FINAL FORM", "FORMA FINAL"),
            hex("#3dc9ff"),
        )),
    }
}

fn status_label(rules: &BossRules) -> Option<(&'static str, Color)> {
    if rules.stunned() {
        return Some((tr3("ATORDOADO", "STUNNED", "ATURDIDO"), hex("#ffe14d")));
    }
    phase_label(rules.phase)
}

pub(super) fn draw_status<T: Fn(&str, f32, f32, f32, Color, Align)>(
    outlined: &T,
    m: &Match,
    f: &Fighter,
    x: f32,
    y: f32,
) {
    let status = m
        .boss
        .filter(|rules| rules.id == f.id)
        .and_then(|rules| status_label(&rules));
    if let Some((label, col)) = status {
        outlined(label, x + PHASE_LABEL_GAP, y, 7.5, col, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::{layers, phase_label, status_label};
    use ume_engine::matchs::BossRules;

    #[test]
    fn the_top_bar_drains_before_the_count_drops() {
        let hurt = layers(49_500.0, 50_000.0, 50);
        assert_eq!(hurt.count, 50);
        assert!((hurt.fill - 0.5).abs() < 1e-4);
        let last = layers(250.0, 50_000.0, 50);
        assert_eq!(last.count, 1);
        assert!((last.fill - 0.25).abs() < 1e-4);
        assert_eq!(layers(0.0, 50_000.0, 50).count, 0);
    }

    #[test]
    fn the_last_bar_has_nothing_underneath() {
        assert!(layers(1_500.0, 50_000.0, 50).under().is_some());
        assert!(layers(500.0, 50_000.0, 50).under().is_none());
        assert!(layers(0.0, 50_000.0, 50).under().is_none());
    }

    #[test]
    fn each_boss_phase_after_the_first_gets_its_own_label() {
        assert!(phase_label(0).is_none());
        let (rage, _) = phase_label(1).expect("enraged label");
        let (last, _) = phase_label(2).expect("final form label");
        assert_ne!(rage, last);
    }

    #[test]
    fn a_stun_shows_over_the_phase_label_and_gives_it_back() {
        let rules = BossRules {
            id: 1,
            speed: 2,
            phase: 1,
            bars: 20,
            stun: 60,
        };
        let (stunned, _) = status_label(&rules).expect("stun label");
        let (rage, _) = status_label(&BossRules { stun: 0, ..rules }).expect("phase label");
        assert_ne!(stunned, rage);
        assert_eq!(Some(rage), phase_label(1).map(|(label, _)| label));
    }
}
