use super::super::MoteKind::*;
use super::super::Profile;
use super::*;

static DOJO: Profile = Profile {
    floor: 0.765,
    parallax: super::super::parallax::DOJO,
    mist: &[mist(0.66, 0.16, 4.0, 0.3, 0xd8b0e0, 0.12, 5)],
    motes: &[
        motes(Petal, 26, -9.0, 10.0, 4.5, [0.05, 0.95], 0xffc2d4, 0.8),
        motes(Firefly, 8, 3.0, 4.0, 1.4, [0.5, 0.8], 0xffb060, 0.8),
        in_front(motes(Petal, 6, -16.0, 16.0, 6.0, [0.0, 1.0], 0xffd6e2, 0.7)),
    ],
    glows: &[
        glow(0.147, 0.34, 0.035, 0xffa040, 0.50, 0.30, 2.6),
        glow(0.325, 0.425, 0.030, 0xffa040, 0.45, 0.30, 3.1),
        glow(0.325, 0.537, 0.025, 0xffa040, 0.40, 0.30, 2.9),
        glow(0.407, 0.547, 0.025, 0xffa040, 0.40, 0.30, 3.3),
        glow(0.03, 0.55, 0.06, 0xffc070, 0.30, 0.20, 4.0),
        glow(0.845, 0.29, 0.05, 0xffc070, 0.40, 0.10, 6.0),
    ],
    beams: &[beam(0.84, 0.08, -0.14, 0xffc890, 0.09, 10.0)],
};

static NEON: Profile = Profile {
    floor: 0.745,
    parallax: super::super::parallax::NEON,
    mist: &[mist(0.70, 0.16, 6.0, 0.4, 0x3c5fa8, 0.16, 6)],
    motes: &[
        motes(Dust, 36, -26.0, 24.0, 1.2, [0.0, 0.9], 0x9ad8ff, 0.5),
        motes(Spark, 8, 6.0, 6.0, 1.3, [0.5, 0.95], 0xff60d0, 0.8),
    ],
    glows: &[
        glow(0.25, 0.16, 0.05, 0x30e8ff, 0.30, 0.5, 1.7),
        glow(0.20, 0.17, 0.04, 0xffb030, 0.25, 0.5, 1.9),
        glow(0.56, 0.37, 0.05, 0xff30d0, 0.30, 0.5, 2.3),
        glow(0.70, 0.52, 0.04, 0x30e8ff, 0.25, 0.5, 1.9),
        glow(0.84, 0.43, 0.04, 0xff30d0, 0.25, 0.5, 2.1),
        glow(0.048, 0.30, 0.03, 0xffb030, 0.35, 0.3, 2.4),
        glow(0.158, 0.38, 0.03, 0xffb030, 0.35, 0.3, 2.8),
        glow(0.66, 0.20, 0.06, 0x40e0ff, 0.18, 0.4, 3.0),
        glow(0.30, 0.88, 0.10, 0xff40d0, 0.10, 0.6, 3.0),
        glow(0.72, 0.90, 0.10, 0x30e8ff, 0.10, 0.6, 3.5),
    ],
    beams: &[],
};

static BAMBOO: Profile = Profile {
    floor: 0.75,
    parallax: super::super::parallax::BAMBOO,
    mist: &[
        mist(0.55, 0.30, 3.0, 0.2, 0x9fe8d0, 0.14, 6),
        fog_front(mist(0.88, 0.12, 5.0, 0.7, 0xa0d8c8, 0.08, 4)),
    ],
    motes: &[
        motes(Firefly, 22, 2.0, 3.0, 1.5, [0.4, 0.9], 0xd8ff90, 0.9),
        motes(Leaf, 12, -11.0, 8.0, 4.0, [0.0, 0.95], 0x6fc080, 0.7),
    ],
    glows: &[
        glow(0.62, 0.12, 0.09, 0xe8f8ff, 0.30, 0.05, 9.0),
        glow(0.56, 0.66, 0.05, 0xc8f8ff, 0.12, 0.3, 2.2),
        glow(0.56, 0.74, 0.08, 0xa8f0ff, 0.14, 0.5, 3.4),
        glow(0.197, 0.52, 0.02, 0xd8ff90, 0.30, 0.6, 2.0),
        glow(0.70, 0.64, 0.02, 0xd8ff90, 0.30, 0.6, 2.7),
    ],
    beams: &[beam(0.60, 0.10, -0.10, 0xd8f0ff, 0.10, 11.0), beam(0.72, 0.07, -0.06, 0xd8f0ff, 0.07, 8.0)],
};

static PLAINS: Profile = Profile {
    floor: 0.765,
    parallax: super::super::parallax::PLAINS,
    mist: &[mist(0.62, 0.16, 4.0, 0.2, 0xe8d0d8, 0.12, 5)],
    motes: &[
        motes(Bird, 5, 0.0, 22.0, 6.0, [0.12, 0.4], 0x2a2a38, 0.7),
        motes(Dust, 22, 3.0, 18.0, 1.5, [0.45, 0.95], 0xfff0c0, 0.5),
    ],
    glows: &[],
    beams: &[beam(0.30, 0.14, 0.12, 0xfff2c8, 0.10, 12.0)],
};

static SPIRIT: Profile = Profile {
    floor: 0.79,
    parallax: super::super::parallax::SPIRIT,
    mist: &[
        mist(0.66, 0.24, 3.5, 0.3, 0x70d8d8, 0.12, 6),
        fog_front(mist(0.90, 0.10, 6.0, 0.7, 0x80d8e8, 0.08, 4)),
    ],
    motes: &[
        motes(Firefly, 30, 7.0, 4.0, 1.7, [0.1, 0.95], 0x80ffe8, 0.9),
        motes(Petal, 10, -6.0, 8.0, 4.0, [0.0, 0.9], 0xffb8d8, 0.6),
    ],
    glows: &[
        glow(0.715, 0.07, 0.07, 0xd8f0ff, 0.22, 0.1, 9.0),
        glow(0.50, 0.60, 0.12, 0x60f0e8, 0.20, 0.3, 4.0),
        glow(0.16, 0.52, 0.05, 0x60fff0, 0.30, 0.25, 3.0),
        glow(0.885, 0.51, 0.05, 0x60fff0, 0.30, 0.25, 3.3),
        glow(0.32, 0.56, 0.03, 0x60fff0, 0.25, 0.3, 3.4),
        glow(0.455, 0.53, 0.025, 0x60fff0, 0.22, 0.3, 2.9),
        glow(0.57, 0.53, 0.025, 0x60fff0, 0.22, 0.3, 3.7),
        glow(0.67, 0.56, 0.03, 0x60fff0, 0.25, 0.3, 3.1),
        glow(0.07, 0.22, 0.02, 0x60fff0, 0.25, 0.6, 2.2),
        glow(0.96, 0.28, 0.02, 0x60fff0, 0.25, 0.6, 2.6),
    ],
    beams: &[beam(0.715, 0.08, -0.06, 0xd8f8ff, 0.07, 10.0)],
};

static VOLCANO: Profile = Profile {
    floor: 0.755,
    parallax: super::super::parallax::VOLCANO,
    mist: &[
        mist(0.18, 0.20, 2.5, 0.2, 0x8a2418, 0.14, 5),
        mist(0.50, 0.22, 3.0, 0.25, 0x402018, 0.20, 5),
        fog_front(mist(0.92, 0.10, 4.0, 0.7, 0xff6020, 0.07, 4)),
    ],
    motes: &[
        motes(Ember, 42, 20.0, 9.0, 1.7, [0.2, 1.0], 0xff7020, 0.9),
        motes(Dust, 14, -8.0, 14.0, 1.8, [0.05, 0.8], 0x6a5a58, 0.4),
    ],
    glows: &[
        glow(0.50, 0.25, 0.18, 0xff8a30, 0.32, 0.5, 2.4),
        glow(0.50, 0.36, 0.08, 0xffd060, 0.30, 0.6, 1.6),
        glow(0.56, 0.62, 0.10, 0xff6020, 0.22, 0.4, 2.0),
        glow(0.12, 0.45, 0.04, 0xff7020, 0.25, 0.5, 1.9),
        glow(0.91, 0.50, 0.04, 0xff7020, 0.25, 0.5, 2.1),
        glow(0.15, 0.90, 0.12, 0xff6020, 0.22, 0.5, 1.8),
        glow(0.85, 0.90, 0.12, 0xff6020, 0.22, 0.5, 2.0),
        glow(0.50, 0.94, 0.10, 0xff6020, 0.18, 0.5, 1.9),
    ],
    beams: &[beam(0.50, 0.16, 0.04, 0xff7030, 0.08, 6.0)],
};

static BRAZIL: Profile = Profile {
    floor: 0.745,
    parallax: super::super::parallax::BRAZIL,
    mist: &[
        mist(0.40, 0.14, 3.0, 0.15, 0xe8b8d8, 0.10, 5),
        mist(0.62, 0.20, 4.0, 0.25, 0xffd0c0, 0.10, 5),
    ],
    motes: &[
        motes(Bird, 2, 0.0, 18.0, 6.0, [0.08, 0.3], 0x202830, 0.7),
        motes(Petal, 14, -8.0, 6.0, 4.0, [0.1, 0.95], 0xc890ff, 0.6),
        motes(Petal, 10, -8.0, 8.0, 4.0, [0.1, 0.95], 0xffd840, 0.6),
        motes(Dust, 18, 3.0, 12.0, 1.5, [0.3, 0.95], 0xffe8a8, 0.5),
    ],
    glows: &[
        glow(0.27, 0.27, 0.07, 0xffb050, 0.24, 0.1, 9.0),
        glow(0.12, 0.43, 0.035, 0xffc060, 0.30, 0.15, 5.0),
        glow(0.29, 0.50, 0.035, 0xffc060, 0.30, 0.15, 4.6),
        glow(0.52, 0.50, 0.035, 0xffc060, 0.30, 0.15, 5.3),
        glow(0.65, 0.50, 0.035, 0xffc060, 0.30, 0.15, 4.9),
        glow(0.727, 0.44, 0.03, 0xffc060, 0.30, 0.15, 5.1),
        glow(0.81, 0.43, 0.03, 0xffc060, 0.30, 0.15, 4.4),
        glow(0.897, 0.44, 0.03, 0xffc060, 0.30, 0.15, 5.6),
    ],
    beams: &[beam(0.27, 0.10, 0.08, 0xffd890, 0.08, 10.0)],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    Some(match id {
        "dojo" => &DOJO,
        "neon" => &NEON,
        "bamboo" => &BAMBOO,
        "plains" => &PLAINS,
        "spirit" => &SPIRIT,
        "volcano" => &VOLCANO,
        "brazil" => &BRAZIL,
        _ => return None,
    })
}
