use super::super::MoteKind::*;
use super::super::Profile;
use super::*;

static ASHES: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.68, 0.14, 3.0, 0.25, 0xd84820, 0.12, 5)],
    motes: &[motes(
        Ember,
        22,
        12.0,
        10.0,
        2.6,
        [0.25, 0.95],
        0xff7a28,
        0.78,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0xff7a28, 0.34, 0.14, 2.4),
        glow(0.63, 0.70, 0.07, 0xff7a28, 0.34, 0.14, 2.8),
    ],
    beams: &[beam(0.50, 0.14, 0.0, 0xff8a3c, 0.08, 10.0)],
};

static CROWN: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.64, 0.12, 2.4, 0.22, 0xb82444, 0.10, 5)],
    motes: &[motes(
        Spark,
        18,
        7.0,
        8.0,
        2.4,
        [0.20, 0.92],
        0xffd24a,
        0.70,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0xffc844, 0.34, 0.12, 2.6),
        glow(0.63, 0.70, 0.07, 0xffc844, 0.34, 0.12, 2.9),
    ],
    beams: &[beam(0.50, 0.12, 0.0, 0xffc864, 0.08, 11.0)],
};

static MIRRORS: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.66, 0.12, 2.0, 0.22, 0x9c3478, 0.10, 5)],
    motes: &[motes(
        Petal,
        20,
        -6.0,
        12.0,
        3.6,
        [0.10, 0.92],
        0xff58a0,
        0.74,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0xff58a0, 0.32, 0.14, 2.3),
        glow(0.63, 0.70, 0.07, 0xff58a0, 0.32, 0.14, 2.7),
    ],
    beams: &[],
};

static FROST: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.72, 0.14, 3.4, 0.28, 0x8ce8ff, 0.12, 5)],
    motes: &[motes(
        Snow,
        26,
        -10.0,
        14.0,
        2.6,
        [0.05, 0.95],
        0xe4f8ff,
        0.78,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0x76e8ff, 0.34, 0.10, 3.0),
        glow(0.63, 0.70, 0.07, 0x76e8ff, 0.34, 0.10, 3.2),
    ],
    beams: &[beam(0.50, 0.12, 0.06, 0x9ceeff, 0.08, 12.0)],
};

static BLADE: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.70, 0.12, 2.2, 0.24, 0xa8c8e8, 0.10, 4)],
    motes: &[motes(
        Snow,
        18,
        -8.0,
        9.0,
        2.4,
        [0.08, 0.94],
        0xeef6ff,
        0.68,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0xa8d4ff, 0.30, 0.10, 3.1),
        glow(0.63, 0.70, 0.07, 0xa8d4ff, 0.30, 0.10, 3.4),
    ],
    beams: &[],
};

static TEMPEST: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.66, 0.14, 4.6, 0.28, 0x38b8b0, 0.11, 5)],
    motes: &[motes(
        Spark,
        28,
        -22.0,
        18.0,
        2.2,
        [0.02, 0.96],
        0xb8fff4,
        0.62,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0x40eed4, 0.34, 0.18, 2.0),
        glow(0.63, 0.70, 0.07, 0x40eed4, 0.34, 0.18, 2.2),
    ],
    beams: &[],
};

static PETALS: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.62, 0.12, 2.0, 0.20, 0xf0a8cc, 0.10, 5)],
    motes: &[motes(
        Petal,
        28,
        -7.0,
        13.0,
        3.8,
        [0.05, 0.95],
        0xff9cd0,
        0.78,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0xff94ca, 0.30, 0.10, 3.0),
        glow(0.63, 0.70, 0.07, 0xff94ca, 0.30, 0.10, 3.3),
    ],
    beams: &[beam(0.50, 0.12, -0.06, 0xffd0e8, 0.07, 11.0)],
};

static BLACK_MOON: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.68, 0.14, 2.4, 0.26, 0x582c88, 0.13, 5)],
    motes: &[motes(
        Spark,
        20,
        6.0,
        7.0,
        2.4,
        [0.15, 0.92],
        0xb276ff,
        0.72,
    )],
    glows: &[
        glow(0.37, 0.70, 0.07, 0xb276ff, 0.34, 0.14, 2.5),
        glow(0.63, 0.70, 0.07, 0xb276ff, 0.34, 0.14, 2.8),
    ],
    beams: &[],
};

static ECLIPSE: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.66, 0.16, 3.2, 0.28, 0xb01e3c, 0.14, 5)],
    motes: &[
        motes(Ember, 22, 10.0, 9.0, 2.6, [0.18, 0.95], 0xff3a60, 0.78),
        motes(Spark, 14, 6.0, -8.0, 2.2, [0.12, 0.88], 0xffe098, 0.70),
    ],
    glows: &[
        glow(0.50, 0.31, 0.15, 0xff3a60, 0.36, 0.08, 6.0),
        glow(0.37, 0.70, 0.07, 0xff4668, 0.36, 0.14, 2.2),
        glow(0.63, 0.70, 0.07, 0xff4668, 0.36, 0.14, 2.5),
    ],
    beams: &[beam(0.50, 0.16, 0.0, 0xff5a74, 0.10, 9.0)],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    match id {
        "finale/house_ashes" => Some(&ASHES),
        "finale/house_crown" => Some(&CROWN),
        "finale/house_mirrors" => Some(&MIRRORS),
        "finale/house_frost" => Some(&FROST),
        "finale/house_blade" => Some(&BLADE),
        "finale/house_tempest" => Some(&TEMPEST),
        "finale/house_petals" => Some(&PETALS),
        "finale/house_black_moon" => Some(&BLACK_MOON),
        "finale/house_eclipse" => Some(&ECLIPSE),
        _ => None,
    }
}
