use super::placement::{Placement, Pose};
use super::{projector, Gfx, PlacedSprite, SpriteTex};
use crate::gfx::*;
use crate::ui::Ui;
use ume_engine::chardef::{CharDef, Sprite};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const FAR_APART: f32 = 0.35;
const SEEN: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Body {
    left: f32,
    top: f32,
    w: f32,
    h: f32,
}

struct Cutout {
    tex: SpriteTex,
    body: Body,
    flip: bool,
}

pub struct Still {
    winner: Cutout,
    loser: Cutout,
    frame: Body,
}

fn joined(a: Body, b: Body) -> Body {
    let (left, top) = (a.left.min(b.left), a.top.min(b.top));
    let (right, bottom) = ((a.left + a.w).max(b.left + b.w), (a.top + a.h).max(b.top + b.h));
    Body { left, top, w: right - left, h: bottom - top }
}

fn brought_near(winner: Body, loser: Body) -> Body {
    let room = (winner.w + loser.w) * 0.5 * FAR_APART;
    let after = loser.left - (winner.left + winner.w);
    let before = winner.left - (loser.left + loser.w);
    let hidden = (winner.left + winner.w).min(loser.left + loser.w) - winner.left.max(loser.left) - loser.w * (1.0 - SEEN);
    let ahead = if loser.left + loser.w * 0.5 >= winner.left + winner.w * 0.5 { 1.0 } else { -1.0 };
    let shift = if after > room { room - after } else if before > room { before - room } else { hidden.max(0.0) * ahead };
    Body { left: loser.left + shift, ..loser }
}

fn own_pixels(g: &mut Gfx, def: &CharDef, key: (i32, i32), sprite: &Sprite, fighter: &Fighter) -> Option<SpriteTex> {
    if let Some(indexed) = def.indexed.get(&key).filter(|indexed| indexed.w > 0 && indexed.h > 0) {
        let remapped = if fighter.remap.is_empty() { None } else { def.remap_palette(key, &fighter.remap) };
        if let Some(palette) = remapped.or(indexed.palette.as_ref()) {
            let palette = g.palette(palette);
            let pixels = indexed.pixels.read();
            return Some(SpriteTex::Indexed(IndexedTexture::new(indexed.w, indexed.h, move || pixels.clone()), palette));
        }
    }
    let image = sprite.image.as_ref()?;
    Some(SpriteTex::Rgba(Texture2D::from_rgba_shared(image.w as u16, image.h as u16, image.rgba().clone())))
}

fn cut_out(g: &mut Gfx, m: &Match, fighter: &Fighter) -> Option<Cutout> {
    let mut frame = projector::shown_frame(m, fighter)?;
    let def = fighter.sprite_def();
    if fighter.form > 0 && frame.group == 1 {
        let group = 1 + fighter.form as i32;
        frame.group = [group, 2, 1].into_iter().find(|&group| def.sprites.contains_key(&(group, frame.index)))?;
    }
    let key = (frame.group, frame.index);
    let sprite = def.sprites.get(&key)?;
    let pose = Pose { x: fighter.pos.x, y: fighter.pos.y, facing: fighter.facing, lscl: fighter.lscl, scale: fighter.sprite_scale(), vflip: false, explod: false };
    let place = Placement::new(m, def, sprite, &frame, &pose, [0.0, 0.0]);
    let tex = own_pixels(g, def, key, sprite, fighter)?;
    let body = Body { left: place.left.min(place.left + place.w), top: place.top, w: place.w.abs(), h: place.h.abs() };
    (body.w >= 1.0 && body.h >= 1.0).then_some(Cutout { tex, body, flip: place.flip })
}

impl Still {
    pub fn of_knockout(g: &mut Gfx, m: &Match) -> Option<Still> {
        let fallen = m.roots().find(|f| f.side == 1 && !f.alive)?;
        let away = |f: &Fighter| (f.pos.x - fallen.pos.x).abs();
        let standing = m.roots().filter(|f| f.side == 0 && f.alive).min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let winner = cut_out(g, m, standing)?;
        let mut loser = cut_out(g, m, fallen)?;
        loser.body = brought_near(winner.body, loser.body);
        let frame = joined(winner.body, loser.body);
        Some(Still { winner, loser, frame })
    }

    pub fn impact(&self, area: Rect) -> (f32, f32) {
        let (k, dx, dy) = self.fit(area);
        let near = |a: Body, b: Body| (a.left.max(b.left) + (a.left + a.w).min(b.left + b.w)) * 0.5;
        let y = self.loser.body.top + self.loser.body.h * 0.42;
        (near(self.winner.body, self.loser.body) * k + dx, y * k + dy)
    }

    fn fit(&self, area: Rect) -> (f32, f32, f32) {
        let k = (area.w / self.frame.w).min(area.h / self.frame.h);
        let dx = area.x + (area.w - self.frame.w * k) * 0.5 - self.frame.left * k;
        let dy = area.y + area.h - (self.frame.top + self.frame.h) * k;
        (k, dx, dy)
    }

    pub fn draw(&self, ui: &Ui, area: Rect, ink: f32) {
        let (k, dx, dy) = self.fit(area);
        let place = |cutout: &Cutout| PlacedSprite {
            tex: cutout.tex.clone(),
            at: vec2(ui.x(cutout.body.left * k + dx), ui.y(cutout.body.top * k + dy)),
            size: vec2(cutout.body.w * k * ui.s, cutout.body.h * k * ui.s),
            flip: cutout.flip,
        };
        let (loser, winner) = (place(&self.loser), place(&self.winner));
        loser.contour(ink * ui.s, crate::comic::INK);
        loser.draw(WHITE);
        winner.contour(ink * ui.s, crate::comic::INK);
        winner.draw(WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERO: Body = Body { left: 100.0, top: 200.0, w: 80.0, h: 120.0 };

    #[test]
    fn a_foe_beaten_from_across_the_stage_still_shares_the_picture() {
        for far in [Body { left: 900.0, ..HERO }, Body { left: -900.0, ..HERO }] {
            let near = brought_near(HERO, far);
            assert!(joined(HERO, near).w <= 80.0 * 2.0 + 80.0 * FAR_APART + 0.01);
            assert_eq!((near.left > HERO.left, near.top, near.w), (far.left > HERO.left, far.top, far.w));
        }
    }

    #[test]
    fn a_foe_beaten_at_arms_length_stays_where_it_was() {
        let close = Body { left: 170.0, ..HERO };
        assert_eq!(brought_near(HERO, close), close);
    }

    #[test]
    fn a_foe_hidden_behind_the_winner_steps_out_to_be_seen() {
        for (left, side) in [(110.0, 1.0), (90.0, -1.0)] {
            let shown = brought_near(HERO, Body { left, ..HERO });
            let uncovered = (shown.left - HERO.left) * side;
            assert!((uncovered - HERO.w * SEEN).abs() < 0.01, "{uncovered}");
        }
    }
}
