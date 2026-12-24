use super::Gfx;
use crate::gfx::{vec2, Vec2};
use ume_engine::chardef::AnimFrame;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const STANDING: i32 = 0;
const WALKING: i32 = 20;

impl Gfx {
    pub fn world<'a>(&'a self, m: &Match, shx: f32, shy: f32) -> impl Fn(f32, f32) -> Vec2 + 'a {
        let s = self.view_scale;
        let (cx, cy) = (m.view_w / 2.0 - m.camera.x + shx, m.stage.zoffset - m.camera.y + shy);
        move |x, y| match &self.ring {
            Some(ring) => ring.pixel(x, y),
            None => vec2(self.ox + (x + cx) * s, self.oy + (y + cy) * s),
        }
    }
}

pub(super) fn shown_frame(m: &Match, f: &Fighter) -> Option<AnimFrame> {
    if m.ring3d.is_some() && f.state_no == STANDING && f.strafe() != 0.0 {
        if let Some(step) = stroll(f, m.game_time) {
            return Some(f.own_sprite(step).into_owned());
        }
    }
    f.sprite_frame().map(|frame| frame.into_owned())
}

fn stroll(f: &Fighter, time: i64) -> Option<&AnimFrame> {
    let frames = &f.def.anims.get(&WALKING)?.frames;
    let total: i64 = frames.iter().map(|frame| i64::from(frame.time.max(1))).sum();
    let mut left = time.rem_euclid(total.max(1));
    frames.iter().find(|frame| {
        left -= i64::from(frame.time.max(1));
        left < 0
    })
}
