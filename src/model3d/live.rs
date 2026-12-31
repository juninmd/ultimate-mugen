use super::{bindings, cloth, fade, pose_pick};
use ume_arena3d_view::Cast;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, ENGINE_STATE_AWAKENING};
use ume_model3d::{ClipBinding, Pose};

const REVEAL_TICK: i32 = 25;
const STROLL: i32 = 20;

pub(crate) struct Figure<'a> {
    pub cast: &'a Cast,
    pub skeleton: &'a [[f32; 16]],
    pub look: &'a serde_json::Value,
    pub pixels_per_unit: f32,
    pub floor: f32,
}

pub(super) fn awakened(f: &Fighter) -> bool {
    f.form > 0 && (f.state_no != ENGINE_STATE_AWAKENING || f.state_time >= REVEAL_TICK)
}

pub(super) fn stance(b: &bindings::Binding, m: &Match, f: &Fighter) -> (ClipBinding, i32) {
    if f.state_no == ENGINE_STATE_AWAKENING {
        return (b.states.resolve(f.state_no).clone(), f.state_time);
    }
    if m.ring3d.is_some() && f.state_no == 0 && f.strafe() != 0.0 {
        return pose_pick::pick(b, STROLL, m.game_time as i32, STROLL, m.game_time as i32);
    }
    pose_pick::pick(
        b,
        f.anim_no,
        pose_pick::end_of_tick(f.anim_elapsed),
        f.state_no,
        f.state_time,
    )
}

pub(super) fn pose(
    b: &bindings::Binding,
    m: &Match,
    f: &Fighter,
    key: (&str, bool, usize),
) -> Pose {
    let (clip, ticks) = stance(b, m, f);
    let mut pose = fade::pose(b, key, clip, ticks);
    cloth::settle(
        b,
        key,
        &mut pose,
        cloth::Body {
            time: m.game_time,
            at: [f.pos.x, f.pos.y],
            facing: f.facing,
        },
    );
    pose
}

pub(super) fn slot(m: &Match, f: &Fighter) -> usize {
    m.fighters
        .iter()
        .position(|o| std::ptr::eq(o, f))
        .unwrap_or(0)
}

pub(crate) fn with_pose(m: &Match, f: &Fighter, run: impl FnOnce(Figure)) -> bool {
    let (id, awakened) = (f.def.id.trim_start_matches("umf:"), awakened(f));
    bindings::with(id, awakened, |b| {
        let skeleton = b.model.skeleton(&pose(b, m, f, (id, awakened, slot(m, f))));
        let Some(cast) = &b.cast else { return false };
        run(Figure {
            cast,
            skeleton: &skeleton,
            look: &b.look,
            pixels_per_unit: b.camera.pixels_per_unit,
            floor: b.camera.floor,
        });
        true
    })
    .unwrap_or(false)
}

pub(crate) fn warm(m: &Match) {
    for f in m.roots() {
        let id = f.def.id.trim_start_matches("umf:");
        for awakened in [false, true] {
            bindings::with(id, awakened, |b| b.cast.is_some());
        }
    }
}
