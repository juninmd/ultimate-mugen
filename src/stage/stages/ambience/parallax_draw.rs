use super::draw::{blob, quad, rgb, wave, Frame};
use super::parallax::{ParallaxKind, ParallaxProp};
use crate::gfx::*;

const VEIL_CLEAR: f32 = 30.0;
const VEIL_RAMP: f32 = 90.0;
const VEIL_MIN: f32 = 0.22;

pub(super) fn veil(fighters: &[f32], left: f32, right: f32) -> f32 {
    let gap = fighters.iter().map(|&x| (left - x).max(x - right).max(0.0)).fold(f32::INFINITY, f32::min);
    let t = ((gap - VEIL_CLEAR) / VEIL_RAMP).clamp(0.0, 1.0);
    VEIL_MIN + (1.0 - VEIL_MIN) * t * t * (3.0 - 2.0 * t)
}

pub(super) fn draw_parallax(f: &Frame, p: &ParallaxProp) {
    let r = &f.rect;
    let pan = -r.cam_x * p.depth * 0.45;
    let faded;
    let p = if p.front {
        let cx = r.x + p.u * r.w + pan;
        let half = r.view_w * p.width;
        faded = ParallaxProp { alpha: p.alpha * veil(f.fighters, cx - half, cx + half), ..*p };
        &faded
    } else {
        p
    };
    let sx = |vx: f32| f.ox + vx * f.s;
    let sy = |vy: f32| f.oy + vy * f.s;
    match p.kind {
        ParallaxKind::CloudBank => {
            let span = r.view_w * 1.6;
            for i in 0..4 {
                let fi = i as f32;
                let cx = ((p.u * span + fi * span * 0.25 + f.t * p.speed + pan).rem_euclid(span)) - (span - r.view_w) * 0.5;
                let cy = r.view_h * p.v + (fi * 1.7).sin() * r.view_h * 0.025;
                let rx = r.view_w * p.width * (0.34 + 0.08 * (fi * 2.1).cos().abs());
                let ry = r.view_h * p.height * 0.5;
                blob(sx(cx), sy(cy), rx * f.s, ry * f.s, rgb(p.accent, p.alpha * 0.7), rgb(p.color, 0.0));
                blob(sx(cx - rx * 0.28), sy(cy + ry * 0.12), rx * 0.75 * f.s, ry * 0.8 * f.s, rgb(p.color, p.alpha), rgb(p.color, 0.0));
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
                    [(sx(a), sy(base_y - h0)), (sx(b), sy(base_y - h1)), (sx(b), sy(base_y + amp * 0.45)), (sx(a), sy(base_y + amp * 0.45))],
                    [rgb(p.accent, p.alpha * 0.55), rgb(p.accent, p.alpha * 0.55), rgb(p.color, 0.0), rgb(p.color, 0.0)],
                );
            }
        }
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
                blob(sx(bx), sy(by), bw * f.s, 2.2 * f.s, rgb(col, p.alpha * (0.45 + 0.55 * phase)), rgb(col, 0.0));
            }
            set_blend(GfxBlend::Alpha);
        }
        ParallaxKind::HangingLantern => {
            let cx = r.x + p.u * r.w + pan;
            let top = r.y;
            let bot = r.y + p.v * r.h;
            let sway = (f.t * p.speed + p.u * 9.0).sin() * 7.0;
            let lx = cx + sway;
            let w = r.view_w * p.width * 0.5;
            let h = r.view_h * p.height;
            draw_line(sx(cx), sy(top), sx(lx), sy(bot - h * 0.5), 2.0 * f.s, rgb(p.color, p.alpha));
            set_blend(GfxBlend::Add);
            let pulse = 0.78 + 0.22 * wave(f.t, 2.4, p.u * 7.0);
            blob(sx(lx), sy(bot), w * 3.8 * f.s, h * 1.4 * f.s, rgb(p.accent, 0.32 * pulse), rgb(p.accent, 0.0));
            set_blend(GfxBlend::Alpha);
            quad(
                [(sx(lx - w), sy(bot - h * 0.5)), (sx(lx + w), sy(bot - h * 0.5)), (sx(lx + w * 0.85), sy(bot + h * 0.5)), (sx(lx - w * 0.85), sy(bot + h * 0.5))],
                [rgb(p.color, p.alpha), rgb(p.color, p.alpha), rgb(p.accent, p.alpha * 0.9), rgb(p.accent, p.alpha * 0.9)],
            );
        }
        ParallaxKind::ForegroundPillar => {
            let cx = r.x + p.u * r.w + pan;
            let w = r.view_w * p.width * 0.5;
            let y0 = r.y + (p.v - p.height * 0.5) * r.h;
            let y1 = y0 + p.height * r.h;
            quad(
                [(sx(cx - w), sy(y0)), (sx(cx + w), sy(y0)), (sx(cx + w), sy(y1)), (sx(cx - w), sy(y1))],
                [rgb(p.color, p.alpha), rgb(p.accent, p.alpha * 0.75), rgb(p.accent, p.alpha * 0.75), rgb(p.color, p.alpha)],
            );
        }
        ParallaxKind::SwayingFoliage => {
            let cx = r.x + p.u * r.w + pan;
            let w = r.view_w * p.width;
            let y0 = r.y + (p.v - p.height * 0.5) * r.h;
            let y1 = y0 + p.height * r.h;
            for i in 0..3 {
                let fi = i as f32;
                let lean = (f.t * p.speed + fi * 1.4).sin() * 8.0;
                let bx = cx + (fi - 1.0) * w * 0.28;
                let bw = w * 0.22;
                quad(
                    [(sx(bx - bw + lean), sy(y0)), (sx(bx + bw + lean), sy(y0)), (sx(bx + bw * 0.8), sy(y1)), (sx(bx - bw * 0.8), sy(y1))],
                    [rgb(p.accent, p.alpha * 0.85), rgb(p.accent, p.alpha * 0.85), rgb(p.color, p.alpha), rgb(p.color, p.alpha)],
                );
            }
        }
        ParallaxKind::SwayingBanner => {
            let cx = r.x + p.u * r.w + pan;
            let w = r.view_w * p.width * 0.5;
            let y0 = r.y + (p.v - p.height * 0.5) * r.h;
            let y1 = y0 + p.height * r.h;
            let sway = (f.t * p.speed + p.u * 5.0).sin() * 9.0;
            quad(
                [(sx(cx - w), sy(y0)), (sx(cx + w), sy(y0)), (sx(cx + w + sway), sy(y1)), (sx(cx - w + sway), sy(y1))],
                [rgb(p.color, p.alpha), rgb(p.color, p.alpha), rgb(p.accent, p.alpha * 0.9), rgb(p.accent, p.alpha * 0.9)],
            );
        }
    }
}
