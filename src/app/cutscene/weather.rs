use super::direction::View;
use crate::comic::hash;
use crate::gfx::*;
use crate::ui::{Ui, VH, VW};

const BACK: usize = 46;
const FRONT: usize = 13;
const SPAN: (f32, f32) = (VW + 240.0, VH + 160.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sky {
    Embers,
    Petals,
    Snow,
    Rain,
    Motes,
    Feathers,
    Pollen,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Climate {
    pub sky: Sky,
    pub color: Color,
    pub rim: Color,
    pub glossy: bool,
}

const fn climate(sky: Sky, color: (f32, f32, f32), rim: (f32, f32, f32), glossy: bool) -> Climate {
    Climate {
        sky,
        color: Color::new(color.0, color.1, color.2, 1.0),
        rim: Color::new(rim.0, rim.1, rim.2, 1.0),
        glossy,
    }
}

pub(super) fn of(plate: &str) -> Climate {
    let name = plate.trim_start_matches("finale/");
    let is = |part: &str| name.contains(part);
    if is("dawn") {
        climate(Sky::Pollen, (1.0, 0.87, 0.5), (1.0, 0.82, 0.5), false)
    } else if is("ash") || is("caldera") {
        climate(Sky::Embers, (1.0, 0.5, 0.16), (1.0, 0.42, 0.14), false)
    } else if is("petal") || is("lotus") {
        climate(
            Sky::Petals,
            (1.0, 0.62, 0.74),
            (1.0, 0.55, 0.7),
            is("lotus"),
        )
    } else if is("froz") || is("frost") || is("white_court") {
        climate(Sky::Snow, (0.9, 0.96, 1.0), (0.6, 0.88, 1.0), true)
    } else if is("storm") {
        climate(Sky::Rain, (0.72, 0.94, 0.92), (0.4, 0.95, 0.88), true)
    } else if is("tempest") || is("ghost_deck") {
        climate(Sky::Rain, (0.7, 0.84, 1.0), (0.55, 0.78, 1.0), true)
    } else if is("black_moon") {
        climate(Sky::Feathers, (0.1, 0.07, 0.16), (0.72, 0.6, 1.0), false)
    } else if is("sun") {
        climate(Sky::Embers, (1.0, 0.76, 0.3), (1.0, 0.72, 0.25), true)
    } else if is("void") {
        climate(Sky::Motes, (0.35, 0.95, 1.0), (0.2, 0.9, 1.0), true)
    } else {
        climate(
            Sky::Motes,
            (1.0, 0.2, 0.28),
            (1.0, 0.24, 0.3),
            is("moon") || is("throne") || is("crown"),
        )
    }
}

struct Speck {
    x: f32,
    y: f32,
    size: f32,
    turn: f32,
    glow: f32,
}

fn speck(sky: Sky, i: usize, t: f32, view: &View, depth: f32) -> Speck {
    let seed = i as f32 + depth * 100.0;
    let (a, b, c) = (hash(seed), hash(seed + 3.1), hash(seed + 6.7));
    let (fall, wind, sway) = match sky {
        Sky::Embers => (-70.0 - 90.0 * c, 26.0, 26.0),
        Sky::Petals => (62.0 + 44.0 * c, 58.0, 46.0),
        Sky::Snow => (74.0 + 60.0 * c, -34.0, 30.0),
        Sky::Rain => (1250.0 + 380.0 * c, -330.0, 0.0),
        Sky::Motes => (-24.0 - 34.0 * c, 0.0, 34.0),
        Sky::Feathers => (44.0 + 26.0 * c, 20.0, 74.0),
        Sky::Pollen => (-13.0 - 16.0 * c, 15.0, 24.0),
    };
    let parallax = depth * view.zoom;
    let x = a * SPAN.0 + t * wind * depth + (t * (0.6 + c) + seed).sin() * sway - view.x * parallax;
    let y = b * SPAN.1 + t * fall * depth - view.y * parallax;
    Speck {
        x: x.rem_euclid(SPAN.0) - 120.0,
        y: y.rem_euclid(SPAN.1) - 80.0,
        size: (2.2 + 3.2 * c) * depth * (0.7 + 0.3 * view.zoom),
        turn: t * (0.8 + 1.6 * a) + seed,
        glow: 0.55 + 0.45 * (t * (1.5 + b * 3.0) + seed).sin(),
    }
}

fn blade(ui: &Ui, speck: &Speck, long: f32, wide: f32, color: Color) {
    let at = vec2(ui.x(speck.x), ui.y(speck.y));
    let along = vec2(speck.turn.cos(), speck.turn.sin()) * (speck.size * long * ui.s);
    let across = vec2(-speck.turn.sin(), speck.turn.cos())
        * (speck.size * wide * (0.35 + 0.65 * speck.glow.abs()) * ui.s);
    ui.quad([at + along, at + across, at - along, at - across], color);
}

fn dot(ui: &Ui, speck: &Speck, color: Color, halo: f32) {
    let (x, y, r) = (ui.x(speck.x), ui.y(speck.y), speck.size * ui.s);
    if halo > 0.0 {
        draw_ellipse_segments(
            x,
            y,
            r * 3.4,
            r * 3.4,
            0.0,
            20,
            Color::new(color.r, color.g, color.b, color.a * halo),
        );
    }
    draw_ellipse_segments(x, y, r, r, 0.0, 12, color);
}

fn draw_speck(ui: &Ui, sky: Sky, speck: &Speck, color: Color, front: bool) {
    let tone = |a: f32| Color::new(color.r, color.g, color.b, a);
    let near = if front { 0.6 } else { 1.0 };
    match sky {
        Sky::Embers | Sky::Motes => dot(ui, speck, tone(0.75 * speck.glow.max(0.1) * near), 0.16),
        Sky::Pollen => dot(ui, speck, tone(0.6 * speck.glow.max(0.1) * near), 0.2),
        Sky::Snow => dot(ui, speck, tone(0.72 * near), 0.0),
        Sky::Petals => blade(ui, speck, 2.4, 1.5, tone(0.82 * near)),
        Sky::Feathers => blade(ui, speck, 5.0, 1.1, tone(0.88 * near)),
        Sky::Rain => {
            let (x, y) = (ui.x(speck.x), ui.y(speck.y));
            draw_line(
                x,
                y,
                x - speck.size * 3.4 * ui.s,
                y + speck.size * 13.0 * ui.s,
                1.4 * ui.s,
                tone(0.42 * near),
            );
        }
    }
}

pub(super) fn behind(ui: &Ui, climate: &Climate, view: &View) {
    layer(ui, climate, view, false);
}

pub(super) fn in_front(ui: &Ui, climate: &Climate, view: &View) {
    layer(ui, climate, view, true);
    if climate.sky == Sky::Rain && !crate::tweaks::current().flash_reduced() {
        let beat = ui.t.rem_euclid(5.3);
        let light = (1.0 - beat / 0.45).max(0.0)
            * if beat < 0.09 || beat > 0.15 {
                1.0
            } else {
                0.25
            };
        ui.rect(0.0, 0.0, VW, VH, Color::new(0.75, 0.86, 1.0, 0.16 * light));
    }
}

fn layer(ui: &Ui, climate: &Climate, view: &View, front: bool) {
    let calm = crate::tweaks::current().reduce_motion;
    if calm && front {
        return;
    }
    let t = if calm { 0.0 } else { ui.t };
    let busy = if climate.sky == Sky::Rain { 2 } else { 1 };
    let (count, depth) = if front {
        (FRONT * busy, 2.3)
    } else {
        (BACK * busy, 0.8)
    };
    for i in 0..count {
        draw_speck(
            ui,
            climate.sky,
            &speck(climate.sky, i, t, view, depth),
            climate.color,
            front,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::plates;
    use super::*;

    #[test]
    fn the_arenas_bring_every_kind_of_weather_and_every_dawn_is_golden() {
        let skies: Vec<Sky> = crate::boss::FINAL_BOSSES
            .iter()
            .map(|boss| of(plates::set(boss).arena[0]).sky)
            .collect();
        for sky in [
            Sky::Embers,
            Sky::Petals,
            Sky::Snow,
            Sky::Rain,
            Sky::Feathers,
            Sky::Motes,
        ] {
            assert!(skies.contains(&sky), "{sky:?}");
        }
        for boss in crate::boss::FINAL_BOSSES {
            assert_eq!(of(plates::set(boss).dawn).sky, Sky::Pollen);
        }
    }

    #[test]
    fn the_weather_never_leaves_an_empty_sky() {
        let view = View {
            x: 640.0,
            y: 360.0,
            zoom: 1.4,
        };
        for sky in [
            Sky::Embers,
            Sky::Petals,
            Sky::Snow,
            Sky::Rain,
            Sky::Motes,
            Sky::Feathers,
            Sky::Pollen,
        ] {
            for t in [0.0, 7.3, 900.0] {
                let seen = (0..BACK)
                    .map(|i| speck(sky, i, t, &view, 0.8))
                    .filter(|s| (0.0..VW).contains(&s.x) && (0.0..VH).contains(&s.y))
                    .count();
                assert!(seen > BACK / 2, "{sky:?} at {t}: {seen}");
            }
        }
    }
}
