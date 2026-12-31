use crate::gfx::*;
use crate::poly;
use crate::ui::{Ui, VW};

const SEAM_SHADE: f32 = 0.3;
const EDGE_SHADE: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Wing {
    dest: Rect,
    source: Rect,
    sideways: bool,
    first: bool,
}

pub fn span(ui: &Ui) -> (f32, f32) {
    let bar = ui.ox / ui.s;
    (-bar, VW + bar)
}

pub fn veil(color: Color) {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), color);
}

fn wings(screen: Vec2, bars: Vec2, art: Rect) -> Option<[Wing; 2]> {
    let sideways = bars.x > bars.y;
    let bar = bars.x.max(bars.y);
    if bar < 1.0 {
        return None;
    }
    let shown = if sideways { screen.x } else { screen.y } - 2.0 * bar;
    let share = (bar / shown.max(1.0)).min(1.0);
    let wing = |first: bool| {
        let (dest, source) = if sideways {
            let part = art.w * share;
            let (at, from) = if first {
                (0.0, art.x)
            } else {
                (screen.x - bar, art.x + art.w - part)
            };
            (
                Rect::new(at, 0.0, bar, screen.y),
                Rect::new(from, art.y, part, art.h),
            )
        } else {
            let part = art.h * share;
            let (at, from) = if first {
                (0.0, art.y)
            } else {
                (screen.y - bar, art.y + art.h - part)
            };
            (
                Rect::new(0.0, at, screen.x, bar),
                Rect::new(art.x, from, art.w, part),
            )
        };
        Wing {
            dest,
            source,
            sideways,
            first,
        }
    };
    Some([wing(true), wing(false)])
}

pub fn extend(ui: &Ui, texture: &Texture2D, art: Rect, tint: Color) {
    let screen = vec2(screen_width(), screen_height());
    for wing in wings(screen, vec2(ui.ox, ui.oy), art).into_iter().flatten() {
        let Wing {
            dest,
            source,
            sideways,
            first,
        } = wing;
        let params = DrawTextureParams {
            dest_size: Some(vec2(dest.w, dest.h)),
            source: Some(source),
            flip_x: sideways,
            flip_y: !sideways,
            ..Default::default()
        };
        draw_texture_ex(texture, dest.x, dest.y, tint, params);
        let night = |a: f32| Color::new(0.03, 0.02, 0.06, a);
        let (from, to) = if first {
            (EDGE_SHADE, SEAM_SHADE)
        } else {
            (SEAM_SHADE, EDGE_SHADE)
        };
        let (x1, y1) = (dest.x + dest.w, dest.y + dest.h);
        let corners = [
            vec2(dest.x, dest.y),
            vec2(x1, dest.y),
            vec2(x1, y1),
            vec2(dest.x, y1),
        ];
        if sideways {
            poly::grad_h(&corners, night(from), night(to));
        } else {
            poly::grad_v(&corners, night(from), night(to));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ART: Rect = Rect::new(0.0, 0.0, 960.0, 540.0);

    fn covered(screen: Vec2) -> f32 {
        let scale = (screen.x / 1280.0).min(screen.y / 720.0);
        let art = vec2(1280.0, 720.0) * scale;
        let bars = (screen - art) * 0.5;
        let sides: f32 = wings(screen, bars, ART)
            .into_iter()
            .flatten()
            .map(|w| w.dest.w * w.dest.h)
            .sum();
        sides + art.x * art.y
    }

    #[test]
    fn no_monitor_shows_an_empty_border_around_a_menu() {
        for (w, h) in [
            (640.0, 480.0),
            (1024.0, 768.0),
            (1280.0, 1024.0),
            (2560.0, 1080.0),
            (5120.0, 1440.0),
            (1080.0, 1920.0),
            (7680.0, 1080.0),
        ] {
            assert!(
                (covered(vec2(w, h)) / (w * h) - 1.0).abs() < 1e-3,
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn a_wing_continues_the_picture_from_its_own_border_at_the_same_scale() {
        let [left, right] = wings(vec2(2560.0, 1080.0), vec2(320.0, 0.0), ART).unwrap();
        assert_eq!(
            (left.source.x, right.source.x + right.source.w),
            (0.0, 960.0)
        );
        assert!((left.dest.w / left.source.w - 1920.0 / 960.0).abs() < 1e-3);
        assert!(left.sideways && left.first && !right.first);
    }

    #[test]
    fn a_wide_screen_that_fits_the_picture_draws_nothing_extra() {
        assert!(wings(vec2(1920.0, 1080.0), vec2(0.0, 0.0), ART).is_none());
        assert!(wings(vec2(1366.0, 768.0), vec2(0.33, 0.0), ART).is_none());
    }
}
