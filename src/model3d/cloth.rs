use super::bindings::Binding;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_model3d::{Pose, SpringState};

const MAX_STEPS: i64 = 3;

pub(super) struct Body {
    pub time: i64,
    pub at: [f32; 2],
    pub facing: f32,
}

struct Cloth {
    state: SpringState,
    time: i64,
    at: [f32; 2],
}

thread_local! {
    static CLOTH: RefCell<HashMap<(String, bool, usize), Cloth>> = RefCell::new(HashMap::new());
}

pub(super) fn steps(last: i64, now: i64) -> u32 {
    match now - last {
        d if d < 0 || d > MAX_STEPS => u32::MAX,
        d => d as u32,
    }
}

pub(super) fn settle(b: &Binding, key: (&str, bool, usize), pose: &mut Pose, body: Body) {
    let Some(springs) = &b.springs else {
        return;
    };
    let scale = b.camera.pixels_per_unit.max(f32::EPSILON);
    CLOTH.with(|cache| {
        let mut cache = cache.borrow_mut();
        let cloth = cache
            .entry((key.0.to_string(), key.1, key.2))
            .or_insert_with(|| Cloth {
                state: SpringState::default(),
                time: body.time,
                at: body.at,
            });
        let n = steps(cloth.time, body.time);
        let moved = [body.at[0] - cloth.at[0], body.at[1] - cloth.at[1]];
        let motion = [
            0.0,
            -moved[1] / scale,
            moved[0] * body.facing.signum() / scale,
        ];
        springs.settle(
            pose,
            &mut cloth.state,
            if n == u32::MAX { [0.0; 3] } else { motion },
            n,
        );
        cloth.time = body.time;
        cloth.at = body.at;
    });
}

#[cfg(test)]
mod tests {
    use super::steps;

    #[test]
    fn steps_follow_the_clock_and_restart_after_a_jump() {
        assert_eq!(steps(10, 10), 0);
        assert_eq!(steps(10, 12), 2);
        assert_eq!(steps(10, 30), u32::MAX);
        assert_eq!(steps(10, 4), u32::MAX);
    }
}
