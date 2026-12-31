use super::naming::Ascent;
use super::set::{paint, ramp, Set, Stand};
use super::strokes::flame;
use crate::fight::vfx::awakening::pen::{mix, Rgb};
use crate::gfx::*;

mod looks;
mod omens;

pub(super) const LENGTH: f32 = 2.6;
pub(super) const BURST: f32 = 1.0;

pub(super) fn color(ascent: Ascent) -> Rgb {
    looks::look_of(ascent).hue
}

pub(super) fn draw(set: &mut Set, ascent: Ascent) {
    let look = looks::look_of(ascent);
    let (t, since) = (set.t, set.t - BURST);
    let k = ramp(t, 0.0, BURST);
    let quiet = ascent == Ascent::Instinct;
    if since < 0.0 {
        set.quake = look.shake * (0.2 + 0.8 * k);
        let [top, middle, bottom] = look.before;
        set.sky(top, middle, bottom);
        omens::behind(set, ascent, &look, k);
        let flicker = if set.calm || quiet {
            k
        } else {
            k * (0.6 + 0.4 * (t * 46.0).sin())
        };
        set.light(0.55 * flicker, |pen| {
            flame(
                pen,
                vec2(0.0, 660.0),
                200.0,
                560.0,
                t,
                [look.hue, look.core],
                0.8,
            )
        });
        let stand = Stand {
            phase: (t * 0.8).fract(),
            at: vec2(0.0, 668.0),
            tall: 440.0 + 70.0 * k,
            turned: false,
        };
        let body = set.before.unwrap_or(set.star);
        let dim = if quiet { 0.42 } else { 1.0 };
        set.show(
            body,
            &stand,
            Color::new(dim, dim, dim, 1.0),
            Some((look.hue, flicker)),
        );
        if let Some(sprite) = set.place(body, &stand) {
            sprite.silhouette(0.0, 0.0, paint(look.core, ramp(t, BURST - 0.22, BURST)));
        }
        omens::before(set, ascent, &look, k);
        return;
    }
    set.quake = look.shake * (1.0 - since / 0.9).max(0.12);
    let [top, middle, bottom] = look.after;
    set.sky(top, middle, bottom);
    omens::behind(set, ascent, &look, 1.0);
    let rise = 1.0 + 0.5 * (1.0 - ramp(since, 0.0, 0.3));
    set.light(ramp(since, 0.0, 0.1), |pen| {
        flame(
            pen,
            vec2(0.0, 664.0),
            230.0 * rise,
            640.0 * rise,
            t,
            [look.hue, look.core],
            look.flame,
        )
    });
    set.shadow(vec2(0.0, 664.0), 210.0);
    let stand = Stand {
        phase: (since * 0.8).fract(),
        at: vec2(0.0, 664.0),
        tall: 480.0 + 26.0 * ramp(since, 0.0, 1.6),
        turned: false,
    };
    let star = set.star;
    set.show(
        star,
        &stand,
        WHITE,
        Some((mix(look.hue, look.core, 0.4), 0.95)),
    );
    if let Some(sprite) = set.place(star, &stand) {
        sprite.silhouette(0.0, 0.0, paint(look.core, 1.0 - ramp(since, 0.05, 0.4)));
    }
    omens::front(set, ascent, &look);
    set.flash(BURST, 0.34, mix(look.core, [1.0; 3], 0.5));
}
