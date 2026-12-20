#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParallaxKind {
    CloudBank,
    DistantRidge,
    WaterShimmer,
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
) -> ParallaxProp {
    ParallaxProp { kind, u, v, width, height, depth, speed, color, accent, alpha }
}

use ParallaxKind::*;

pub const DOJO: &[ParallaxProp] = &[
    p(CloudBank, 0.25, 0.14, 0.45, 0.08, 0.12, 3.2, 0xf6c0b8, 0xffe4d0, 0.16),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x26162c, 0x482644, 0.28),
];

pub const NEON: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.15, 0.65, 0.10, 0.12, 5.0, 0x1e2c58, 0x3080d0, 0.18),
    p(DistantRidge, 0.50, 0.54, 1.25, 0.22, 0.22, 0.0, 0x0c1024, 0x20d8ff, 0.32),
    p(WaterShimmer, 0.50, 0.86, 0.95, 0.08, 0.72, 2.4, 0x30e8ff, 0xff40d0, 0.16),
];

pub const BAMBOO: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.55, 0.09, 0.12, 2.5, 0xc8f0e4, 0xe8fff8, 0.14),
    p(WaterShimmer, 0.56, 0.74, 0.36, 0.06, 0.68, 2.0, 0xb8f8ff, 0xffffff, 0.20),
];

pub const PLAINS: &[ParallaxProp] = &[
    p(CloudBank, 0.35, 0.15, 0.65, 0.11, 0.10, 6.0, 0xfff0e0, 0xffd0c0, 0.20),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.14, 0.18, 0.0, 0x3c2c44, 0x6a485a, 0.26),
];

pub const SPIRIT: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.60, 0.10, 0.12, 2.8, 0x90d8e8, 0xd8f8ff, 0.16),
    p(WaterShimmer, 0.50, 0.84, 0.92, 0.08, 0.72, 1.8, 0x70fff0, 0xd8ffff, 0.20),
];

pub const VOLCANO: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.16, 0.70, 0.12, 0.14, 4.0, 0x381410, 0x802818, 0.24),
    p(DistantRidge, 0.50, 0.54, 1.25, 0.18, 0.22, 0.0, 0x200c0a, 0xff5018, 0.34),
];

pub const BRAZIL: &[ParallaxProp] = &[
    p(CloudBank, 0.35, 0.14, 0.60, 0.10, 0.12, 4.5, 0xffe8c8, 0xffffff, 0.18),
    p(WaterShimmer, 0.50, 0.72, 0.80, 0.06, 0.55, 2.2, 0x80e0ff, 0xfff0b0, 0.18),
];

pub const GREAT_WALL: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.70, 0.11, 0.12, 3.8, 0xeee4f0, 0xfff4e8, 0.20),
    p(DistantRidge, 0.50, 0.52, 1.25, 0.18, 0.20, 0.0, 0x2c2838, 0x544a60, 0.28),
];

pub const PETRA: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.12, 0.50, 0.08, 0.12, 2.8, 0xf0c090, 0xffe4c0, 0.14),
];

pub const CHRIST: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.18, 0.72, 0.12, 0.12, 5.2, 0xe8d8f0, 0xfff0d8, 0.20),
    p(DistantRidge, 0.50, 0.62, 1.25, 0.16, 0.20, 0.0, 0x262438, 0x524868, 0.24),
];

pub const TEXAS: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.65, 0.10, 0.12, 4.2, 0xffc8a8, 0xffe8c8, 0.18),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.14, 0.20, 0.0, 0x48241e, 0x804230, 0.24),
];

pub const CHICHEN: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.60, 0.10, 0.12, 3.0, 0xd8b8d0, 0xffd0c8, 0.16),
];

pub const COLOSSEUM: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.14, 0.60, 0.09, 0.12, 3.6, 0xffe0b8, 0xfff4d8, 0.16),
];

pub const TAJ: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.62, 0.10, 0.12, 2.8, 0xffe8ee, 0xffffff, 0.18),
    p(WaterShimmer, 0.50, 0.78, 0.44, 0.06, 0.68, 1.8, 0xffd8e8, 0xffffff, 0.20),
];

pub const PYRAMIDS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.16, 0.58, 0.09, 0.12, 4.0, 0xffc070, 0xffe8a0, 0.16),
    p(DistantRidge, 0.50, 0.60, 1.25, 0.14, 0.22, 0.0, 0x6a3c1c, 0xc87a38, 0.26),
];

pub const GARDENS: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.14, 0.60, 0.09, 0.12, 3.0, 0xc8f0e8, 0xffffff, 0.16),
    p(WaterShimmer, 0.50, 0.70, 0.75, 0.07, 0.62, 2.2, 0x90e8ff, 0xffffff, 0.20),
];

pub const ARTEMIS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.15, 0.60, 0.10, 0.12, 2.4, 0x406870, 0x90c8c8, 0.18),
];

pub const ZEUS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.55, 0.09, 0.12, 2.6, 0x584430, 0xc09860, 0.16),
];

pub const MAUSOLEUM: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.64, 0.10, 0.12, 3.2, 0xf8d8b0, 0xfff4e0, 0.18),
];

pub const COLOSSUS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.64, 0.10, 0.12, 4.4, 0xb8d8e8, 0xffe8c8, 0.18),
    p(WaterShimmer, 0.50, 0.74, 0.92, 0.08, 0.65, 2.5, 0x70d0f0, 0xffffff, 0.22),
];

pub const LIGHTHOUSE: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.66, 0.10, 0.12, 4.8, 0x2c3c58, 0x587098, 0.20),
    p(WaterShimmer, 0.50, 0.76, 0.92, 0.08, 0.68, 2.8, 0xffe090, 0x60a8e0, 0.24),
];
