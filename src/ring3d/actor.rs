use super::view::{heading, spot, METRE};
use crate::model3d::live;
use crate::vfx::Vfx;
use ume_arena3d_view::{Actor, Look, Place, Theater};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;
use ume_engine::ring3d::Ring3d;

const HURT: f32 = 0.45;

pub fn act(theater: &mut Theater, m: &Match, ring: &Ring3d, f: &Fighter, dt: f32) -> bool {
    let way = heading(m.ring_heading(f));
    let hurt = f.hit_shake > 0 && f.move_type == 'H' && !f.ghv.guarded;
    live::with_pose(m, f, |figure| {
        let actor = Actor {
            cast: figure.cast,
            skeleton: figure.skeleton,
            place: Place {
                at: spot(
                    ring,
                    f.pos.x + f.draw_offset.x * f.facing,
                    f.pos.y + f.draw_offset.y,
                    if f.drift.loose { f.drift.side } else { 0.0 },
                ),
                yaw: way.x.atan2(way.z),
                scale: figure.pixels_per_unit * f.lscl / METRE,
                sole: figure.floor,
            },
            look: Look::read(figure.look, Vfx::form_color(f)),
            flash: if hurt && f.hit_shake % 4 < 2 {
                HURT
            } else {
                0.0
            },
            striking: f.move_type == 'A',
        };
        theater.act(f.id, dt, actor);
    })
}
