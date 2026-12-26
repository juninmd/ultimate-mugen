#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParallaxKind {
    CloudBank,
    DistantRidge,
    WaterShimmer,
    AuroraCurtain,
    Waterfall,
    CausticBands,
    GearWheel,
    BubbleColumn,
    StarCluster,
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
    p(CloudBank, 0.25, 0.14, 0.45, 0.08, 0.12, 3.2, 0xf6c0b8, 0xffe4d0, 0.18),
    p(CloudBank, 0.72, 0.20, 0.52, 0.09, 0.10, 2.4, 0xffc8b0, 0xfff0d8, 0.14),
    p(DistantRidge, 0.50, 0.53, 1.25, 0.17, 0.18, 0.0, 0x26162c, 0x543058, 0.30),
    p(DistantRidge, 0.50, 0.59, 1.25, 0.15, 0.22, 0.0, 0x1e1226, 0x48264a, 0.28),
    p(WaterShimmer, 0.50, 0.82, 0.90, 0.06, 0.60, 1.2, 0xffb070, 0xffd8a0, 0.14),
];

pub const NEON: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.15, 0.65, 0.10, 0.12, 5.0, 0x1e2c58, 0x3080d0, 0.20),
    p(CloudBank, 0.28, 0.24, 0.55, 0.10, 0.10, 3.6, 0x241a4c, 0xff40c0, 0.14),
    p(DistantRidge, 0.50, 0.52, 1.25, 0.22, 0.20, 0.0, 0x0c1024, 0x20d8ff, 0.34),
    p(DistantRidge, 0.50, 0.60, 1.25, 0.20, 0.26, 0.0, 0x0a0c1c, 0xff40d0, 0.26),
    p(StarCluster, 0.50, 0.16, 0.95, 0.16, 0.06, 0.0, 0xd8f0ff, 0x80b8ff, 0.20),
    p(WaterShimmer, 0.50, 0.86, 0.95, 0.08, 0.72, 2.4, 0x30e8ff, 0xff40d0, 0.18),
];

pub const BAMBOO: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.55, 0.09, 0.12, 2.5, 0xc8f0e4, 0xe8fff8, 0.16),
    p(CloudBank, 0.76, 0.22, 0.50, 0.09, 0.10, 1.8, 0x9ad8c8, 0xd8fff0, 0.12),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x0a1e22, 0x1c4a48, 0.26),
    p(StarCluster, 0.50, 0.10, 0.90, 0.16, 0.06, 0.0, 0xe8fff8, 0x9ce8d8, 0.22),
    p(WaterShimmer, 0.56, 0.74, 0.36, 0.06, 0.68, 2.0, 0xb8f8ff, 0xffffff, 0.20),
    p(WaterShimmer, 0.50, 0.84, 0.80, 0.07, 0.62, 1.4, 0x8ad8c8, 0xe8fff8, 0.16),
];

pub const PLAINS: &[ParallaxProp] = &[
    p(CloudBank, 0.35, 0.15, 0.65, 0.11, 0.10, 6.0, 0xfff0e0, 0xffd0c0, 0.22),
    p(CloudBank, 0.72, 0.21, 0.58, 0.10, 0.10, 4.2, 0xffe4c8, 0xfff8e8, 0.16),
    p(DistantRidge, 0.50, 0.55, 1.25, 0.16, 0.18, 0.0, 0x3c2c44, 0x7a5268, 0.28),
    p(DistantRidge, 0.50, 0.61, 1.25, 0.14, 0.22, 0.0, 0x2a1e30, 0x6a4658, 0.26),
];

pub const SPIRIT: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.60, 0.10, 0.12, 2.8, 0x90d8e8, 0xd8f8ff, 0.18),
    p(CloudBank, 0.72, 0.24, 0.55, 0.09, 0.10, 2.0, 0x6ab8c8, 0xb8f0f0, 0.14),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.16, 0.20, 0.0, 0x061820, 0x1c5a60, 0.26),
    p(StarCluster, 0.50, 0.10, 0.92, 0.16, 0.06, 0.0, 0xe8ffff, 0x80e8e0, 0.20),
    p(WaterShimmer, 0.50, 0.84, 0.92, 0.08, 0.72, 1.8, 0x70fff0, 0xd8ffff, 0.22),
];

pub const VOLCANO: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.16, 0.70, 0.12, 0.14, 4.0, 0x381410, 0x9a3418, 0.26),
    p(CloudBank, 0.30, 0.24, 0.55, 0.10, 0.12, 2.8, 0x2a0e0a, 0x7a2414, 0.18),
    p(DistantRidge, 0.50, 0.52, 1.25, 0.20, 0.20, 0.0, 0x200c0a, 0xff5018, 0.36),
    p(DistantRidge, 0.50, 0.60, 1.25, 0.18, 0.24, 0.0, 0x180806, 0xd84010, 0.28),
    p(WaterShimmer, 0.50, 0.86, 0.90, 0.07, 0.62, 1.6, 0xff6a20, 0xffc060, 0.20),
];

pub const BRAZIL: &[ParallaxProp] = &[
    p(CloudBank, 0.35, 0.14, 0.60, 0.10, 0.12, 4.5, 0xffe8c8, 0xffffff, 0.20),
    p(CloudBank, 0.74, 0.20, 0.52, 0.09, 0.10, 3.2, 0xffd8c0, 0xfff4e8, 0.14),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x3a2440, 0x7a4660, 0.24),
    p(StarCluster, 0.50, 0.10, 0.92, 0.16, 0.06, 0.0, 0xfff8e8, 0xffd0e0, 0.16),
    p(WaterShimmer, 0.50, 0.72, 0.80, 0.06, 0.55, 2.2, 0x80e0ff, 0xfff0b0, 0.18),
    p(WaterShimmer, 0.50, 0.84, 0.86, 0.07, 0.62, 1.5, 0xffd090, 0xfff4c0, 0.14),
];

pub const GREAT_WALL: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.70, 0.11, 0.12, 3.8, 0xeee4f0, 0xfff4e8, 0.22),
    p(CloudBank, 0.74, 0.24, 0.60, 0.10, 0.10, 2.8, 0xd8cce0, 0xf8f0ff, 0.16),
    p(DistantRidge, 0.50, 0.50, 1.25, 0.20, 0.18, 0.0, 0x2c2838, 0x5e5472, 0.30),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.18, 0.24, 0.0, 0x201c2c, 0x4a4058, 0.26),
];

pub const PETRA: &[ParallaxProp] = &[
    p(CloudBank, 0.50, 0.12, 0.50, 0.08, 0.12, 2.8, 0xf0c090, 0xffe4c0, 0.16),
    p(CloudBank, 0.24, 0.20, 0.46, 0.08, 0.10, 2.0, 0xe0a878, 0xffd8b0, 0.12),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.20, 0.20, 0.0, 0x3a1e14, 0x9a5628, 0.28),
];

pub const CHRIST: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.18, 0.72, 0.12, 0.12, 5.2, 0xe8d8f0, 0xfff0d8, 0.22),
    p(CloudBank, 0.80, 0.26, 0.58, 0.10, 0.10, 3.6, 0xc8b8e0, 0xf0e0ff, 0.16),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.18, 0.18, 0.0, 0x262438, 0x5a4a72, 0.26),
    p(StarCluster, 0.50, 0.10, 0.92, 0.16, 0.06, 0.0, 0xfff8ff, 0xd8c8ff, 0.20),
    p(WaterShimmer, 0.50, 0.74, 0.90, 0.08, 0.66, 1.8, 0xffd070, 0x8ab8ff, 0.22),
];

pub const TEXAS: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.16, 0.65, 0.10, 0.12, 4.2, 0xffc8a8, 0xffe8c8, 0.20),
    p(CloudBank, 0.76, 0.24, 0.55, 0.09, 0.10, 3.0, 0xf0a888, 0xffd8b8, 0.14),
    p(DistantRidge, 0.50, 0.54, 1.25, 0.16, 0.18, 0.0, 0x48241e, 0x8a4632, 0.26),
    p(DistantRidge, 0.50, 0.60, 1.25, 0.14, 0.22, 0.0, 0x341a16, 0x74402c, 0.24),
];

pub const CHICHEN: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.60, 0.10, 0.12, 3.0, 0xd8b8d0, 0xffd0c8, 0.18),
    p(CloudBank, 0.78, 0.22, 0.52, 0.09, 0.10, 2.2, 0xb098c8, 0xe8d0e8, 0.14),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.16, 0.20, 0.0, 0x12201c, 0x2a4a3a, 0.26),
    p(StarCluster, 0.50, 0.10, 0.92, 0.18, 0.06, 0.0, 0xf8f4ff, 0xb8a8ff, 0.26),
    p(WaterShimmer, 0.50, 0.84, 0.88, 0.07, 0.62, 1.6, 0xc8b8ff, 0xfff0c0, 0.16),
];

pub const COLOSSEUM: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.14, 0.60, 0.09, 0.12, 3.6, 0xffe0b8, 0xfff4d8, 0.18),
    p(CloudBank, 0.76, 0.22, 0.50, 0.08, 0.10, 2.6, 0xf0c898, 0xffe8c0, 0.12),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x3a2a20, 0x8a5a36, 0.24),
];

pub const TAJ: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.62, 0.10, 0.12, 2.8, 0xffe8ee, 0xffffff, 0.20),
    p(CloudBank, 0.76, 0.22, 0.52, 0.09, 0.10, 2.0, 0xf0d8e0, 0xfff4f8, 0.14),
    p(StarCluster, 0.50, 0.08, 0.90, 0.14, 0.06, 0.0, 0xfff8ff, 0xffe0e8, 0.12),
    p(WaterShimmer, 0.50, 0.78, 0.44, 0.06, 0.68, 1.8, 0xffd8e8, 0xffffff, 0.22),
];

pub const PYRAMIDS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.16, 0.58, 0.09, 0.12, 4.0, 0xffc070, 0xffe8a0, 0.18),
    p(CloudBank, 0.80, 0.24, 0.50, 0.09, 0.10, 2.8, 0xe8a860, 0xffd888, 0.12),
    p(DistantRidge, 0.50, 0.54, 1.25, 0.16, 0.18, 0.0, 0x6a3c1c, 0xd08a48, 0.28),
    p(DistantRidge, 0.50, 0.60, 1.25, 0.14, 0.22, 0.0, 0x4a2a14, 0xa86a32, 0.24),
];

pub const GARDENS: &[ParallaxProp] = &[
    p(CloudBank, 0.40, 0.14, 0.60, 0.09, 0.12, 3.0, 0xc8f0e8, 0xffffff, 0.18),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x2a3c34, 0x5a7a68, 0.22),
    p(Waterfall, 0.36, 0.42, 0.20, 0.34, 0.22, 1.2, 0xd8fff8, 0xffffff, 0.24),
    p(Waterfall, 0.62, 0.38, 0.24, 0.38, 0.24, 1.5, 0xc8f8f0, 0xffffff, 0.22),
    p(WaterShimmer, 0.50, 0.70, 0.75, 0.07, 0.62, 2.2, 0x90e8ff, 0xffffff, 0.22),
    p(WaterShimmer, 0.50, 0.82, 0.85, 0.07, 0.64, 1.5, 0x88e0e8, 0xfff4c0, 0.16),
];

pub const ARTEMIS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.15, 0.60, 0.10, 0.12, 2.4, 0x406870, 0x90c8c8, 0.16),
    p(StarCluster, 0.50, 0.10, 0.94, 0.20, 0.06, 0.0, 0xf0ffff, 0xa8d8ff, 0.28),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.16, 0.20, 0.0, 0x0c1c20, 0x2a4c50, 0.26),
    p(WaterShimmer, 0.50, 0.74, 0.90, 0.08, 0.66, 1.8, 0x9ad8e0, 0xffe0a0, 0.20),
];

pub const ZEUS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.55, 0.09, 0.12, 2.6, 0x584430, 0xc09860, 0.16),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.14, 0.20, 0.0, 0x2a1c12, 0x6a4824, 0.24),
    p(WaterShimmer, 0.50, 0.82, 0.88, 0.07, 0.64, 1.4, 0xffc060, 0xffe8b0, 0.16),
];

pub const MAUSOLEUM: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.64, 0.10, 0.12, 3.2, 0xf8d8b0, 0xfff4e0, 0.18),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x3a3030, 0x8a7060, 0.22),
    p(WaterShimmer, 0.50, 0.80, 0.88, 0.07, 0.64, 1.6, 0xffe0b0, 0xb8e0ff, 0.16),
];

pub const COLOSSUS: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.64, 0.10, 0.12, 4.4, 0xb8d8e8, 0xffe8c8, 0.20),
    p(CloudBank, 0.78, 0.24, 0.55, 0.10, 0.10, 3.0, 0x6a98b8, 0xd8f0ff, 0.16),
    p(DistantRidge, 0.50, 0.56, 1.25, 0.16, 0.20, 0.0, 0x142430, 0x3a5a6a, 0.24),
    p(WaterShimmer, 0.50, 0.74, 0.92, 0.08, 0.65, 2.5, 0x70d0f0, 0xffffff, 0.24),
    p(WaterShimmer, 0.50, 0.84, 0.88, 0.07, 0.64, 1.6, 0x4aa8d8, 0xffd090, 0.16),
];

pub const LIGHTHOUSE: &[ParallaxProp] = &[
    p(CloudBank, 0.45, 0.14, 0.66, 0.10, 0.12, 4.8, 0x2c3c58, 0x587098, 0.22),
    p(CloudBank, 0.76, 0.26, 0.58, 0.10, 0.10, 3.2, 0x24304a, 0x506888, 0.16),
    p(DistantRidge, 0.50, 0.58, 1.25, 0.14, 0.20, 0.0, 0x101828, 0x2a3a54, 0.24),
    p(StarCluster, 0.50, 0.10, 0.94, 0.18, 0.06, 0.0, 0xe8f4ff, 0xa8c8ff, 0.26),
    p(WaterShimmer, 0.50, 0.76, 0.92, 0.08, 0.68, 2.8, 0xffe090, 0x60a8e0, 0.26),
    p(WaterShimmer, 0.50, 0.86, 0.88, 0.07, 0.65, 1.8, 0x4a90e0, 0xc8f0ff, 0.16),
];
