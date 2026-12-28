use super::super::parallax::ParallaxKind::{CloudBank, WaterShimmer};
use super::super::parallax::ParallaxProp;
use super::super::MoteKind::*;
use super::super::Profile;
use super::frontiers_props::prop;
use super::*;

const DUSK: &[ParallaxProp] = &[
    prop(
        CloudBank, 0.40, 0.12, 0.55, 0.08, 0.12, 3.0, 0xffb8a8, 0xffe0c0, 0.13,
    ),
    prop(
        CloudBank, 0.75, 0.22, 0.50, 0.08, 0.10, 2.2, 0xf0a0c0, 0xffd8d0, 0.11,
    ),
    prop(
        WaterShimmer,
        0.50,
        0.70,
        0.34,
        0.08,
        0.21,
        1.4,
        0xffb8a0,
        0xffe0a8,
        0.16,
    ),
];

pub(super) static PARIS: Profile = Profile {
    floor: 0.764,
    parallax: DUSK,
    mist: &[
        mist(0.58, 0.10, 2.2, 0.20, 0xffc8b0, 0.10, 5),
        fog_front(mist(0.92, 0.08, 3.0, 0.65, 0xffd8c0, 0.05, 4)),
    ],
    motes: &[
        motes(Leaf, 16, -9.0, 9.0, 4.0, [0.05, 0.95], 0xe07a28, 0.75),
        motes(Bird, 5, 0.0, 16.0, 5.0, [0.08, 0.30], 0x3a2840, 0.65),
        dust(20, 0xffe0b0, 0.35),
        in_front(motes(Leaf, 5, -12.0, 14.0, 5.0, [0.0, 1.0], 0xd8601c, 0.7)),
    ],
    glows: &[
        glow(0.601, 0.450, 0.11, 0xffd890, 0.26, 0.06, 9.0),
        glow(0.126, 0.315, 0.045, 0xffc070, 0.32, 0.14, 2.7),
        glow(0.252, 0.425, 0.030, 0xffc070, 0.28, 0.14, 3.1),
        glow(0.306, 0.480, 0.020, 0xffc070, 0.24, 0.14, 2.3),
        glow(0.803, 0.395, 0.035, 0xffc070, 0.30, 0.14, 2.9),
        glow(0.729, 0.462, 0.024, 0xffc070, 0.26, 0.14, 3.4),
        glow(0.600, 0.635, 0.045, 0xffc880, 0.20, 0.25, 3.8),
        glow(0.060, 0.580, 0.060, 0xffa050, 0.16, 0.20, 4.2),
        glow(0.500, 0.700, 0.090, 0xffb0a0, 0.12, 0.40, 2.2),
    ],
    beams: &[beam(0.70, 0.10, -0.10, 0xffd0a0, 0.07, 12.0)],
};
