use super::move_preview_resolve::resolve_anim;
use crate::chardef::{Animation, CharDef, MoveInfo};

pub fn anim_id(def: &CharDef, mv: &MoveInfo) -> Option<i32> {
    resolve_anim(def, mv)
}

pub fn preview_anim(def: &CharDef, mv: &MoveInfo) -> Option<Animation> {
    let id = resolve_anim(def, mv)?;
    let mut anim = def.anims.get(&id)?.clone();
    anim.frames
        .retain(|f| def.sprites.contains_key(&(f.group, f.index)));
    (!anim.frames.is_empty()).then_some(anim)
}

pub fn frame_at(anim: &Animation, ticks: u32) -> usize {
    const HOLD: i32 = 24;
    let span = |t: i32| if t < 0 { HOLD } else { t.max(1) } as u32;
    let total: u32 = anim.frames.iter().map(|f| span(f.time)).sum::<u32>().max(1);
    let mut left = ticks % total;
    for (i, f) in anim.frames.iter().enumerate() {
        let n = span(f.time);
        if left < n {
            return i;
        }
        left -= n;
    }
    0
}

#[cfg(test)]
#[path = "move_preview_tests.rs"]
mod tests;
