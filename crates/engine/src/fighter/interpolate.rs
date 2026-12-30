use crate::chardef::AnimFrame;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn blend_alpha(a: Option<(i32, i32)>, b: Option<(i32, i32)>, t: f32) -> Option<(i32, i32)> {
    if a.is_none() && b.is_none() {
        return None;
    }
    let (asrc, adst) = a.unwrap_or((255, 0));
    let (bsrc, bdst) = b.unwrap_or((255, 0));
    Some((
        lerp(asrc as f32, bsrc as f32, t).round() as i32,
        lerp(adst as f32, bdst as f32, t).round() as i32,
    ))
}

pub fn frame(prev: &AnimFrame, target: &AnimFrame, elem_time: i32, time: i32) -> Option<AnimFrame> {
    let interp = target.interp?;
    if time <= 1 || !interp.any() {
        return None;
    }
    let t = (elem_time as f32 / time as f32).clamp(0.0, 1.0);
    if !t.is_finite() {
        return None;
    }
    let mut out = target.clone();
    if interp.offset {
        out.x = lerp(prev.x, target.x, t);
        out.y = lerp(prev.y, target.y, t);
    }
    if interp.scale {
        out.xscale = lerp(prev.xscale, target.xscale, t);
        out.yscale = lerp(prev.yscale, target.yscale, t);
    }
    if interp.angle {
        out.angle = lerp(prev.angle, target.angle, t);
    }
    if interp.blend {
        out.alpha = blend_alpha(prev.alpha, target.alpha, t);
        out.blend = if t >= 0.5 { target.blend } else { prev.blend };
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chardef::Blend;
    use ume_formats::air::Interp;

    fn mk(
        x: f32,
        y: f32,
        xs: f32,
        ys: f32,
        angle: f32,
        blend: Blend,
        alpha: Option<(i32, i32)>,
        time: i32,
    ) -> AnimFrame {
        AnimFrame {
            group: 0,
            index: 0,
            x,
            y,
            time,
            flip_h: false,
            flip_v: false,
            blend,
            alpha,
            xscale: xs,
            yscale: ys,
            angle,
            clsn1: vec![],
            clsn2: vec![],
            interp: None,
        }
    }

    fn all_on(prev: &AnimFrame) -> AnimFrame {
        let mut target = prev.clone();
        target.x = 100.0;
        target.y = -50.0;
        target.xscale = 2.0;
        target.yscale = 0.5;
        target.angle = 90.0;
        target.blend = Blend::Add;
        target.alpha = Some((64, 192));
        target.interp = Some(Interp {
            blend: true,
            offset: true,
            scale: true,
            angle: true,
        });
        target
    }

    #[test]
    fn start_matches_previous_and_end_matches_target() {
        let prev = mk(0.0, 0.0, 1.0, 1.0, 0.0, Blend::None, Some((255, 0)), 10);
        let target = all_on(&prev);
        let start = frame(&prev, &target, 0, 10).unwrap();
        assert_eq!(
            (start.x, start.y, start.xscale, start.yscale, start.angle),
            (0.0, 0.0, 1.0, 1.0, 0.0)
        );
        assert_eq!(start.alpha, Some((255, 0)));
        assert_eq!(start.blend, Blend::None);
        let end = frame(&prev, &target, 10, 10).unwrap();
        assert_eq!(
            (end.x, end.y, end.xscale, end.yscale, end.angle),
            (100.0, -50.0, 2.0, 0.5, 90.0)
        );
        assert_eq!(end.alpha, Some((64, 192)));
        assert_eq!(end.blend, Blend::Add);
    }

    #[test]
    fn midpoint_interpolates_every_channel() {
        let prev = mk(0.0, 0.0, 1.0, 1.0, 0.0, Blend::None, Some((255, 0)), 10);
        let target = all_on(&prev);
        let mid = frame(&prev, &target, 5, 10).unwrap();
        assert_eq!(
            (mid.x, mid.y, mid.xscale, mid.yscale, mid.angle),
            (50.0, -25.0, 1.5, 0.75, 45.0)
        );
        assert_eq!(mid.alpha, Some((160, 96)));
        assert_eq!(mid.blend, Blend::Add);
    }

    #[test]
    fn only_requested_channels_change() {
        let prev = mk(0.0, 0.0, 1.0, 1.0, 0.0, Blend::None, Some((255, 0)), 10);
        let mut target = all_on(&prev);
        target.interp = Some(Interp {
            blend: false,
            offset: true,
            scale: false,
            angle: false,
        });
        let mid = frame(&prev, &target, 5, 10).unwrap();
        assert_eq!((mid.x, mid.y), (50.0, -25.0));
        assert_eq!((mid.xscale, mid.yscale, mid.angle), (2.0, 0.5, 90.0));
        assert_eq!(mid.alpha, Some((64, 192)));
        assert_eq!(mid.blend, Blend::Add);
    }

    #[test]
    fn guards_short_infinite_and_zero_time_frames() {
        let prev = mk(0.0, 0.0, 1.0, 1.0, 0.0, Blend::None, None, 10);
        let target = all_on(&prev);
        assert!(frame(&prev, &target, 0, 1).is_none());
        assert!(frame(&prev, &target, 0, 0).is_none());
        assert!(frame(&prev, &target, 0, -1).is_none());
        let mut plain = target.clone();
        plain.interp = None;
        assert!(frame(&prev, &plain, 5, 10).is_none());
    }

    #[test]
    fn missing_alpha_on_one_side_uses_opaque_defaults() {
        let prev = mk(0.0, 0.0, 1.0, 1.0, 0.0, Blend::None, None, 10);
        let mut target = all_on(&prev);
        target.alpha = Some((128, 128));
        let mid = frame(&prev, &target, 5, 10).unwrap();
        assert_eq!(mid.alpha, Some((192, 64)));
    }
}
