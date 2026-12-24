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

const VIEW_MARGIN: f32 = 96.0;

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

    pub fn off_view(&self, view: [f32; 2], turned: bool) -> bool {
        let outside = |start: f32, len: f32, pivot: f32, view: f32| {
            let (lo, hi) = (start.min(start + len), start.max(start + len));
            let reach = if turned { self.reach() } else { 0.0 };
            hi.max(pivot + reach) < -VIEW_MARGIN || lo.min(pivot - reach) > view + VIEW_MARGIN
        };
        outside(self.left, self.w, self.anchor[0], view[0]) || outside(self.top, self.h, self.anchor[1], view[1])
    }

    fn reach(&self) -> f32 {
        let far = |start: f32, len: f32, pivot: f32| (start - pivot).abs().max((start + len - pivot).abs());
        far(self.left, self.w, self.anchor[0]).hypot(far(self.top, self.h, self.anchor[1]))
    }

    pub fn view_coverage(&self, m: &Match) -> f32 {
        let overlap = |start: f32, len: f32, view: f32| {
            let (lo, hi) = (start.min(start + len), start.max(start + len));
            (hi.min(view) - lo.max(0.0)).max(0.0) / view.max(1.0)
        };
        overlap(self.left, self.w, m.view_w) * overlap(self.top, self.h, m.view_h)
    }
}

#[cfg(test)]
mod tests {
    use super::Placement;

    const VIEW: [f32; 2] = [640.0, 360.0];

    fn standing_at(x: f32) -> Placement {
        Placement { anchor: [x, 300.0], left: x - 40.0, top: 180.0, w: 80.0, h: 120.0, flip: false, vflip: false }
    }

    #[test]
    fn a_fighter_far_outside_the_view_is_not_drawn_but_one_at_the_border_is() {
        assert!(standing_at(-400.0).off_view(VIEW, false));
        assert!(standing_at(1100.0).off_view(VIEW, false));
        assert!(!standing_at(320.0).off_view(VIEW, false));
        assert!(!standing_at(-60.0).off_view(VIEW, false));
        assert!(!standing_at(700.0).off_view(VIEW, false));
    }

    #[test]
    fn a_long_beam_turned_toward_the_view_is_still_drawn() {
        let beam = Placement { anchor: [320.0, -300.0], left: 320.0, top: -310.0, w: 900.0, h: 20.0, flip: false, vflip: false };
        assert!(beam.off_view(VIEW, false));
        assert!(!beam.off_view(VIEW, true));
    }

    #[test]
    fn a_mirrored_sprite_with_a_negative_width_uses_both_of_its_edges() {
        let mirrored = Placement { anchor: [800.0, 300.0], left: 800.0, top: 180.0, w: -300.0, h: 120.0, flip: true, vflip: false };
        assert!(!mirrored.off_view(VIEW, false));
    }
}
