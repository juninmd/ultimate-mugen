use crate::app::{opaque_box, opaque_box_above};
use crate::gfx::*;
use crate::render::{Gfx, SpriteTex};
use crate::vfx::{awakened_tint, color_as};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::chardef::{CharDef, Sprite};
use ume_engine::fighter::Fighter;
use ume_engine::form_wheel::Choice;
use ume_engine::matchs::Match;

const STRIPS: usize = 26;
const BUST_SHARE: f32 = 0.52;
const HEAD_SHARE: f32 = 0.25;
const MOST_LEAN: f32 = 0.7;
const LEAST_FRONT: f32 = 0.3;
const MOST_FRONT: f32 = 0.85;
const HEADROOM: f32 = 0.05;
const GLOW_SHARE: f32 = 0.055;
const CACHE: usize = 64;

type Key = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    center: Vec2,
    half: f32,
    size: Vec2,
}

thread_local! {
    static WINDOWS: RefCell<HashMap<(u64, u32, u32), Window>> = RefCell::new(HashMap::new());
}

pub(super) struct Bust {
    texture: SpriteTex,
    window: Window,
    texel: Vec2,
    glow: Option<[f32; 3]>,
    tint: Color,
}

fn idle_of(def: &CharDef, form: u8) -> Option<Key> {
    let frame = def
        .anims
        .get(&0)
        .and_then(|idle| idle.frames.first())
        .map(|frame| (frame.group, frame.index));
    let dressed = |(group, index): Key| {
        let worn = [(1 + i32::from(form), index), (2, index)];
        worn.into_iter()
            .find(|key| form > 0 && group == 1 && def.sprites.contains_key(key))
            .unwrap_or((group, index))
    };
    frame.map(dressed)
}

fn window_of(def: &CharDef, key: Key, sprite: &Sprite) -> Option<Window> {
    let photo = sprite
        .image
        .as_ref()
        .map(|image| (image.id, image.w, image.h));
    let id = photo.or_else(|| {
        def.indexed
            .get(&key)
            .map(|ix| (ix.pixels.id() as u64, ix.w, ix.h))
    })?;
    if let Some(window) = WINDOWS.with(|windows| windows.borrow().get(&id).copied()) {
        return Some(window);
    }
    let (x, y, w, h) = opaque_box(def, key, sprite);
    let half = (h * BUST_SHARE / 2.0).max(1.0);
    let (head_x, _, head_w, _) = opaque_box_above(def, key, sprite, y + h * HEAD_SHARE);
    let front = head_x + head_w - sprite.axis_x;
    let lean = front.clamp(half * LEAST_FRONT, half * MOST_FRONT);
    let lean = (front - lean).clamp(-half * MOST_LEAN, half * MOST_LEAN);
    let middle = (sprite.axis_x + lean).clamp(x + w * 0.2, x + w * 0.8);
    let window = Window {
        center: vec2(middle, y + half * (1.0 - HEADROOM)),
        half,
        size: vec2(sprite.width, sprite.height),
    };
    WINDOWS.with(|windows| {
        let mut windows = windows.borrow_mut();
        if windows.len() >= CACHE {
            windows.clear();
        }
        windows.insert(id, window);
    });
    Some(window)
}

fn strip(window: &Window, index: usize, radius: f32, mirror: bool) -> Option<(Rect, Rect)> {
    let step = 2.0 / STRIPS as f32;
    let (top, bottom) = (index as f32 * step - 1.0, (index + 1) as f32 * step - 1.0);
    let chord = (1.0 - ((top + bottom) / 2.0).powi(2)).max(0.0).sqrt();
    let flip = if mirror { -1.0 } else { 1.0 };
    let edge = |x: f32| (x * window.half + window.center.x).clamp(0.0, window.size.x);
    let (left, right) = (edge(-chord), edge(chord));
    let (up, down) = (
        (top * window.half + window.center.y).clamp(0.0, window.size.y),
        (bottom * window.half + window.center.y).clamp(0.0, window.size.y),
    );
    if right - left < 0.01 || down - up < 0.01 {
        return None;
    }
    let k = radius / window.half;
    let (a, b) = (
        (left - window.center.x) * k * flip,
        (right - window.center.x) * k * flip,
    );
    let shown = Rect::new(
        a.min(b),
        (up - window.center.y) * k,
        (b - a).abs(),
        (down - up) * k,
    );
    Some((Rect::new(left, up, right - left, down - up), shown))
}

fn portrait(g: &mut Gfx, def: &Arc<CharDef>) -> Option<(SpriteTex, Window, Vec2)> {
    let (_, image, _) = crate::model3d::hud_portrait(def).or_else(|| def.portrait_pick())?;
    let size = vec2(image.w as f32, image.h as f32);
    let window = Window {
        center: size / 2.0,
        half: size.x.min(size.y) / 2.0,
        size,
    };
    Some((
        SpriteTex::Rgba(g.texture(&image, false)),
        window,
        vec2(1.0, 1.0),
    ))
}

fn picture(
    g: &mut Gfx,
    m: &Match,
    i: usize,
    def: &Arc<CharDef>,
    form: u8,
) -> Option<(SpriteTex, Window, Vec2)> {
    if crate::model3d::is_3d(&def.id) {
        let face = crate::model3d::face_of_form(&def.id, form);
        let shot =
            face.and_then(|face| Some((face.image.clone()?, window_of(def, (0, 0), &face)?)));
        return shot
            .map(|(image, window)| {
                (
                    SpriteTex::Rgba(g.texture(&image, false)),
                    window,
                    vec2(1.0, 1.0),
                )
            })
            .or_else(|| portrait(g, def));
    }
    let sprite =
        idle_of(def, form).and_then(|key| def.sprites.get(&key).map(|sprite| (key, sprite)));
    let Some((key, sprite)) = sprite else {
        return portrait(g, def);
    };
    let window = window_of(def, key, sprite)?;
    let texels = def
        .indexed
        .get(&key)
        .map(|ix| (ix.w, ix.h))
        .or_else(|| sprite.image.as_ref().map(|image| (image.w, image.h)))?;
    let texture = g.sprite_tex_for(def, key, sprite, &m.colors_of_form(i, form))?;
    Some((
        texture,
        window,
        vec2(
            texels.0 as f32 / window.size.x.max(1.0),
            texels.1 as f32 / window.size.y.max(1.0),
        ),
    ))
}

impl Bust {
    pub(super) fn of(g: &mut Gfx, m: &Match, f: &Fighter, choice: Choice) -> Option<Bust> {
        let i = m.idx(f.id)?;
        let form = match choice {
            Choice::Form(form) => form,
            _ => f.form,
        };
        let def = m.costume_of_form(i, form);
        let (texture, window, texel) = picture(g, m, i, &def, form)?;
        let glow = (form > 0).then(|| color_as(f, &def, form));
        Some(Bust {
            texture,
            window,
            texel,
            glow,
            tint: glow.map_or(WHITE, |color| awakened_tint(color, 1.0)),
        })
    }

    pub(super) fn draw(&self, center: Vec2, radius: f32, mirror: bool, tone: Color) {
        let tint = Color::new(
            self.tint.r * tone.r,
            self.tint.g * tone.g,
            self.tint.b * tone.b,
            1.0,
        );
        self.pass(center, radius, mirror, tint, vec2(0.0, 0.0));
    }

    pub(super) fn draw_glow(&self, center: Vec2, radius: f32, mirror: bool, strength: f32) {
        let Some([r, g, b]) = self.glow else { return };
        let far = self.window.half * GLOW_SHARE;
        set_blend(GfxBlend::Add);
        for shift in [
            vec2(-far, 0.0),
            vec2(far, 0.0),
            vec2(0.0, -far),
            vec2(0.0, far),
        ] {
            self.pass(center, radius, mirror, Color::new(r, g, b, strength), shift);
        }
        set_blend(GfxBlend::Alpha);
    }

    fn pass(&self, center: Vec2, radius: f32, mirror: bool, tint: Color, shift: Vec2) {
        let (window, texel) = (
            Window {
                center: self.window.center + shift,
                ..self.window
            },
            self.texel,
        );
        for (source, shown) in (0..STRIPS).filter_map(|index| strip(&window, index, radius, mirror))
        {
            let params = DrawTextureParams {
                source: Some(Rect::new(
                    source.x * texel.x,
                    source.y * texel.y,
                    source.w * texel.x,
                    source.h * texel.y,
                )),
                dest_size: Some(vec2(shown.w, shown.h)),
                flip_x: mirror,
                ..Default::default()
            };
            self.texture
                .draw(center.x + shown.x, center.y + shown.y, tint, params);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> Window {
        Window {
            center: vec2(50.0, 20.0),
            half: 30.0,
            size: vec2(100.0, 200.0),
        }
    }

    #[test]
    fn the_picture_stays_inside_the_circle_and_inside_the_sprite() {
        for mirror in [false, true] {
            for (source, shown) in
                (0..STRIPS).filter_map(|index| strip(&window(), index, 60.0, mirror))
            {
                assert!(
                    source.x >= 0.0 && source.x + source.w <= 100.0 && source.y >= 0.0,
                    "{source:?}"
                );
                let middle = shown.y + shown.h / 2.0;
                assert!(
                    shown.x.abs().max((shown.x + shown.w).abs()).hypot(middle) <= 60.0 + 0.1,
                    "{shown:?}"
                );
            }
        }
    }

    #[test]
    fn mirroring_swaps_the_sides_of_an_off_centre_window() {
        let window = Window {
            center: vec2(10.0, 50.0),
            ..window()
        };
        let (_, plain) = strip(&window, STRIPS / 2, 60.0, false).unwrap();
        let (_, mirrored) = strip(&window, STRIPS / 2, 60.0, true).unwrap();
        assert!((plain.x + mirrored.x + mirrored.w).abs() < 1e-3);
    }
}
