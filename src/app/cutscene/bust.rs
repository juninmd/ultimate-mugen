use crate::app::fighter_draw::posed;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_engine::chardef::CharDef;

const SHARE: (f32, f32) = (0.36, 0.54);
const SHARE_OF_NOTHING: f32 = 0.74;
const SHARE_PER_ROW: f32 = 0.004;
const TORSO: (f32, f32) = (0.25, 0.5);
const NEAR_TORSO: f32 = 0.28;
const THIN: f32 = 0.05;
const HEAD: f32 = 0.2;
const HEAD_HALF: f32 = 0.09;
const HEADROOM: f32 = 0.03;
const SOLID: u8 = 40;
const SMALLEST: usize = 20;

thread_local! {
    static BUSTS: RefCell<HashMap<(String, i32), Bust>> = RefCell::new(HashMap::new());
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bust {
    pub x: f32,
    pub top: f32,
    pub tall: f32,
    pub clock: f32,
}

fn share(rows: f32) -> f32 {
    (SHARE_OF_NOTHING - SHARE_PER_ROW * rows).clamp(SHARE.0, SHARE.1)
}

fn find(w: usize, h: usize, solid: impl Fn(usize, usize) -> bool) -> Option<(f32, f32, f32)> {
    let used = |y: &usize| (0..w).any(|x| solid(x, *y));
    let (first, last) = ((0..h).find(used)?, (0..h).rev().find(used)?);
    if last + 1 - first < SMALLEST {
        return None;
    }
    let tall = (last + 1 - first) as f32;
    let row = |part: f32| first + (tall * part) as usize;
    let torso: Vec<usize> = (0..w)
        .flat_map(|x| {
            std::iter::repeat_n(
                x,
                (row(TORSO.0)..row(TORSO.1))
                    .filter(|&y| solid(x, y))
                    .count(),
            )
        })
        .collect();
    let torso = *torso.get(torso.len() / 2)? as f32;
    let body = |x: usize, y: usize| (x as f32 - torso).abs() <= tall * NEAR_TORSO && solid(x, y);
    let top = (first..=last)
        .find(|&y| (0..w).filter(|&x| body(x, y)).count() as f32 >= (tall * THIN).max(1.0))?;
    let below = (top + (tall * HEAD) as usize).min(h);
    let columns: Vec<usize> = (0..w)
        .map(|x| (top..below).filter(|&y| body(x, y)).count())
        .collect();
    let reach = ((tall * HEAD_HALF) as usize).max(1);
    let (sum, mass) = (0..w).fold((0.0f64, 0.0f64), |(sum, mass), x| {
        let near = columns[x.saturating_sub(reach)..(x + reach + 1).min(w)]
            .iter()
            .sum::<usize>() as f64;
        (sum + near.powi(3) * (x as f64 + 0.5), mass + near.powi(3))
    });
    (mass > 0.0).then(|| {
        (
            (sum / mass) as f32,
            top as f32 - tall * HEADROOM,
            tall * share(tall),
        )
    })
}

fn measure(def: &CharDef, pose: i32, clock: f32) -> Option<Bust> {
    let (frame, key) = posed(def, pose, clock)?;
    let (sprite, image) = (def.sprites.get(&key)?, def.rgba_sprite(key)?);
    let (w, h, pixels) = (image.w as usize, image.h as usize, image.rgba());
    let (x, top, tall) = find(w, h, |x, y| {
        pixels.get((y * w + x) * 4 + 3).is_some_and(|&a| a > SOLID)
    })?;
    let l = 320.0 / def.local_w;
    let unit = sprite.scale * l;
    let k = unit * sprite.width / w as f32;
    let x = x * k - sprite.axis_x * unit;
    Some(Bust {
        x: if frame.flip_h { -x } else { x } + frame.x * l,
        top: top * k - sprite.axis_y * unit + frame.y * l,
        tall: tall * k,
        clock,
    })
}

pub(super) fn of(def: &CharDef, pose: i32) -> Option<Bust> {
    let key = (def.id.clone(), pose);
    if let Some(known) = BUSTS.with(|busts| busts.borrow().get(&key).copied()) {
        return Some(known);
    }
    let idle = def.anims.get(&0)?;
    let starts = idle.frames.iter().scan(0, |at, frame| {
        let start = *at;
        *at += frame.time.max(0);
        Some((start as f32 + 0.5) / 60.0)
    });
    let bust = starts
        .take(idle.frames.len())
        .find_map(|clock| measure(def, pose, clock))?;
    BUSTS.with(|busts| busts.borrow_mut().insert(key, bust));
    Some(bust)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn within(
        x: usize,
        y: usize,
        across: std::ops::Range<usize>,
        down: std::ops::Range<usize>,
    ) -> bool {
        across.contains(&x) && down.contains(&y)
    }

    fn standing(x: usize, y: usize) -> bool {
        within(x, y, 40..60, 20..38)
            || within(x, y, 30..70, 38..80)
            || within(x, y, 34..66, 80..120)
    }

    #[test]
    fn the_whole_head_and_the_shoulders_stay_in_view() {
        let (x, top, tall) = find(100, 130, standing).unwrap();
        assert!((x - 50.0).abs() < 1.0, "{x}");
        assert!(top < 20.0 && top > 14.0, "{top}");
        assert!(top + tall > 50.0 && top + tall < 70.0, "{tall}");
    }

    #[test]
    fn a_weapon_held_above_the_head_moves_nothing() {
        let armed = |x: usize, y: usize| standing(x, y) || within(x, y, 90..94, 6..60);
        let (bare, armed) = (
            find(100, 130, standing).unwrap(),
            find(100, 130, armed).unwrap(),
        );
        assert!(
            (bare.0 - armed.0).abs() < 1.0 && (bare.1 - armed.1).abs() < 1.0,
            "{bare:?} {armed:?}"
        );
    }

    #[test]
    fn short_sprites_with_big_heads_show_more_of_the_body() {
        assert_eq!(share(37.0), SHARE.1);
        assert!(share(60.0) > share(80.0) && share(80.0) > share(120.0));
        assert_eq!(share(320.0), SHARE.0);
    }

    #[test]
    fn a_blank_sprite_has_no_bust() {
        assert!(find(40, 40, |_, _| false).is_none());
        assert!(find(0, 0, |_, _| true).is_none());
        assert!(find(40, 40, |x, y| x < 3 && y < 3).is_none());
    }
}
