use super::super::parallax::ParallaxKind::*;
use super::super::parallax::ParallaxProp;
use super::frontiers_props::prop;

pub(super) const FOUNDRY_GEARS: &[ParallaxProp] = &[
    prop(
        GearWheel, 0.13, 0.50, 0.36, 0.36, 0.30, 0.5, 0x3a2e28, 0xd88a3a, 0.35,
    ),
    prop(
        GearWheel, 0.87, 0.46, 0.42, 0.42, 0.28, -0.4, 0x3a302c, 0xd86a3a, 0.32,
    ),
    prop(
        CloudBank, 0.50, 0.22, 0.70, 0.10, 0.14, 2.2, 0x5a4440, 0x9a5a3a, 0.20,
    ),
    prop(
        WaterShimmer,
        0.50,
        0.80,
        0.90,
        0.07,
        0.60,
        1.4,
        0xff8a2a,
        0x3fb8a8,
        0.16,
    ),
];

pub(super) const HOLLOW_NIGHT: &[ParallaxProp] = &[
    prop(
        StarCluster,
        0.50,
        0.14,
        1.0,
        0.26,
        0.08,
        0.0,
        0xf0e6ff,
        0x8c6ad8,
        0.30,
    ),
    prop(
        CloudBank, 0.44, 0.26, 0.75, 0.12, 0.12, 1.8, 0x4a3a78, 0x2a1c4a, 0.26,
    ),
    prop(
        WaterShimmer,
        0.50,
        0.80,
        0.85,
        0.08,
        0.65,
        1.2,
        0x9c8ce0,
        0xffb060,
        0.18,
    ),
];

pub(super) const ORBITAL_SPACE: &[ParallaxProp] = &[
    prop(
        StarCluster,
        0.40,
        0.26,
        1.0,
        0.44,
        0.06,
        0.0,
        0xf0f6ff,
        0x80b8ff,
        0.34,
    ),
    prop(
        StarCluster,
        0.70,
        0.40,
        0.80,
        0.30,
        0.08,
        0.0,
        0xc8e8ff,
        0x6a8cff,
        0.26,
    ),
    prop(
        CloudBank, 0.62, 0.55, 0.60, 0.09, 0.16, 0.5, 0x7ab8e0, 0xd8f0ff, 0.14,
    ),
    prop(
        WaterShimmer,
        0.50,
        0.80,
        0.92,
        0.07,
        0.62,
        1.8,
        0x3ce8ff,
        0xffb84a,
        0.20,
    ),
];
