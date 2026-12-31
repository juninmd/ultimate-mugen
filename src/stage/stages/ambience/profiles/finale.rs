use super::super::MoteKind::*;
use super::super::{Glow, Profile};
use super::*;
use crate::stages::finale::{ASH, CROWN, MOON, SUN, VOID};

const fn lanterns(sky: Glow, color: u32) -> [Glow; 9] {
    [
        glow(
            0.224,
            std::f32::consts::FRAC_1_PI,
            0.035,
            color,
            0.42,
            0.25,
            2.7,
        ),
        glow(0.320, 0.328, 0.028, color, 0.38, 0.25, 3.1),
        glow(0.372, 0.348, 0.022, color, 0.34, 0.25, 2.9),
        glow(0.405, 0.365, 0.018, color, 0.30, 0.25, 3.4),
        glow(0.594, 0.333, 0.018, color, 0.30, 0.25, 3.0),
        glow(0.626, 0.310, 0.022, color, 0.34, 0.25, 3.3),
        glow(0.680, 0.280, 0.028, color, 0.38, 0.25, 2.8),
        glow(0.773, 0.254, 0.035, color, 0.42, 0.25, 3.2),
        sky,
    ]
}

static BLOOD_MOON: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.70, 0.18, 4.0, 0.3, 0xb04060, 0.13, 6)],
    motes: &[
        motes(Petal, 30, -10.0, 9.0, 4.2, [0.05, 0.95], 0xff4a5e, 0.8),
        motes(Firefly, 10, 3.0, 4.0, 1.4, [0.5, 0.85], 0xffa060, 0.8),
        in_front(motes(
            Petal,
            6,
            -17.0,
            16.0,
            6.0,
            [0.0, 1.0],
            0xff8090,
            0.65,
        )),
    ],
    glows: &lanterns(glow(0.5, 0.25, 0.17, 0xff3040, 0.20, 0.20, 6.0), 0xffa040),
    beams: &[],
};

static BLACK_SUN: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.72, 0.14, 7.0, 0.3, 0xffc070, 0.12, 5)],
    motes: &[
        motes(Ember, 48, 26.0, 10.0, 1.8, [0.1, 0.98], 0xffc040, 0.9),
        motes(Petal, 14, 14.0, 12.0, 4.0, [0.1, 0.95], 0xff5a40, 0.7),
        in_front(motes(
            Ember,
            10,
            40.0,
            16.0,
            2.6,
            [0.0, 1.0],
            0xffe090,
            0.75,
        )),
    ],
    glows: &lanterns(glow(0.5, 0.26, 0.21, 0xffd060, 0.26, 0.45, 2.4), 0xffd060),
    beams: &[
        beam(0.36, 0.06, -0.12, 0xffd880, 0.08, 7.0),
        beam(0.64, 0.06, 0.12, 0xffd880, 0.08, 9.0),
    ],
};

static PRIMORDIAL_VOID: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.74, 0.16, -5.0, 0.3, 0x30a0d0, 0.14, 6)],
    motes: &[
        motes(Spark, 40, 20.0, -6.0, 1.7, [0.05, 0.98], 0x60f0ff, 0.9),
        motes(Dust, 34, 8.0, -4.0, 1.5, [0.0, 0.9], 0xffffff, 0.55),
        in_front(motes(Spark, 8, 34.0, -12.0, 2.4, [0.0, 1.0], 0xff60c0, 0.7)),
    ],
    glows: &lanterns(glow(0.5, 0.24, 0.19, 0x20d8ff, 0.24, 0.50, 3.0), 0x60f0ff),
    beams: &[],
};

static GATE_OF_ASHES: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.66, 0.20, 5.0, 0.3, 0xff7030, 0.12, 6)],
    motes: &[
        motes(Ember, 56, 30.0, 8.0, 1.9, [0.1, 1.0], 0xff8030, 0.9),
        motes(Dust, 22, -8.0, 9.0, 1.9, [0.0, 0.95], 0x9a8f98, 0.5),
        in_front(motes(
            Ember,
            10,
            44.0,
            14.0,
            2.8,
            [0.0, 1.0],
            0xffc060,
            0.75,
        )),
    ],
    glows: &[
        glow(0.217, 0.40, 0.040, 0xc060ff, 0.42, 0.45, 1.6),
        glow(0.320, 0.48, 0.030, 0xc060ff, 0.38, 0.45, 1.9),
        glow(0.680, 0.48, 0.030, 0xc060ff, 0.38, 0.45, 1.7),
        glow(0.785, 0.40, 0.040, 0xc060ff, 0.42, 0.45, 2.0),
        glow(0.453, 0.30, 0.022, 0xe080ff, 0.50, 0.60, 3.6),
        glow(0.547, 0.30, 0.022, 0xe080ff, 0.50, 0.60, 3.6),
    ],
    beams: &[],
};

static RED_STAR_THRONE: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.72, 0.12, 3.0, 0.3, 0xb05070, 0.09, 5)],
    motes: &[
        dust(36, 0xffd0a0, 0.45),
        motes(Ember, 14, 12.0, 5.0, 1.4, [0.1, 0.9], 0xff6050, 0.7),
    ],
    glows: &[
        glow(0.50, 0.24, 0.090, 0xff2840, 0.32, 0.35, 4.0),
        glow(0.33, 0.12, 0.080, 0xffc060, 0.26, 0.18, 2.6),
        glow(0.67, 0.12, 0.080, 0xffc060, 0.26, 0.18, 3.0),
        glow(0.165, 0.38, 0.055, 0xffb050, 0.30, 0.25, 2.2),
        glow(0.835, 0.38, 0.055, 0xffb050, 0.30, 0.25, 2.5),
    ],
    beams: &[
        beam(0.30, 0.05, 0.10, 0xff90a0, 0.07, 9.0),
        beam(0.70, 0.05, -0.10, 0xff90a0, 0.07, 11.0),
    ],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    [
        (MOON, &BLOOD_MOON),
        (SUN, &BLACK_SUN),
        (VOID, &PRIMORDIAL_VOID),
        (ASH, &GATE_OF_ASHES),
        (CROWN, &RED_STAR_THRONE),
    ]
    .into_iter()
    .find(|(arena, _)| arena.id == id)
    .map(|(_, profile)| profile)
}
