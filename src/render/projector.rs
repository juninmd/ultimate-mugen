use super::Gfx;
use crate::gfx::{screen_height, screen_width, vec2, Vec2};
use ume_engine::chardef::AnimFrame;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const STANDING: i32 = 0;
const WALKING: i32 = 20;
const FULL_GLOW: f32 = 0.05;
const LEAST_GLOW: f32 = 0.3;

fn tame(share: f32) -> f32 {
    (FULL_GLOW / share.max(FULL_GLOW)).sqrt().max(LEAST_GLOW)
}

#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub scale: f32,
    pub ox: f32,
    pub oy: f32,
}

impl Gfx {
    pub fn shown(&self, m: &Match, x: f32, y: f32) -> Vec2 {
        let seen = self.seen;
        vec2(
            seen.ox + (x - m.camera.x + m.view_w / 2.0) * seen.scale,
            seen.oy + (y - m.camera.y + m.stage.zoffset) * seen.scale,
        )
    }

    pub fn world<'a>(&'a self, m: &Match, shx: f32, shy: f32) -> impl Fn(f32, f32) -> Vec2 + 'a {
        let s = self.view_scale;
        let (cx, cy) = (
            m.view_w / 2.0 - m.camera.x + shx,
            m.stage.zoffset - m.camera.y + shy,
        );
        move |x, y| match &self.ring {
            Some(ring) => ring.pixel(x, y),
            None => vec2(self.ox + (x + cx) * s, self.oy + (y + cy) * s),
        }
    }

    pub fn glow(&self, x: f32, w: f32, h: f32) -> f32 {
        let Some(ring) = &self.ring else { return 1.0 };
        let k = ring.pixel_scale(x);
        tame((w * h).abs() * k * k / (screen_width() * screen_height()).max(1.0))
    }
}

pub(super) fn shown_frame(m: &Match, f: &Fighter) -> Option<AnimFrame> {
    let sidestep = if m.ring3d.is_some() {
        f.strafe() != 0.0
    } else {
        f.stride.walking()
    };
    if sidestep && f.state_no == STANDING {
        if let Some(step) = stroll(f, m.game_time) {
            return Some(f.own_sprite(step).into_owned());
        }
    }
    f.sprite_frame().map(|frame| frame.into_owned())
}

fn stroll(f: &Fighter, time: i64) -> Option<&AnimFrame> {
    let frames = &f.def.anims.get(&WALKING)?.frames;
    let total: i64 = frames
        .iter()
        .map(|frame| i64::from(frame.time.max(1)))
        .sum();
    let mut left = time.rem_euclid(total.max(1));
    frames.iter().find(|frame| {
        left -= i64::from(frame.time.max(1));
        left < 0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blast_that_fills_the_bright_ring_never_hides_the_fighters_in_white() {
        assert_eq!(tame(0.0), 1.0);
        assert_eq!(tame(FULL_GLOW), 1.0);
        assert!(tame(0.2) <= 0.5);
        assert_eq!(tame(4.0), LEAST_GLOW);
    }
}
