use super::set::{ramp, Set, Stand, FLOOR};
use super::strokes::{beam, bolt, dashes, gather, orb, rays, waves, Beam};
use crate::fight::vfx::awakening::pen::hash;
use crate::gfx::*;

pub(super) const LENGTH: f32 = 2.2;
const FIRE: f32 = 1.05;
pub(super) const GOLD: [f32; 3] = [1.0, 0.82, 0.25];
const VIOLET: [f32; 3] = [0.7, 0.32, 1.0];

pub(super) fn draw(set: &mut Set) {
    let (t, half, star) = (set.t, set.half_wide(), set.star);
    set.sky([0.02, 0.0, 0.05], [0.13, 0.05, 0.24], [0.28, 0.12, 0.34]);
    if t < FIRE {
        let k = ramp(t, 0.0, FIRE);
        set.quake = 4.0 * k;
        let (stand, tip) = set.close_up(
            star,
            Stand {
                phase: 0.08,
                at: vec2(-90.0, 0.0),
                tall: 760.0 + 40.0 * k,
                turned: false,
            },
            150.0,
        );
        let brow = vec2(tip.x.min(330.0), tip.y.min(420.0));
        set.light(1.0, |pen| {
            rays(pen, brow, 14, 1000.0, -t * 0.6, VIOLET, 0.35);
            gather(pen, brow, 54, [700.0, 20.0], t * 1.6, GOLD, 0.9);
        });
        set.show(star, &stand, WHITE, Some((VIOLET, 0.75)));
        set.light(1.0, |pen| {
            orb(pen, brow, 8.0 + 30.0 * k, t, GOLD, 1.0);
            for i in 0..5 {
                let seed = (t * 22.0) as u32 * 11 + i;
                let angle = hash(seed) * std::f32::consts::TAU;
                let color = if i % 2 == 0 { GOLD } else { VIOLET };
                bolt(
                    pen,
                    brow,
                    brow + vec2(angle.cos(), angle.sin()) * (90.0 + 300.0 * k),
                    seed,
                    3.6,
                    color,
                    0.95,
                );
            }
        });
        return;
    }
    let since = t - FIRE;
    set.quake = 9.0 * (1.0 - since).max(0.2);
    let muzzle = vec2(-270.0, 400.0);
    let head = muzzle.x + (half + 700.0) * 1.4 * ramp(since, 0.0, 0.14);
    set.light(1.0, |pen| {
        dashes(pen, [70.0, 650.0], half, 40, t, VIOLET, 0.55);
        rays(pen, muzzle, 16, 1300.0, t, GOLD, 0.35);
    });
    set.shadow(vec2(-450.0, FLOOR), 190.0);
    let stand = Stand {
        phase: 0.62 + 0.2 * ramp(since, 0.0, 0.8),
        at: vec2(-450.0, FLOOR),
        tall: 400.0,
        turned: false,
    };
    set.show(star, &stand, WHITE, Some((GOLD, 0.8)));
    set.light(1.0, |pen| {
        coil(pen, muzzle, head, t, true);
        beam(
            pen,
            &Beam {
                from: muzzle,
                to: head,
                half: 24.0,
                wobble: 0.05,
            },
            t,
            GOLD,
            1.0,
        );
        coil(pen, muzzle, head, t, false);
        orb(pen, muzzle, 40.0, t, GOLD, 1.0);
        waves(pen, muzzle, 1.6, since, 3, 360.0, VIOLET);
    });
    set.flash(FIRE, 0.26, [1.0, 0.96, 0.8]);
}

fn coil(
    pen: &mut crate::fight::vfx::awakening::pen::Pen,
    from: Vec2,
    to: f32,
    t: f32,
    behind: bool,
) {
    const STEP: f32 = 13.0;
    let at = |x: f32| {
        let turn = (x - from.x) * 0.034 - t * 26.0;
        let open = 74.0 * ((x - from.x) / 120.0).clamp(0.0, 1.0);
        (
            vec2(x + turn.cos() * 20.0, from.y + turn.sin() * open),
            turn.cos() < 0.0,
        )
    };
    let mut x = from.x;
    while x + STEP < to {
        let ((a, hidden), (b, _)) = (at(x), at(x + STEP));
        if hidden == behind {
            let shown = if behind { 0.45 } else { 1.0 };
            pen.stroke(a, b, [24.0; 2], VIOLET, [shown * 0.5; 2]);
            pen.stroke(a, b, [9.0; 2], [0.95, 0.8, 1.0], [shown; 2]);
        }
        x += STEP;
    }
}
