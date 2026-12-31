use super::canvas::{self, Placement};
use super::{bindings, pose_pick};
use ume_model3d::Facing;

const FIT_SHARE: f32 = 0.84;
const FIT_SLOT: usize = 100;

pub(super) fn draw_loop(
    id: &str,
    anim: i32,
    ticks: i32,
    center_x: f32,
    bottom: f32,
    height: f32,
    mirror: bool,
) -> bool {
    let id = id.trim_start_matches("umf:");
    let period = bindings::with(id, false, |b| {
        let binding = b
            .anim_names
            .get(&anim)
            .and_then(|n| b.states.resolve_anim(n))?;
        let clip = b.model.clip_index(&binding.clip)?;
        Some((b.model.clips[clip].duration / binding.speed.max(0.05) * 60.0) as i32)
    })
    .flatten()
    .unwrap_or(0);
    let ticks = if period > 0 {
        ticks % (period + 20)
    } else {
        ticks
    };
    draw(
        id,
        anim,
        ticks,
        [center_x, bottom, height],
        mirror,
        crate::gfx::WHITE,
    )
}

pub(super) fn draw(
    id: &str,
    anim: i32,
    ticks: i32,
    [center_x, bottom, height]: [f32; 3],
    mirror: bool,
    tint: crate::gfx::Color,
) -> bool {
    let facing = if mirror { Facing::Left } else { Facing::Right };
    let id = id.trim_start_matches("umf:");
    bindings::with(id, false, |b| {
        pose_pick::pose(b, anim, ticks, 0, ticks);
        let at = Placement {
            facing,
            screen_scale: height * FIT_SHARE / b.height,
            feet: [center_x, bottom],
            samples: 2,
            yaw: 0.0,
            pitch: 0.0,
            lens: 0.0,
            aim: 0.0,
        };
        canvas::present(b, (id, false, FIT_SLOT + mirror as usize), at).draw([0.0, 0.0], tint);
    })
    .is_some()
}
