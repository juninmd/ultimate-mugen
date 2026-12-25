use super::aura_anchor::AuraAnchor;
use super::{quality, Vfx};
use crate::gfx::*;
use pen::{Pen, Rgb};
use ume_engine::awakening::AwakeningLook;
use ume_engine::fighter::Fighter;
use ume_engine::potential::PotentialLevel;

mod aura;
mod burst;
mod emblem;
mod eruption;
mod motes;
mod pen;
mod perk;
mod pieces;

pub(super) use perk::perk_line;

const ENTRANCE_TICKS: f32 = 85.0;
const SETTLE_TICKS: f32 = 60.0;
const EMBLEM_REST: f32 = 0.5;
const BODY: f32 = 80.0;

struct Scene {
    t: f32,
    k: f32,
    grow: f32,
    h: f32,
    form: u8,
    facing: f32,
    main: Rgb,
    accent: Rgb,
    front: bool,
}

impl Scene {
    fn chest(&self) -> Vec2 {
        vec2(0.0, -self.h * 0.55)
    }

    fn halo(&self) -> Vec2 {
        vec2(0.0, -self.h * 0.72)
    }

    fn radius(&self) -> f32 {
        self.h * 0.42 * self.k * (0.35 + 0.65 * self.grow)
    }

    fn count(&self, n: usize) -> usize {
        quality::count(n)
    }
}

fn unit(color: [u8; 3]) -> Rgb {
    color.map(|channel| f32::from(channel) / 255.0)
}

fn stage_of(f: &Fighter) -> u8 {
    let gifted = match f.potential.level {
        PotentialLevel::Idle => 0,
        PotentialLevel::Potential => 1,
        PotentialLevel::Fury => 2,
    };
    (f.form + gifted).min(3)
}

pub(super) fn look_of(f: &Fighter) -> Option<AwakeningLook> {
    f.awakening_look().filter(|_| f.form > 0)
}

pub(super) fn color_of(f: &Fighter) -> Option<Rgb> {
    look_of(f).map(|look| unit(look.color))
}

fn standing_height(f: &Fighter) -> f32 {
    let def = &f.anim_def;
    let drawn = def.anims.get(&0).and_then(|idle| idle.frames.first()).and_then(|frame| def.sprites.get(&(frame.group, frame.index)));
    let height = drawn.map_or(0.0, |sprite| sprite.axis_y * sprite.scale * def.scale_y * f.lscl);
    let known = f.def.c("size.height", 60.0) as f32;
    height.clamp(known * 0.8, known * 2.4)
}

pub(crate) fn draw_emblem(center: Vec2, [radius, reach]: [f32; 2], look: &AwakeningLook, form: u8, clock: f32, fade: f32) {
    let Some(emblem) = look.emblem else { return };
    let scene = Scene { t: clock, k: 1.0, grow: 1.0, h: BODY, form, facing: 1.0, main: unit(look.color), accent: unit(look.accent), front: false };
    let scale = radius / scene.radius();
    let mut pen = Pen::new(center - scene.halo() * scale, scale, fade);
    emblem::draw(&mut pen, &scene, emblem);
    pen.keep_within(center, reach);
    pen.flush();
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

impl Vfx {
    pub(super) fn draw_awakening(&self, tp: &dyn Fn(f32, f32) -> Vec2, scale: f32, f: &Fighter, at: AuraAnchor, front: bool) {
        let Some(look) = look_of(f) else { return };
        let ticks = f.form_time as f32;
        let settled = ((ticks - ENTRANCE_TICKS) / SETTLE_TICKS).clamp(0.0, 1.0);
        let form = stage_of(f);
        let scene = Scene {
            t: self.clock,
            k: 0.92 + 0.1 * f32::from(form),
            grow: ease_out(ticks / 40.0),
            h: BODY,
            form,
            facing: f.facing,
            main: unit(look.color),
            accent: unit(look.accent),
            front,
        };
        let origin = tp(at.x, at.y);
        let scale = scale * standing_height(f) / BODY;
        if let Some(emblem) = look.emblem {
            let rest = if front { 0.8 } else { EMBLEM_REST };
            let mut pen = Pen::new(origin, scale, 1.0 + (rest - 1.0) * settled);
            emblem::draw(&mut pen, &scene, emblem);
            pen.flush();
        }
        let mut pen = Pen::new(origin, scale, 1.0 - 0.2 * settled);
        if ticks < ENTRANCE_TICKS && !front {
            eruption::draw(&mut pen, &scene, look.aura, ticks / ENTRANCE_TICKS);
        }
        aura::draw(&mut pen, &scene, look.aura);
        pen.flush();
    }
}
