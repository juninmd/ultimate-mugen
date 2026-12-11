#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParallaxKind {
    CloudBank,
    DistantRidge,
    WaterShimmer,
    HangingLantern,
    ForegroundPillar,
    SwayingFoliage,
    SwayingBanner,
}

#[derive(Clone, Copy, Debug)]
pub struct ParallaxProp {
    pub kind: ParallaxKind,
    pub u: f32,
    pub v: f32,
    pub width: f32,
    pub height: f32,
    pub depth: f32,
    pub speed: f32,
    pub color: u32,
    pub accent: u32,
    pub alpha: f32,
    pub front: bool,
}

const fn p(
    kind: ParallaxKind,
    u: f32,
    v: f32,
    width: f32,
    height: f32,
    depth: f32,
    speed: f32,
    color: u32,
    accent: u32,
    alpha: f32,
    front: bool,
) -> ParallaxProp {
    ParallaxProp { kind, u, v, width, height, depth, speed, color, accent, alpha, front }
}

use ParallaxKind::*;

pub const DOJO: &[ParallaxProp] = &[
    p(CloudBank, 0.25, 0.14, 0.45, 0.08, 0.12, 3.2, 0xf6c0b8, 0xffe4d0, 0.16, false),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x26162c, 0x482644, 0.28, false),
    p(HangingLantern, 0.05, 0.16, 0.032, 0.07, 1.24, 1.1, 0x241418, 0xffa840, 0.85, true),
    p(HangingLantern, 0.95, 0.18, 0.032, 0.07, 1.24, 1.3, 0x241418, 0xffa840, 0.85, true),
    p(SwayingBanner, 0.02, 0.34, 0.036, 0.28, 1.20, 1.4, 0x5c1828, 0xe8b048, 0.65, true),
];

pub const NEON: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.15, 0.65, 0.10, 0.12, 5.0, 0x1e2c58, 0x3080d0, 0.18, false),
    p(DistantRidge, 0.50, 0.54, 1.25, 0.22, 0.22, 0.0, 0x0c1024, 0x20d8ff, 0.32, false),
    p(WaterShimmer, 0.50, 0.86, 0.95, 0.08, 0.72, 2.4, 0x30e8ff, 0xff40d0, 0.16, false),
    p(ForegroundPillar, 0.03, 0.50, 0.045, 1.0, 1.28, 0.0, 0x080a16, 0x28e0ff, 0.72, true),
    p(ForegroundPillar, 0.97, 0.50, 0.045, 1.0, 1.28, 0.0, 0x080a16, 0xff38c8, 0.72, true),
];

pub const BAMBOO: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.55, 0.09, 0.12, 2.5, 0xc8f0e4, 0xe8fff8, 0.14, false),
    p(WaterShimmer, 0.56, 0.74, 0.36, 0.06, 0.68, 2.0, 0xb8f8ff, 0xffffff, 0.20, false),
    p(SwayingFoliage, 0.03, 0.50, 0.055, 1.0, 1.28, 1.2, 0x10281c, 0x2c6040, 0.82, true),
    p(SwayingFoliage, 0.97, 0.50, 0.055, 1.0, 1.28, 1.5, 0x10281c, 0x2c6040, 0.82, true),
];

pub const PLAINS: &[ParallaxProp] = &[
    p(CloudBank, 0.35, 0.15, 0.65, 0.11, 0.10, 6.0, 0xfff0e0, 0xffd0c0, 0.20, false),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.14, 0.18, 0.0, 0x3c2c44, 0x6a485a, 0.26, false),
    p(SwayingFoliage, 0.04, 0.88, 0.09, 0.24, 1.26, 2.2, 0x1e281c, 0x485830, 0.78, true),
    p(SwayingFoliage, 0.96, 0.88, 0.09, 0.24, 1.26, 2.4, 0x1e281c, 0x485830, 0.78, true),
];

pub const SPIRIT: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.60, 0.10, 0.12, 2.8, 0x90d8e8, 0xd8f8ff, 0.16, false),
    p(WaterShimmer, 0.50, 0.84, 0.92, 0.08, 0.72, 1.8, 0x70fff0, 0xd8ffff, 0.20, false),
    p(HangingLantern, 0.04, 0.20, 0.030, 0.07, 1.24, 0.9, 0x182830, 0x60fff0, 0.85, true),
    p(HangingLantern, 0.96, 0.22, 0.030, 0.07, 1.24, 1.1, 0x182830, 0x60fff0, 0.85, true),
];

pub const VOLCANO: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.16, 0.70, 0.12, 0.14, 4.0, 0x381410, 0x802818, 0.24, false),
    p(DistantRidge, 0.50, 0.54, 1.25, 0.18, 0.22, 0.0, 0x200c0a, 0xff5018, 0.34, false),
    p(ForegroundPillar, 0.02, 0.52, 0.05, 0.96, 1.28, 0.0, 0x180a08, 0xff4810, 0.80, true),
    p(ForegroundPillar, 0.98, 0.52, 0.05, 0.96, 1.28, 0.0, 0x180a08, 0xff4810, 0.80, true),
];

pub const BRAZIL: &[ParallaxProp] = &[
    p(CloudBank, 0.35, 0.14, 0.60, 0.10, 0.12, 4.5, 0xffe8c8, 0xffffff, 0.18, false),
    p(WaterShimmer, 0.50, 0.72, 0.80, 0.06, 0.55, 2.2, 0x80e0ff, 0xfff0b0, 0.18, false),
    p(SwayingFoliage, 0.03, 0.24, 0.12, 0.44, 1.26, 1.6, 0x143018, 0x28682c, 0.80, true),
    p(SwayingFoliage, 0.97, 0.24, 0.12, 0.44, 1.26, 1.8, 0x143018, 0x28682c, 0.80, true),
];

pub const GREAT_WALL: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.70, 0.11, 0.12, 3.8, 0xeee4f0, 0xfff4e8, 0.20, false),
    p(DistantRidge, 0.50, 0.52, 1.25, 0.18, 0.20, 0.0, 0x2c2838, 0x544a60, 0.28, false),
    p(SwayingBanner, 0.04, 0.36, 0.034, 0.26, 1.22, 1.8, 0x8a1c24, 0xf0c050, 0.70, true),
    p(SwayingBanner, 0.96, 0.36, 0.034, 0.26, 1.22, 2.0, 0x8a1c24, 0xf0c050, 0.70, true),
];

pub const PETRA: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.12, 0.50, 0.08, 0.12, 2.8, 0xf0c090, 0xffe4c0, 0.14, false),
    p(ForegroundPillar, 0.03, 0.50, 0.05, 1.0, 1.26, 0.0, 0x3a1c14, 0xa85838, 0.76, true),
    p(ForegroundPillar, 0.97, 0.50, 0.05, 1.0, 1.26, 0.0, 0x3a1c14, 0xa85838, 0.76, true),
];

pub const CHRIST: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.18, 0.72, 0.12, 0.12, 5.2, 0xe8d8f0, 0xfff0d8, 0.20, false),
    p(DistantRidge, 0.50, 0.62, 1.25, 0.16, 0.20, 0.0, 0x262438, 0x524868, 0.24, false),
    p(SwayingFoliage, 0.03, 0.80, 0.10, 0.36, 1.26, 1.7, 0x16281c, 0x305834, 0.78, true),
    p(SwayingFoliage, 0.97, 0.80, 0.10, 0.36, 1.26, 1.9, 0x16281c, 0x305834, 0.78, true),
];

pub const TEXAS: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.65, 0.10, 0.12, 4.2, 0xffc8a8, 0xffe8c8, 0.18, false),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.14, 0.20, 0.0, 0x48241e, 0x804230, 0.24, false),
    p(ForegroundPillar, 0.02, 0.52, 0.04, 0.96, 1.26, 0.0, 0x2a1812, 0x6a3c28, 0.74, true),
    p(ForegroundPillar, 0.98, 0.52, 0.04, 0.96, 1.26, 0.0, 0x2a1812, 0x6a3c28, 0.74, true),
];

pub const CHICHEN: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.60, 0.10, 0.12, 3.0, 0xd8b8d0, 0xffd0c8, 0.16, false),
    p(SwayingFoliage, 0.03, 0.30, 0.12, 0.55, 1.26, 1.4, 0x122616, 0x28542c, 0.82, true),
    p(SwayingFoliage, 0.97, 0.30, 0.12, 0.55, 1.26, 1.6, 0x122616, 0x28542c, 0.82, true),
];

pub const COLOSSEUM: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.14, 0.60, 0.09, 0.12, 3.6, 0xffe0b8, 0xfff4d8, 0.16, false),
    p(ForegroundPillar, 0.03, 0.50, 0.05, 1.0, 1.26, 0.0, 0x38261a, 0x9c7454, 0.76, true),
    p(ForegroundPillar, 0.97, 0.50, 0.05, 1.0, 1.26, 0.0, 0x38261a, 0x9c7454, 0.76, true),
    p(SwayingBanner, 0.07, 0.28, 0.028, 0.22, 1.18, 1.5, 0x7c1820, 0xe8b848, 0.68, true),
];

pub const TAJ: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.62, 0.10, 0.12, 2.8, 0xffe8ee, 0xffffff, 0.18, false),
    p(WaterShimmer, 0.50, 0.78, 0.44, 0.06, 0.68, 1.8, 0xffd8e8, 0xffffff, 0.20, false),
    p(ForegroundPillar, 0.03, 0.50, 0.04, 1.0, 1.26, 0.0, 0x4a3c48, 0xd8c8d4, 0.66, true),
    p(ForegroundPillar, 0.97, 0.50, 0.04, 1.0, 1.26, 0.0, 0x4a3c48, 0xd8c8d4, 0.66, true),
];

pub const PYRAMIDS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.16, 0.58, 0.09, 0.12, 4.0, 0xffc070, 0xffe8a0, 0.16, false),
    p(DistantRidge, 0.50, 0.60, 1.25, 0.14, 0.22, 0.0, 0x6a3c1c, 0xc87a38, 0.26, false),
    p(SwayingBanner, 0.04, 0.38, 0.032, 0.24, 1.22, 2.0, 0x203868, 0xf0c048, 0.68, true),
    p(SwayingBanner, 0.96, 0.38, 0.032, 0.24, 1.22, 2.2, 0x203868, 0xf0c048, 0.68, true),
];

pub const GARDENS: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.14, 0.60, 0.09, 0.12, 3.0, 0xc8f0e8, 0xffffff, 0.16, false),
    p(WaterShimmer, 0.50, 0.70, 0.75, 0.07, 0.62, 2.2, 0x90e8ff, 0xffffff, 0.20, false),
    p(SwayingFoliage, 0.03, 0.22, 0.12, 0.48, 1.26, 1.4, 0x163820, 0x388044, 0.80, true),
    p(SwayingFoliage, 0.97, 0.22, 0.12, 0.48, 1.26, 1.6, 0x163820, 0x388044, 0.80, true),
];

pub const ARTEMIS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.15, 0.60, 0.10, 0.12, 2.4, 0x406870, 0x90c8c8, 0.18, false),
    p(ForegroundPillar, 0.03, 0.50, 0.05, 1.0, 1.26, 0.0, 0x1c2c30, 0x709898, 0.74, true),
    p(ForegroundPillar, 0.97, 0.50, 0.05, 1.0, 1.26, 0.0, 0x1c2c30, 0x709898, 0.74, true),
];

pub const ZEUS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.55, 0.09, 0.12, 2.6, 0x584430, 0xc09860, 0.16, false),
    p(ForegroundPillar, 0.03, 0.50, 0.05, 1.0, 1.26, 0.0, 0x2c2016, 0xb88c4a, 0.78, true),
    p(ForegroundPillar, 0.97, 0.50, 0.05, 1.0, 1.26, 0.0, 0x2c2016, 0xb88c4a, 0.78, true),
    p(HangingLantern, 0.08, 0.22, 0.028, 0.06, 1.20, 1.2, 0x382818, 0xffc050, 0.82, true),
    p(HangingLantern, 0.92, 0.22, 0.028, 0.06, 1.20, 1.4, 0x382818, 0xffc050, 0.82, true),
];

pub const MAUSOLEUM: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.64, 0.10, 0.12, 3.2, 0xf8d8b0, 0xfff4e0, 0.18, false),
    p(ForegroundPillar, 0.03, 0.50, 0.045, 1.0, 1.26, 0.0, 0x4c4034, 0xd8c4a0, 0.70, true),
    p(ForegroundPillar, 0.97, 0.50, 0.045, 1.0, 1.26, 0.0, 0x4c4034, 0xd8c4a0, 0.70, true),
];

pub const COLOSSUS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.64, 0.10, 0.12, 4.4, 0xb8d8e8, 0xffe8c8, 0.18, false),
    p(WaterShimmer, 0.50, 0.74, 0.92, 0.08, 0.65, 2.5, 0x70d0f0, 0xffffff, 0.22, false),
    p(SwayingBanner, 0.04, 0.34, 0.032, 0.24, 1.22, 1.8, 0x1c4878, 0xe8b848, 0.72, true),
    p(SwayingBanner, 0.96, 0.34, 0.032, 0.24, 1.22, 2.0, 0x1c4878, 0xe8b848, 0.72, true),
];

pub const LIGHTHOUSE: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.66, 0.10, 0.12, 4.8, 0x2c3c58, 0x587098, 0.20, false),
    p(WaterShimmer, 0.50, 0.76, 0.92, 0.08, 0.68, 2.8, 0xffe090, 0x60a8e0, 0.24, false),
    p(ForegroundPillar, 0.03, 0.50, 0.045, 1.0, 1.26, 0.0, 0x161c28, 0x587090, 0.74, true),
    p(ForegroundPillar, 0.97, 0.50, 0.045, 1.0, 1.26, 0.0, 0x161c28, 0x587090, 0.74, true),
];
