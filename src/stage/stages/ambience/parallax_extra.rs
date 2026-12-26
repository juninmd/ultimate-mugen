use super::draw::{blob, quad, rgb, wave, Frame};
use super::parallax::ParallaxKind;
use super::parallax::ParallaxProp;
use crate::gfx::*;
use crate::texgen::hash;

pub(super) fn draw(f: &Frame, p: &ParallaxProp) {
    let r = &f.rect;
    let pan = -r.cam_x * p.depth * 0.45;
    let sx = |vx: f32| f.ox + vx * f.s;
    let sy = |vy: f32| f.oy + vy * f.s;
    match p.kind {
        ParallaxKind::AuroraCurtain => {
            set_blend(GfxBlend::Add);
            let span = r.view_w * p.width;
            let cx = r.x + p.u * r.w + pan * 0.25;
            let top = r.y + p.v * r.h;
            let h = r.h * p.height;
            for k in 0..5 {
                let fk = k as f32;
                let shift = (f.t * p.speed * (0.18 + fk * 0.04) + fk * 1.7).sin() * span * 0.12;
                let bx = cx + (fk - 2.0) * span * 0.16 + shift;
                let w = span * (0.07 + 0.02 * (f.t * 0.4 + fk).sin().abs());
                let col = if k % 2 == 0 { p.color } else { p.accent };
                let bend = (f.t * p.speed * 0.2 + fk).sin() * span * 0.06;
                let a = p.alpha * (0.55 + 0.45 * wave(f.t, 5.0 + fk, fk));
                quad(
                    [
                        (sx(bx - w), sy(top)),
                        (sx(bx + w), sy(top)),
                        (sx(bx + bend + w * 1.7), sy(top + h)),
                        (sx(bx + bend - w * 1.7), sy(top + h)),
                    ],
                    [rgb(col, a), rgb(col, a), rgb(col, 0.0), rgb(col, 0.0)],
                );
            }
            set_blend(GfxBlend::Alpha);
        }
        ParallaxKind::Waterfall => {
            set_blend(GfxBlend::Add);
            let w = r.view_w * p.width;
            let cx = r.x + p.u * r.w + pan * 0.3;
            let top = r.y + p.v * r.h;
            let h = r.h * p.height;
            let count = 7;
            for k in 0..count {
                let fk = k as f32;
                let x = cx + (fk / (count - 1) as f32 - 0.5) * w;
                let fall = (f.t * p.speed * 1.6 + fk * 0.37).rem_euclid(1.0);
                let y = top + fall * h;
                let seg = h * 0.22;
                blob(
                    sx(x),
                    sy(y),
                    w * 0.09,
                    seg,
                    rgb(p.accent, p.alpha * 0.9),
                    rgb(p.accent, 0.0),
                );
                blob(
                    sx(x),
                    sy(top + h * 0.92),
                    w * 0.22,
                    5.0 * f.s,
                    rgb(p.color, p.alpha * 0.8),
                    rgb(p.color, 0.0),
                );
            }
            set_blend(GfxBlend::Alpha);
        }
        ParallaxKind::CausticBands => {
            set_blend(GfxBlend::Add);
            let w = r.view_w * p.width;
            let center = r.y + p.v * r.h;
            let h = r.h * p.height;
            for k in 0..6 {
                let fk = k as f32;
                let phase = wave(f.t, 4.0 + fk * 0.4, fk * 1.7);
                let cx = r.x
                    + r.w * 0.5
                    + pan * 0.5
                    + (fk - 3.0) * w * 0.14
                    + (f.t * p.speed * 0.6 + fk).sin() * w * 0.08;
                let cy = center + (fk - 3.0) * h * 0.14;
                let col = if k % 2 == 0 { p.color } else { p.accent };
                blob(
                    sx(cx),
                    sy(cy),
                    w * (0.10 + 0.05 * phase),
                    h * 0.08,
                    rgb(col, p.alpha * (0.4 + 0.5 * phase)),
                    rgb(col, 0.0),
                );
            }
            set_blend(GfxBlend::Alpha);
        }
        ParallaxKind::GearWheel => {
            let cx = r.x + p.u * r.w + pan * 0.35;
            let cy = r.y + p.v * r.h;
            let radius = r.view_w * p.width * 0.2;
            let ang = f.t * p.speed * 0.6;
            let teeth = 10u32;
            let col = rgb(p.color, p.alpha);
            let edge = rgb(p.accent, p.alpha * 0.8);
            let mut prev: Option<(f32, f32)> = None;
            let first = (cx + ang.cos() * radius, cy + ang.sin() * radius * 0.92);
            for k in 0..=teeth * 2 {
                let a = ang + k as f32 / (teeth * 2) as f32 * std::f32::consts::TAU;
                let rr = radius * if k % 2 == 0 { 1.0 } else { 0.8 };
                let pt = (cx + a.cos() * rr, cy + a.sin() * rr * 0.92);
                if let Some(q) = prev {
                    quad(
                        [
                            (sx(q.0), sy(q.1)),
                            (sx(pt.0), sy(pt.1)),
                            (sx(cx), sy(cy)),
                            (sx(cx), sy(cy)),
                        ],
                        [
                            col,
                            col,
                            rgb(p.color, p.alpha * 0.5),
                            rgb(p.color, p.alpha * 0.5),
                        ],
                    );
                }
                prev = Some(pt);
            }
            for k in 0..6 {
                let a = ang + k as f32 / 6.0 * std::f32::consts::TAU;
                let px = cx + a.cos() * radius * 0.45;
                let py = cy + a.sin() * radius * 0.45 * 0.92;
                blob(
                    sx(px),
                    sy(py),
                    radius * 0.12,
                    radius * 0.12,
                    rgb(p.accent, p.alpha * 0.35),
                    rgb(p.accent, 0.0),
                );
            }
            blob(
                sx(cx),
                sy(cy),
                radius * 0.3,
                radius * 0.3,
                edge,
                rgb(p.accent, 0.0),
            );
            let _ = first;
        }
        ParallaxKind::BubbleColumn => {
            let cx = r.x + p.u * r.w + pan * 0.4;
            let width = r.view_w * p.width;
            let base = r.y + p.v * r.h;
            let rise = r.h * p.height;
            for k in 0..8 {
                let fk = k as f32;
                let pct = (f.t * p.speed * (0.25 + fk * 0.03) + hash(k, 7)).rem_euclid(1.0);
                let x = cx + (hash(k, 3) - 0.5) * width + (f.t * 1.3 + fk).sin() * 4.0;
                let y = base + rise * (1.0 - pct);
                let rad = (2.0 + pct * 4.5) * f.s;
                let col = if k % 2 == 0 { p.color } else { p.accent };
                blob(
                    sx(x),
                    sy(y),
                    rad * 2.2,
                    rad * 2.2,
                    rgb(col, p.alpha * 0.35 * (1.0 - pct)),
                    rgb(col, 0.0),
                );
                blob(
                    sx(x),
                    sy(y),
                    rad,
                    rad,
                    rgb(0xffffff, p.alpha * 0.9 * (1.0 - pct * 0.5)),
                    rgb(col, 0.0),
                );
            }
        }
        ParallaxKind::StarCluster => {
            set_blend(GfxBlend::Add);
            for k in 0..14u32 {
                let x = r.x + (p.u + (hash(k, 1) - 0.5) * p.width) * r.w + pan * 0.1;
                let y = r.y + (p.v + (hash(k, 2) - 0.5) * p.height) * r.h;
                let tw = wave(f.t, 1.6 + hash(k, 3) * 2.4, k as f32);
                let a = p.alpha * (0.25 + 0.75 * tw);
                let rad = (1.2 + hash(k, 4) * 1.8) * f.s;
                blob(
                    sx(x),
                    sy(y),
                    rad * 4.5,
                    rad * 4.5,
                    rgb(p.accent, a * 0.4),
                    rgb(p.accent, 0.0),
                );
                blob(sx(x), sy(y), rad, rad, rgb(p.color, a), rgb(p.color, 0.0));
            }
            set_blend(GfxBlend::Alpha);
        }
        _ => {}
    }
}
