use super::*;
use crate::app::comic_cast::{Figure, Look};
use crate::comic::INK;
use crate::nemesis::Scar;

const HEAD_ROWS: f32 = 0.15;
const TORSO: (f32, f32) = (0.24, 0.5);
const NEAR_TORSO: f32 = 0.2;
const EYES: f32 = 0.115;
const FACE: f32 = 0.05;
const REACH: f32 = 0.1;
const OUTLINE: f32 = 4.0;
const FLESH: Color = Color::new(0.72, 0.06, 0.1, 1.0);
const RAW: Color = Color::new(1.0, 0.42, 0.38, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Head {
    pub x: f32,
    pub y: f32,
    pub half: f32,
}

fn head_in(w: usize, h: usize, solid: impl Fn(usize, usize) -> bool) -> Option<Head> {
    let top = (0..h).find(|&y| (0..w).any(|x| solid(x, y)))?;
    let bottom = (0..h).rev().find(|&y| (0..w).any(|x| solid(x, y)))?;
    let tall = (bottom - top + 1) as f32;
    let row = |share: f32| (top + (tall * share) as usize).min(h);
    let middle = |rows: std::ops::Range<usize>, keep: &dyn Fn(usize) -> bool| {
        let (mut sum, mut count) = (0usize, 0usize);
        for y in rows {
            for x in (0..w).filter(|&x| keep(x) && solid(x, y)) {
                sum += x;
                count += 1;
            }
        }
        (count > 0).then(|| sum as f32 / count as f32 + 0.5)
    };
    let torso = middle(row(TORSO.0)..row(TORSO.1), &|_| true)?;
    let near = |x: usize| (x as f32 + 0.5 - torso).abs() <= tall * NEAR_TORSO;
    let nape = middle(top..row(HEAD_ROWS), &near).unwrap_or(torso);
    let level = row(EYES);
    let front = (nape as usize..w)
        .take((tall * REACH) as usize)
        .take_while(|&x| solid(x, level))
        .last()
        .unwrap_or(nape as usize);
    let x = (front as f32 + 1.0 - tall * FACE).max(nape - tall * FACE);
    Some(Head {
        x,
        y: top as f32 + tall * EYES,
        half: tall * HEAD_ROWS * 0.5,
    })
}

fn head_of(def: &CharDef) -> Option<Head> {
    let frame = def.anims.get(&0)?.frames.first()?;
    let key = (frame.group, frame.index);
    let (sprite, image) = (def.sprites.get(&key)?, def.rgba_sprite(key)?);
    let (w, h) = (image.w as usize, image.h as usize);
    let pixels = image.rgba();
    let seen = head_in(w, h, |x, y| {
        pixels.get((y * w + x) * 4 + 3).is_some_and(|&a| a > 40)
    })?;
    let l = 320.0 / def.local_w;
    let k = sprite.scale * l * if w > 0 { sprite.width / w as f32 } else { 1.0 };
    let x = seen.x * k - sprite.axis_x * sprite.scale * l;
    Some(Head {
        x: if frame.flip_h { -x } else { x } + frame.x * l,
        y: seen.y * k - sprite.axis_y * sprite.scale * l + frame.y * l,
        half: seen.half * k,
    })
}

fn slash(ui: &Ui, from: (f32, f32), to: (f32, f32), wide: f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.01);
    let (nx, ny) = (-dy / long, dx / long);
    let blade = |half: f32, reach: f32, color: Color| {
        let (ex, ey) = (dx / long * reach, dy / long * reach);
        let at = |k: f32, side: f32| {
            vec2(
                ui.x(from.0 + dx * k + nx * half * side),
                ui.y(from.1 + dy * k + ny * half * side),
            )
        };
        let tip = |p: (f32, f32), way: f32| vec2(ui.x(p.0 + ex * way), ui.y(p.1 + ey * way));
        crate::poly::solid(
            &[
                tip(from, -1.0),
                at(0.3, 1.0),
                at(0.7, 1.0),
                tip(to, 1.0),
                at(0.7, -1.0),
                at(0.3, -1.0),
            ],
            color,
        );
    };
    blade(wide * 1.7, wide * 1.4, INK);
    blade(wide, 0.0, FLESH);
    blade(wide * 0.35, -wide * 1.5, RAW);
}

fn stitched(ui: &Ui, from: (f32, f32), to: (f32, f32), wide: f32) {
    slash(ui, from, to, wide);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.01);
    let (nx, ny) = (-dy / long * wide * 3.2, dx / long * wide * 3.2);
    for k in [0.25, 0.5, 0.75] {
        let (x, y) = (from.0 + dx * k, from.1 + dy * k);
        draw_line(
            ui.x(x - nx),
            ui.y(y - ny),
            ui.x(x + nx),
            ui.y(y + ny),
            wide * 0.8 * ui.s,
            INK,
        );
    }
}

pub(super) fn scar(ui: &Ui, (x, y): (f32, f32), r: f32, nemesis: &Nemesis, mirror: bool) {
    let way = if mirror { -1.0 } else { 1.0 };
    let at = |dx: f32, dy: f32| (x + dx * r * way, y + dy * r);
    let wide = (r * 0.09).max(1.1);
    match nemesis.scar {
        Scar::Eye => stitched(ui, at(0.12, -0.95), at(0.42, 0.85), wide),
        Scar::Cheek => {
            stitched(ui, at(-0.1, 0.05), at(0.75, 0.42), wide);
            slash(ui, at(0.0, 0.45), at(0.6, 0.72), wide * 0.8);
        }
        Scar::Cross => {
            stitched(ui, at(-0.25, -0.55), at(0.6, 0.35), wide);
            slash(ui, at(0.6, -0.6), at(-0.2, 0.4), wide);
        }
    }
    for extra in 1..nemesis.scars {
        let drop = 0.75 + 0.35 * f32::from(extra);
        slash(ui, at(-0.6, drop), at(0.35, drop + 0.3), wide * 0.9);
    }
}

pub(super) fn glare(ui: &Ui, (x, y): (f32, f32), r: f32, mirror: bool, t: f32) {
    let way = if mirror { -1.0 } else { 1.0 };
    let (cx, cy) = (ui.x(x + 0.28 * r * way), ui.y(y));
    let pulse = 0.8 + 0.2 * (t * 7.0).sin();
    for (reach, color) in [
        (0.62, Color::new(1.0, 0.1, 0.12, 0.35)),
        (0.34, Color::new(1.0, 0.2, 0.16, 0.8)),
        (0.14, WHITE),
    ] {
        let (long, short) = (reach * r * ui.s * pulse, reach * r * ui.s * 0.16);
        crate::poly::solid(
            &[
                vec2(cx - long * 1.7, cy),
                vec2(cx, cy - short),
                vec2(cx + long * 1.7, cy),
                vec2(cx, cy + short),
            ],
            color,
        );
        crate::poly::solid(
            &[
                vec2(cx, cy - long),
                vec2(cx + short, cy),
                vec2(cx, cy + long),
                vec2(cx - short, cy),
            ],
            color,
        );
    }
}

impl App {
    pub(super) fn nemesis_head(&mut self, def: &CharDef) -> Option<Head> {
        if let Some(known) = self.nemesis.heads.get(&def.id) {
            return *known;
        }
        let head = head_of(def);
        if head.is_some() {
            self.nemesis.heads.insert(def.id.clone(), head);
        }
        head
    }

    pub(super) fn nemesis_portrait(
        &mut self,
        who: usize,
        (cx, cy): (f32, f32),
        r: f32,
        nemesis: &Nemesis,
    ) {
        let Some(def) = self.comic_fighter(who, 0) else {
            return;
        };
        let Some(head) = self.nemesis_head(&def) else {
            let figure = Figure {
                who,
                pose: 0,
                x: cx,
                bottom: cy + r * 4.6,
                tall: r * 7.4,
                mirror: true,
                look: Look::Inked(WHITE),
            };
            return self.comic_figure(&figure, 0.0);
        };
        let k = r / head.half.max(0.5);
        if let Some(sprite) =
            self.place_char_k(&def, 0, 0.0, cx + head.x * k, cy - head.y * k, k, true)
        {
            sprite.contour(OUTLINE * self.ui.s, INK);
            sprite.draw(WHITE);
            scar(&self.ui, (cx, cy), r, nemesis, true);
        }
    }

    pub(super) fn nemesis_figure(&mut self, figure: &Figure, nemesis: &Nemesis, clock: f32) {
        self.comic_figure(figure, clock);
        let Some(def) = self.comic_fighter(figure.who, figure.pose) else {
            return;
        };
        let (x, y, k) = self.fit_char(
            &def,
            figure.x,
            figure.bottom,
            (f32::MAX, figure.tall),
            figure.mirror,
        );
        let Some(head) = self.nemesis_head(&def) else {
            return;
        };
        let way = if figure.mirror { -1.0 } else { 1.0 };
        let (at, r) = ((x + head.x * k * way, y + head.y * k), head.half * k);
        if matches!(figure.look, Look::Shadow(_)) {
            glare(&self.ui, at, r, figure.mirror, self.ui.t);
        } else {
            scar(&self.ui, at, r, nemesis, figure.mirror);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_is_found_above_the_torso_even_with_a_raised_weapon() {
        let body = |x: usize, y: usize| {
            (30..50).contains(&x) && (20..100).contains(&y)
                || (34..46).contains(&x) && (4..20).contains(&y)
        };
        let armed = |x: usize, y: usize| body(x, y) || (72..76).contains(&x) && y < 40;
        let (bare, armed) = (
            head_in(80, 100, body).unwrap(),
            head_in(80, 100, armed).unwrap(),
        );
        assert!(
            (bare.x - 41.2).abs() < 1.0 && (armed.x - bare.x).abs() < 1.0,
            "{bare:?} {armed:?}"
        );
        assert!(bare.y > 4.0 && bare.y < 20.0);
        assert!(head_in(10, 10, |_, _| false).is_none());
    }
}
