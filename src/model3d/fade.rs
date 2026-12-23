use super::bindings::Binding;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_model3d::ClipBinding;

const BLEND_TICKS: i32 = 4;

struct Playing {
    now: ClipBinding,
    ticks: i32,
    from: Option<(ClipBinding, i32)>,
}

thread_local! {
    static PLAYING: RefCell<HashMap<(String, bool, usize), Playing>> = RefCell::new(HashMap::new());
}

pub(super) fn weight(ticks: i32) -> f32 {
    ((ticks.max(0) + 1) as f32 / BLEND_TICKS as f32).min(1.0)
}

fn advance(playing: &mut Playing, binding: &ClipBinding, ticks: i32) -> Option<(ClipBinding, i32)> {
    if playing.now != *binding || ticks < playing.ticks {
        let left = std::mem::replace(&mut playing.now, binding.clone());
        playing.from = Some((left, playing.ticks));
    }
    playing.ticks = ticks;
    playing.from.clone()
}

pub(super) fn pose(b: &mut Binding, key: (&str, bool, usize), binding: ClipBinding, ticks: i32) {
    let from = PLAYING.with(|cache| {
        let mut cache = cache.borrow_mut();
        let playing = cache
            .entry((key.0.to_string(), key.1, key.2))
            .or_insert_with(|| Playing {
                now: binding.clone(),
                ticks,
                from: None,
            });
        advance(playing, &binding, ticks)
    });
    let k = weight(ticks);
    match from {
        Some((left, at)) if k < 1.0 => {
            b.model
                .pose_blend((&left, at), (&binding, ticks), k, &mut b.posed)
        }
        _ => b.model.pose_binding(&binding, ticks, &mut b.posed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(name: &str) -> ClipBinding {
        ClipBinding {
            clip: name.to_string(),
            looping: false,
            speed: 1.0,
        }
    }

    #[test]
    fn a_new_clip_fades_from_the_last_frame_of_the_old_one() {
        let mut playing = Playing {
            now: clip("Slash1"),
            ticks: 9,
            from: None,
        };
        assert_eq!(
            advance(&mut playing, &clip("Idle"), 0),
            Some((clip("Slash1"), 9))
        );
        assert!(weight(0) > 0.0 && weight(0) < 1.0);
        assert_eq!(weight(BLEND_TICKS - 1), 1.0);
    }

    #[test]
    fn restarting_the_same_clip_also_fades() {
        let mut playing = Playing {
            now: clip("Jab"),
            ticks: 12,
            from: None,
        };
        assert_eq!(
            advance(&mut playing, &clip("Jab"), 0),
            Some((clip("Jab"), 12))
        );
    }

    #[test]
    fn a_clip_that_keeps_playing_keeps_its_source() {
        let mut playing = Playing {
            now: clip("Walk"),
            ticks: 3,
            from: None,
        };
        assert_eq!(advance(&mut playing, &clip("Walk"), 4), None);
    }
}
