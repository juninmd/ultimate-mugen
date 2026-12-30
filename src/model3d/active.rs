use super::canvas::{self, Placement};
use super::{aura, bindings, live, trail};
use crate::gfx::{Color, WHITE};
use crate::render::Gfx;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;
use ume_model3d::Facing;

const POSSESSED: Color = Color::new(0.62, 0.42, 1.0, 1.0);

pub(super) fn draw(g: &mut Gfx, m: &Match, f: &Fighter, shx: f32, shy: f32) -> bool {
    let id = f.def.id.trim_start_matches("umf:");
    let feet = [
        f.pos.x + f.draw_offset.x * f.facing - m.camera.x + m.view_w / 2.0 + shx,
        f.pos.y + f.lane + f.draw_offset.y - m.camera.y + m.stage.zoffset + shy,
    ];
    let facing = if f.facing >= 0.0 {
        Facing::Right
    } else {
        Facing::Left
    };
    let (slot, awakened) = (live::slot(m, f), live::awakened(f));
    let view = crate::cinematic::view_for(m, f.side);
    let mut at = Placement {
        facing,
        screen_scale: g.view_scale * f.lscl,
        feet: [g.ox + feet[0] * g.view_scale, g.oy + feet[1] * g.view_scale],
        samples: 1,
        yaw: view.yaw,
        pitch: view.pitch,
        lens: view.lens,
        aim: 0.0,
    };
    let feet_px = at.feet;
    bindings::with(id, awakened, |b| {
        at.aim = crate::cinematic::close_up(&mut at.screen_scale, &mut at.feet[1], b.height, &view);
        let pose = live::pose(b, m, f, (id, awakened, slot));
        b.model.pose_from(&pose, &mut b.posed);
        let height = b.height * at.screen_scale;
        let drawn = canvas::present(b, (id, awakened, slot), at);
        aura::trail(g, f, &drawn, awakened);
        if f.move_type == 'A' {
            let (clip, ticks) = live::stance(b, m, f);
            trail::draw(b, &drawn, &clip, ticks, height);
        }
        drawn.draw([0.0, 0.0], if f.possessed { POSSESSED } else { WHITE });
        aura::guard(f, feet_px, height, awakened);
    })
    .is_some()
}
