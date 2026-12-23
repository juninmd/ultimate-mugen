use super::bindings::Binding;
use ume_model3d::ClipBinding;

pub(super) fn pick(b: &Binding, anim_no: i32, anim_ticks: i32, state_no: i32, state_ticks: i32) -> (ClipBinding, i32) {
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
