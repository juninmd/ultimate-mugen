use super::draw::{blob, quad, rgb, wave, Frame};
use super::parallax::{ParallaxKind, ParallaxProp};
use crate::gfx::*;

pub(super) fn draw_parallax(f: &Frame, p: &ParallaxProp) {
    let r = &f.rect;
    let pan = -r.cam_x * p.depth * 0.45;
    let sx = |vx: f32| f.ox + vx * f.s;
    let sy = |vy: f32| f.oy + vy * f.s;
    match p.kind {
        ParallaxKind::CloudBank => {
            let span = r.view_w * 1.6;
            for i in 0..4 {
                let fi = i as f32;
                let cx = ((p.u * span + fi * span * 0.25 + f.t * p.speed + pan).rem_euclid(span))
                    - (span - r.view_w) * 0.5;
                let cy = r.view_h * p.v + (fi * 1.7).sin() * r.view_h * 0.025;
                let rx = r.view_w * p.width * (0.34 + 0.08 * (fi * 2.1).cos().abs());
                let ry = r.view_h * p.height * 0.5;
                blob(
                    sx(cx),
                    sy(cy),
                    rx * f.s,
                    ry * f.s,
                    rgb(p.accent, p.alpha * 0.7),
                    rgb(p.color, 0.0),
                );
                blob(
                    sx(cx - rx * 0.28),
                    sy(cy + ry * 0.12),
                    rx * 0.75 * f.s,
                    ry * 0.8 * f.s,
                    rgb(p.color, p.alpha),
                    rgb(p.color, 0.0),
                );
            }
        }
        ParallaxKind::DistantRidge => {
            let base_y = r.view_h * p.v;
            let amp = r.view_h * p.height;
            let span = r.view_w * p.width;
            let x0 = (r.view_w - span) * 0.5 + pan;
            let steps = 10usize;
            let dx = span / steps as f32;
            for i in 0..steps {
                let a = x0 + i as f32 * dx;
                let b = a + dx;
                let h0 = ((i as f32 * 1.37).sin() * 0.5 + 0.5) * amp;
                let h1 = (((i + 1) as f32 * 1.37).sin() * 0.5 + 0.5) * amp;
                quad(
                    [
                        (sx(a), sy(base_y - h0)),
                        (sx(b), sy(base_y - h1)),
                        (sx(b), sy(base_y + amp * 0.45)),
                        (sx(a), sy(base_y + amp * 0.45)),
                    ],
                    [
                        rgb(p.accent, p.alpha * 0.55),
                        rgb(p.accent, p.alpha * 0.55),
                        rgb(p.color, 0.0),
                        rgb(p.color, 0.0),
                    ],
                );
            }
        }
        ParallaxKind::AuroraCurtain
        | ParallaxKind::Waterfall
        | ParallaxKind::CausticBands
        | ParallaxKind::GearWheel
        | ParallaxKind::BubbleColumn
        | ParallaxKind::StarCluster => super::parallax_extra::draw(f, p),
        ParallaxKind::WaterShimmer => {
            set_blend(GfxBlend::Add);
            let w = r.view_w * p.width;
            let cx = r.x + p.u * r.w + pan * 0.4;
            let cy = r.y + p.v * r.h;
            for i in 0..7 {
                let fi = i as f32;
                let phase = wave(f.t, 2.2 + fi * 0.35, fi * 1.3);
                let bw = w * (0.14 + 0.12 * phase);
                let bx = cx + (fi - 3.0) * (w * 0.13) + (f.t * p.speed + fi).sin() * 10.0;
                let by = cy + (fi - 3.0) * (r.view_h * p.height * 0.14);
                let col = if i % 2 == 0 { p.color } else { p.accent };
                blob(
                    sx(bx),
                    sy(by),
                    bw * f.s,
                    2.2 * f.s,
                    rgb(col, p.alpha * (0.45 + 0.55 * phase)),
                    rgb(col, 0.0),
                );
            }
            set_blend(GfxBlend::Alpha);
        }
    }
}
