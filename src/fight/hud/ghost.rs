use crate::gfx::*;
use crate::i18n::{fill, t};
use crate::poly;
use crate::ui::{hex, Align};

#[derive(Clone, Copy)]
pub struct GhostHud {
    pub frame: usize,
    pub total: usize,
    pub ended_at: Option<f32>,
}

impl GhostHud {
    pub fn new(total: usize) -> Self {
        Self {
            frame: 0,
            total,
            ended_at: None,
        }
    }

    pub fn ended(&self) -> bool {
        self.total > 0 && self.frame >= self.total
    }
}

pub(super) fn draw<P, T>(p: &P, text: &T, s: f32, w: f32, gt: f32, g: &GhostHud)
where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
{
    const BW: f32 = 72.0;
    const BH: f32 = 17.5;
    let (bx, by) = (w - 5.0 - BW, 35.5);
    let shape = [
        p(bx + 2.0, by),
        p(bx + BW, by),
        p(bx + BW - 2.0, by + BH),
        p(bx, by + BH),
    ];
    poly::solid(&shape, Color::new(0.05, 0.03, 0.11, 0.86));
    poly::outline(&shape, 0.7 * s, hex("#b388ff"));
    let label = t("ghost.badge");
    text(
        label,
        bx + 5.5,
        by + 7.0,
        5.4,
        hex("#eadcff"),
        Align::Left,
        true,
    );
    let frame = g.frame.min(g.total).to_string();
    let total = g.total.to_string();
    let count = fill(t("ghost.tape"), &[("frame", &frame), ("total", &total)]);
    text(
        &count,
        bx + BW - 4.5,
        by + 6.6,
        4.2,
        hex("#b8c4e6"),
        Align::Right,
        false,
    );
    let (tx, ty, tw, th) = (bx + 5.0, by + 10.4, BW - 10.0, 2.8);
    let track = [
        p(tx, ty),
        p(tx + tw, ty),
        p(tx + tw, ty + th),
        p(tx, ty + th),
    ];
    poly::solid(&track, Color::new(0.16, 0.15, 0.28, 0.9));
    let ratio = if g.total == 0 {
        0.0
    } else {
        (g.frame as f32 / g.total as f32).clamp(0.0, 1.0)
    };
    if ratio > 0.0 {
        let fw = tw * ratio;
        let fill = [
            p(tx, ty),
            p(tx + fw, ty),
            p(tx + fw, ty + th),
            p(tx, ty + th),
        ];
        poly::solid(
            &fill,
            if g.ended() {
                hex("#ffcc33")
            } else {
                hex("#6ee7ff")
            },
        );
    }
    let Some(t0) = g.ended_at else { return };
    let left = 3.5 - (gt - t0);
    if left <= 0.0 {
        return;
    }
    let a = left.min(1.0);
    let (mw, mh) = (118.0, 14.0);
    let (mx, my) = ((w - mw) / 2.0, 34.0);
    let plate = [
        p(mx + 2.0, my),
        p(mx + mw, my),
        p(mx + mw - 2.0, my + mh),
        p(mx, my + mh),
    ];
    poly::solid(&plate, Color::new(0.06, 0.03, 0.12, 0.9 * a));
    poly::outline(&plate, 0.7 * s, Color::new(1.0, 0.8, 0.2, 0.9 * a));
    text(
        t("ghost.tape_end"),
        w / 2.0,
        my + 9.2,
        5.4,
        Color::new(1.0, 0.86, 0.35, a),
        Align::Center,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_badge_only_ends_after_a_non_empty_tape_is_consumed() {
        let mut g = GhostHud::new(0);
        g.frame = 0;
        assert!(!g.ended());
        let mut g = GhostHud::new(120);
        g.frame = 119;
        assert!(!g.ended());
        g.frame = 120;
        assert!(g.ended());
        g.frame = 500;
        assert!(g.ended());
    }
}
