use super::bindings::Binding;
use ume_model3d::ClipBinding;

pub(super) fn end_of_tick(elapsed: i32) -> i32 {
    elapsed + 1
}

pub(super) fn pick(
    b: &Binding,
    anim_no: i32,
    anim_ticks: i32,
    state_no: i32,
    state_ticks: i32,
) -> (ClipBinding, i32) {
    let by_anim = b
        .anim_names
        .get(&anim_no)
        .and_then(|name| b.states.resolve_anim(name));
    match by_anim {
        Some(binding) => (binding.clone(), anim_ticks),
        None => (b.states.resolve(state_no).clone(), state_ticks),
    }
}

pub(super) fn pose(
    b: &mut Binding,
    anim_no: i32,
    anim_ticks: i32,
    state_no: i32,
    state_ticks: i32,
) {
    let (binding, ticks) = pick(b, anim_no, anim_ticks, state_no, state_ticks);
    b.model.pose_binding(&binding, ticks, &mut b.posed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_model3d::state_map::clip_time;

    #[test]
    fn a_blow_that_freezes_the_fight_shows_the_strike_and_not_the_wind_up() {
        let wind_up_ticks = 4;
        let strike_at = 5.0 / 60.0;
        let slash = ClipBinding {
            clip: "Slash".to_string(),
            looping: false,
            speed: 1.0,
            start: 0.0,
        };
        let frozen = clip_time(&slash, end_of_tick(wind_up_ticks), 1.0);
        assert!((frozen - strike_at).abs() < 1e-6);
    }
}
