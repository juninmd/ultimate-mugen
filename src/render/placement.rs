use super::MatchRenderer;
use ume_engine::chardef::{AnimFrame, CharDef, Sprite};
use ume_engine::matchs::Match;

pub(super) struct Pose {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub lscl: f32,
    pub scale: [f32; 2],
    pub vflip: bool,
}

pub(super) struct Placement {
    pub anchor: [f32; 2],
    pub left: f32,
    pub top: f32,
    pub w: f32,
    pub h: f32,
    pub flip: bool,
    pub vflip: bool,
}

impl Placement {
    pub fn new(
        m: &Match,
        def: &CharDef,
        spr: &Sprite,
        fr: &AnimFrame,
        pose: &Pose,
        shake: [f32; 2],
    ) -> Self {
        let k = spr.scale * pose.lscl;
        let kx = k * def.scale_x * pose.scale[0] * fr.xscale;
        let ky = k * def.scale_y * pose.scale[1] * fr.yscale;
        let flip = (pose.facing < 0.0) ^ fr.flip_h;
        let vflip = fr.flip_v ^ pose.vflip;
        let px =
            MatchRenderer::sx(m, pose.x) + fr.x * pose.lscl * def.scale_x * pose.facing + shake[0];
        let py = MatchRenderer::sy(m, pose.y) + fr.y * pose.lscl * def.scale_y + shake[1];
        let axis_x = if flip {
            spr.width - spr.axis_x
        } else {
            spr.axis_x
        };
        let axis_y = if vflip {
            spr.height - spr.axis_y
        } else {
            spr.axis_y
        };
        Placement {
            anchor: [px, py],
            left: px - axis_x * kx,
            top: py - axis_y * ky,
            w: spr.width * kx,
            h: spr.height * ky,
            flip,
            vflip,
        }
    }

    pub fn view_coverage(&self, m: &Match) -> f32 {
        let overlap = |start: f32, len: f32, view: f32| {
            let (lo, hi) = (start.min(start + len), start.max(start + len));
            (hi.min(view) - lo.max(0.0)).max(0.0) / view.max(1.0)
        };
        overlap(self.left, self.w, m.view_w) * overlap(self.top, self.h, m.view_h)
    }
}
