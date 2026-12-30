use ume_formats::air::{parse_air, parse_interpolate, Interp};

#[test]
fn interpolate_attaches_to_the_following_frame_only() {
    let src = "[Begin Action 0]\n0,0, 0,0, 10\nInterpolate Offset\n0,0, 100,0, 10\n0,0, 200,0, 10\nInterpolate Blend Scale Angle\n0,0, 300,0, 10\n";
    let anim = &parse_air(src)[&0];
    assert_eq!(anim.frames.len(), 4);
    assert_eq!(anim.frames[0].interp, None);
    assert_eq!(
        anim.frames[1].interp,
        Some(Interp {
            blend: false,
            offset: true,
            scale: false,
            angle: false
        })
    );
    assert_eq!(anim.frames[2].interp, None);
    assert_eq!(
        anim.frames[3].interp,
        Some(Interp {
            blend: true,
            offset: false,
            scale: true,
            angle: true
        })
    );
}

#[test]
fn interpolate_numeric_form_accepts_four_or_five_flags() {
    assert_eq!(
        parse_interpolate("Interpolate 1 1 1 0"),
        Some(Interp {
            blend: true,
            offset: true,
            scale: true,
            angle: false
        })
    );
    assert_eq!(
        parse_interpolate("Interpolate 0, 0, 1, 0, 1"),
        Some(Interp {
            blend: false,
            offset: true,
            scale: false,
            angle: true
        })
    );
}

#[test]
fn multiple_keyword_lines_merge_on_the_next_frame() {
    let src = "[Begin Action 3]\n0,0, 0,0, 5\nInterpolate Offset\nInterpolate Angle\nInterpolate Blend\n0,0, 10,0, 5\n";
    let anim = &parse_air(src)[&3];
    assert_eq!(anim.frames[0].interp, None);
    assert_eq!(
        anim.frames[1].interp,
        Some(Interp {
            blend: true,
            offset: true,
            scale: false,
            angle: true
        })
    );
}

#[test]
fn malformed_or_empty_interpolate_does_not_poison_the_next_frame() {
    let src = "[Begin Action 2]\n0,0, 0,0, 5\nInterpolate Bogus\n0,0, 10,0, 5\nInterpolate\n0,0, 20,0, 5\nInterpolate 1 2 3\n0,0, 30,0, 5\n";
    let anim = &parse_air(src)[&2];
    assert!(anim.frames.iter().all(|frame| frame.interp.is_none()));
}
