use super::MatchRenderer;
use ume_engine::chardef::{AnimFrame, CharDef, Source, Sprite};
use ume_engine::matchs::Match;

pub(super) struct Pose {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub lscl: f32,
    pub scale: [f32; 2],
    pub vflip: bool,
    pub explod: bool,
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

pub(super) fn own_size(def: &CharDef) -> bool {
    def.source == Source::Mugen
        && def
            .constants
            .get("size.proj.doscale")
            .copied()
            .unwrap_or(0.0)
            == 0.0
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
        let lscl = if !pose.explod && def.fills_view(spr, pose.scale) {
            pose.lscl / def.fit
        } else {
            pose.lscl
        };
        let k = spr.scale * lscl;
        let (size, offset) = if pose.explod {
            (pose.scale, pose.scale)
        } else {
            (
                [def.scale_x * pose.scale[0], def.scale_y * pose.scale[1]],
                [def.scale_x, def.scale_y],
            )
        };
        let kx = k * size[0] * fr.xscale;
        let ky = k * size[1] * fr.yscale;
        let flip = (pose.facing < 0.0) ^ fr.flip_h;
        let vflip = fr.flip_v ^ pose.vflip;
        let px = MatchRenderer::sx(m, pose.x) + fr.x * lscl * offset[0] * pose.facing + shake[0];
        let py = MatchRenderer::sy(m, pose.y) + fr.y * lscl * offset[1] + shake[1];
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
        outside(self.left, self.w, self.anchor[0], view[0])
            || outside(self.top, self.h, self.anchor[1], view[1])
    }

    fn reach(&self) -> f32 {
        let far = |start: f32, len: f32, pivot: f32| {
            (start - pivot).abs().max((start + len - pivot).abs())
        };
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
    use super::super::MatchRenderer;
    use super::{AnimFrame, CharDef, Match, Placement, Pose, Sprite};

    const VIEW: [f32; 2] = [640.0, 360.0];

    fn standing_at(x: f32) -> Placement {
        Placement {
            anchor: [x, 300.0],
            left: x - 40.0,
            top: 180.0,
            w: 80.0,
            h: 120.0,
            flip: false,
            vflip: false,
        }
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
        let beam = Placement {
            anchor: [320.0, -300.0],
            left: 320.0,
            top: -310.0,
            w: 900.0,
            h: 20.0,
            flip: false,
            vflip: false,
        };
        assert!(beam.off_view(VIEW, false));
        assert!(!beam.off_view(VIEW, true));
    }

    #[test]
    fn a_mirrored_sprite_with_a_negative_width_uses_both_of_its_edges() {
        let mirrored = Placement {
            anchor: [800.0, 300.0],
            left: 800.0,
            top: 180.0,
            w: -300.0,
            h: 120.0,
            flip: true,
            vflip: false,
        };
        assert!(!mirrored.off_view(VIEW, false));
    }

    #[test]
    fn a_mugen_explod_ignores_the_body_size_of_its_owner() {
        let mut def = CharDef::empty("big");
        (def.scale_x, def.scale_y) = (1.8, 1.8);
        let m = Match::new(
            ume_engine::common::common_def(),
            None,
            ume_engine::common::flat_stage(),
        );
        let spr = Sprite {
            image: None,
            width: 100.0,
            height: 50.0,
            axis_x: 0.0,
            axis_y: 0.0,
            scale: 1.0,
        };
        let fr = AnimFrame {
            group: 0,
            index: 0,
            x: 10.0,
            y: 0.0,
            time: 1,
            flip_h: false,
            flip_v: false,
            blend: ume_engine::chardef::Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1: vec![],
            clsn2: vec![],
            interp: None,
        };
        let place = |explod| {
            let pose = Pose {
                x: 0.0,
                y: 0.0,
                facing: 1.0,
                lscl: 1.0,
                scale: [0.5, 0.5],
                vflip: false,
                explod,
            };
            Placement::new(&m, &def, &spr, &fr, &pose, [0.0, 0.0])
        };
        let (body, effect) = (place(false), place(true));
        let floor = MatchRenderer::sx(&m, 0.0);
        assert_eq!((body.w, body.anchor[0] - floor), (90.0, 18.0));
        assert_eq!((effect.w, effect.anchor[0] - floor), (50.0, 5.0));
    }
}
