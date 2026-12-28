use super::super::catalog::Thing;
use super::wets;
use crate::gfx::*;
use crate::story::objects_art::View;
use ume_engine::stage_objects::{Course, Danger, DOWNED_TICKS};

const WATER: [f32; 3] = [0.16, 0.24, 0.4];
const SHINE: [f32; 3] = [0.72, 0.86, 1.0];
const FLAT: f32 = 0.24;
const HOP: f32 = 34.0;
const TURN: f32 = 1.5;
const BLINK_TICKS: i32 = 20;
const RIPPLE_TICKS: f32 = 48.0;

fn fallen(danger: &Danger) -> f32 {
    if danger.is_standing() {
        return 0.0;
    }
    1.0 - danger.downed as f32 / DOWNED_TICKS as f32
}

pub(crate) fn tumble(danger: &Danger) -> f32 {
    let way = match danger.course {
        Course::Rolls { speed, .. } => speed.signum(),
        Course::Falls => 1.0,
    };
    -way * TURN * (fallen(danger) * 2.6).min(1.0)
}

pub(crate) fn bounce(danger: &Danger) -> f32 {
    let t = (fallen(danger) * 1.7).min(1.0);
    HOP * 4.0 * t * (1.0 - t)
}

pub(crate) fn blink(danger: &Danger) -> f32 {
    let ending = !danger.is_standing() && danger.downed < BLINK_TICKS;
    if ending && (danger.downed / 3) % 2 == 0 {
        0.15
    } else {
        1.0
    }
}

pub(crate) fn cell_of(danger: &Danger, thing: &Thing) -> f32 {
    let frames = thing.frames.max(1);
    let landed = danger.course == Course::Falls && danger.warn == 0;
    let cell = match danger.course {
        Course::Falls => usize::from(landed && frames > 1),
        _ if danger.hold > 0 && thing.speed > 0.0 => 0,
        _ => (danger.age.max(0) as f32 * thing.fps / 60.0) as usize % frames,
    };
    cell as f32
}

pub(crate) fn draw_puddles(view: &View) {
    let time = view.m.game_time as f32;
    let s = view.g.view_scale;
    for zone in view.m.objects.zones.iter().filter(|zone| wets(zone)) {
        if !view.on_screen(zone.x, zone.half_width) {
            continue;
        }
        let at = view.point(zone.x, zone.lane);
        let grown = (zone.tick as f32 / 120.0).min(1.0);
        let wide = zone.half_width * s * grown;
        let water = Color::new(WATER[0], WATER[1], WATER[2], 0.5);
        let shine = |alpha: f32| Color::new(SHINE[0], SHINE[1], SHINE[2], alpha);
        draw_ellipse(at.x, at.y, wide, wide * FLAT, 0.0, water);
        draw_ellipse(
            at.x - wide * 0.55,
            at.y + wide * 0.09,
            wide * 0.6,
            wide * 0.13,
            0.0,
            water,
        );
        draw_ellipse(
            at.x + wide * 0.2,
            at.y - wide * 0.07,
            wide * 0.5,
            wide * 0.05,
            0.0,
            shine(0.28),
        );
        for drop in 0..3 {
            let phase = ((time + drop as f32 * 17.0) / RIPPLE_TICKS).fract();
            let x = at.x + (drop as f32 - 1.0) * wide * 0.5;
            let radius = wide * 0.24 * phase;
            draw_ellipse(
                x,
                at.y,
                radius,
                radius * FLAT,
                0.0,
                shine(0.3 * (1.0 - phase)),
            );
        }
    }
}
