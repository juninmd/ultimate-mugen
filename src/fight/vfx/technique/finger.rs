use super::set::{ramp, Set, Stand, FLOOR};
use super::strokes::{dashes, gather, orb, rays, waves};
use crate::gfx::*;

pub(super) const LENGTH: f32 = 2.0;
const FIRE: f32 = 0.95;
pub(super) const CYAN: [f32; 3] = [0.3, 0.86, 1.0];

pub(super) fn draw(set: &mut Set) {
    let (t, half, star) = (set.t, set.half_wide(), set.star);
    set.sky([0.0, 0.03, 0.06], [0.02, 0.16, 0.22], [0.04, 0.32, 0.36]);
    if t < FIRE {
        let k = ramp(t, 0.0, FIRE);
        set.quake = 3.0 * k;
        let (stand, tip) = set.close_up(
            star,
            Stand {
                phase: 0.3,
                at: vec2(-150.0, 0.0),
                tall: 720.0 + 40.0 * k,
                turned: false,
            },
            170.0,
        );
        let tip = vec2((tip.x + 20.0).min(420.0), tip.y.min(430.0));
        set.light(1.0, |pen| {
            rays(pen, tip, 12, 1300.0, t * 0.4, CYAN, 0.3);
            gather(pen, tip, 70, [900.0, 14.0], t * 1.8, CYAN, 1.0);
        });
        set.show(star, &stand, WHITE, Some((CYAN, 0.7)));
        set.light(1.0, |pen| {
            let near = 1.0 - (t * 2.6).fract();
            for i in 0..3 {
                pen.ring(
                    tip,
                    30.0 + 200.0 * near * (0.5 + 0.35 * i as f32),
                    4.0,
                    CYAN,
                    (1.0 - near) * 0.9,
                );
            }
            orb(pen, tip, 6.0 + 34.0 * k * k, t, CYAN, 1.0);
        });
        return;
    }
    let since = t - FIRE;
    set.quake = 10.0 * (1.0 - since).max(0.0);
    let muzzle = vec2(-280.0, 400.0);
    let fly = ramp(since, 0.0, 0.95);
    let shot = vec2(muzzle.x + (half + 130.0) * fly, muzzle.y);
    let size = 44.0 + 150.0 * fly;
    set.light(1.0, |pen| {
        dashes(pen, [60.0, 660.0], half, 60, t, CYAN, 0.7);
        rays(pen, shot, 18, 1100.0, t, CYAN, 0.3);
    });
    set.shadow(vec2(-440.0, FLOOR), 180.0);
    set.show(
        star,
        &Stand {
            phase: 0.7,
            at: vec2(-440.0 - 30.0 * (1.0 - ramp(since, 0.0, 0.5)), FLOOR),
            tall: 390.0,
            turned: false,
        },
        WHITE,
        Some((CYAN, 0.8)),
    );
    set.light(1.0, |pen| {
        let tail = [
            vec2(muzzle.x, muzzle.y),
            vec2(shot.x, shot.y - size),
            vec2(shot.x, shot.y + size),
        ];
        pen.tri(tail, [CYAN; 3], [0.0, 0.75, 0.75]);
        pen.tri(
            [
                tail[0],
                shot - vec2(0.0, size * 0.5),
                shot + vec2(0.0, size * 0.5),
            ],
            [[1.0; 3]; 3],
            [0.0, 0.9, 0.9],
        );
        for i in 0..3 {
            let back = (since * 2.4 + i as f32 / 3.0).fract();
            pen.arc(
                shot - vec2(back * 420.0, 0.0),
                vec2(26.0, size * (1.35 - 0.8 * back)),
                [0.0, std::f32::consts::TAU],
                7.0,
                CYAN,
                [(1.0 - back) * 0.9; 2],
            );
        }
        orb(pen, shot, size, t, CYAN, 1.0);
        waves(pen, muzzle, 1.5, since, 3, 300.0, CYAN);
    });
    set.flash(FIRE, 0.24, [0.85, 1.0, 1.0]);
}
