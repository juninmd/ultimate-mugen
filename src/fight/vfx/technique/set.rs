use super::casting::Actor;
use crate::fight::vfx::awakening::pen::{Pen, Rgb};
use crate::gfx::*;
use crate::render::{Gfx, PlacedSprite};
use crate::ui::{Ui, VH, VW};

pub(super) const MIDDLE: f32 = VW / 2.0;
pub(super) const FLOOR: f32 = 620.0;

pub(super) struct Set<'a> {
    pub ui: &'a Ui,
    pub g: &'a mut Gfx,
    pub t: f32,
    pub length: f32,
    pub dir: f32,
    pub calm: bool,
    pub soft_flash: bool,
    pub quake: f32,
    pub star: &'a Actor,
    pub before: Option<&'a Actor>,
    pub foe: Option<&'a Actor>,
    pub crimson: bool,
}

pub(super) struct Stand {
    pub phase: f32,
    pub at: Vec2,
    pub tall: f32,
    pub turned: bool,
}

pub(super) fn paint(c: Rgb, a: f32) -> Color {
    Color::new(c[0], c[1], c[2], a.clamp(0.0, 1.0))
}

pub(super) fn ramp(t: f32, from: f32, to: f32) -> f32 {
    let k = ((t - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

pub(super) fn bump(t: f32, at: f32, wide: f32) -> f32 {
    (1.0 - ((t - at) / wide).abs()).clamp(0.0, 1.0)
}

impl Set<'_> {
    fn jolt(&self) -> Vec2 {
        if self.calm || self.quake <= 0.0 {
            return Vec2::ZERO;
        }
        vec2(
            (self.t * 91.0).sin() + (self.t * 57.0).cos(),
            (self.t * 77.0).cos(),
        ) * self.quake
    }

    pub fn half_wide(&self) -> f32 {
        screen_width() * 0.5 / self.ui.s + 12.0
    }

    fn reach_up(&self) -> f32 {
        self.ui.oy / self.ui.s + 12.0
    }

    fn screen(&self, at: Vec2) -> Vec2 {
        let at = at + self.jolt();
        vec2(self.ui.x(MIDDLE + self.dir * at.x), self.ui.y(at.y))
    }

    pub fn pen(&self, fade: f32) -> Pen {
        Pen::facing(
            self.screen(Vec2::ZERO),
            vec2(self.dir, 1.0) * self.ui.s,
            fade,
        )
    }

    pub fn light(&self, fade: f32, draw: impl FnOnce(&mut Pen)) {
        self.with(Blend::Add, fade, draw);
    }

    pub fn ink(&self, fade: f32, draw: impl FnOnce(&mut Pen)) {
        self.with(Blend::Alpha, fade, draw);
    }

    fn with(&self, blend: Blend, fade: f32, draw: impl FnOnce(&mut Pen)) {
        if fade <= 0.0 {
            return;
        }
        let mut pen = self.pen(fade);
        draw(&mut pen);
        set_blend(blend);
        pen.flush();
        set_blend(Blend::Alpha);
    }

    pub fn sky(&self, top: Rgb, middle: Rgb, bottom: Rgb) {
        let (wide, up) = (self.half_wide() + 20.0, self.reach_up() + 20.0);
        self.ink(1.0, |pen| {
            for (y0, y1, a, b) in [
                (-up, VH * 0.55, top, middle),
                (VH * 0.55, VH + up, middle, bottom),
            ] {
                pen.quad(
                    [
                        vec2(-wide, y0),
                        vec2(wide, y0),
                        vec2(wide, y1),
                        vec2(-wide, y1),
                    ],
                    [a, a, b, b],
                    [1.0; 4],
                );
            }
        });
    }

    pub fn veil(&self, color: Rgb, alpha: f32) {
        let (wide, up) = (self.half_wide() + 20.0, self.reach_up() + 20.0);
        self.ink(alpha, |pen| {
            pen.quad(
                [
                    vec2(-wide, -up),
                    vec2(wide, -up),
                    vec2(wide, VH + up),
                    vec2(-wide, VH + up),
                ],
                [color; 4],
                [1.0; 4],
            )
        });
    }

    pub fn flash(&self, at: f32, secs: f32, color: Rgb) {
        let since = self.t - at;
        if since < 0.0 {
            return;
        }
        let peak = if self.soft_flash { 0.18 } else { 0.85 };
        self.veil(color, peak * (1.0 - since / secs).clamp(0.0, 1.0).powi(2));
    }

    pub fn place(&mut self, actor: &Actor, stand: &Stand) -> Option<PlacedSprite> {
        let feet = self.screen(stand.at);
        let flip = (self.dir < 0.0) != stand.turned;
        actor.place(self.g, stand.phase, feet, stand.tall * self.ui.s, flip)
    }

    fn bounds(&mut self, actor: &Actor, stand: &Stand) -> Option<[Vec2; 2]> {
        let sprite = self.place(actor, stand)?;
        let (s, jolt) = (self.ui.s, self.jolt());
        let x = |screen: f32| ((screen - self.ui.x(0.0)) / s - MIDDLE) * self.dir - jolt.x;
        let y = |screen: f32| (screen - self.ui.y(0.0)) / s - jolt.y;
        let (a, b) = (x(sprite.at.x), x(sprite.at.x + sprite.size.x));
        Some([
            vec2(a.min(b), y(sprite.at.y)),
            vec2(a.max(b), y(sprite.at.y + sprite.size.y)),
        ])
    }

    pub fn close_up(&mut self, actor: &Actor, stand: Stand, room: f32) -> (Stand, Vec2) {
        let Some([low, high]) = self.bounds(actor, &stand) else {
            return (stand, vec2(0.0, 300.0));
        };
        let shift = stand.at - vec2((low.x + high.x) * 0.5, low.y - room);
        let tip = vec2(
            (high.x - low.x) * 0.5 + stand.at.x,
            room + (high.y - low.y) * 0.3,
        );
        (
            Stand {
                at: stand.at + shift,
                ..stand
            },
            tip,
        )
    }

    pub fn show(&mut self, actor: &Actor, stand: &Stand, tint: Color, rim: Option<(Rgb, f32)>) {
        let Some(sprite) = self.place(actor, stand) else {
            return;
        };
        if let Some((color, alpha)) = rim {
            sprite.contour(stand.tall * 0.011 * self.ui.s, paint(color, alpha));
        }
        sprite.draw(tint);
    }

    pub fn shape(&mut self, actor: &Actor, stand: &Stand, color: Color) {
        if let Some(sprite) = self.place(actor, stand) {
            sprite.silhouette(0.0, 0.0, color);
        }
    }

    pub fn shadow(&self, at: Vec2, wide: f32) {
        self.ink(1.0, |pen| {
            pen.disc(at, vec2(wide, wide * 0.16), [[0.0; 3]; 2], [0.55, 0.0])
        });
    }
}
