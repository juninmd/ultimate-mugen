use super::super::MoteKind::*;
use super::super::Profile;
use super::frontiers_props::*;
use super::frontiers_props_b::*;
use super::*;

static GLACIER: Profile = Profile {
    floor: 0.75,
    parallax: GLACIER_AURORA,
    mist: &[
        mist(0.58, 0.16, 2.6, 0.24, 0x9ad8ee, 0.10, 5),
        fog_front(mist(0.89, 0.12, 3.4, 0.68, 0xd8f4ff, 0.07, 4)),
    ],
    motes: &[
        motes(Snow, 46, -18.0, 9.0, 2.0, [0.0, 0.98], 0xe0f6ff, 0.75),
        motes(Spark, 16, 2.0, 4.0, 1.4, [0.3, 0.95], 0x9cffe8, 0.7),
        in_front(motes(
            Snow,
            12,
            -26.0,
            16.0,
            3.2,
            [0.0, 1.0],
            0xffffff,
            0.55,
        )),
    ],
    glows: &[
        glow(0.135, 0.14, 0.075, 0xd8f0ff, 0.34, 0.08, 9.0),
        glow(0.42, 0.28, 0.12, 0x4affb0, 0.16, 0.4, 6.0),
        glow(0.68, 0.22, 0.10, 0x8a6cff, 0.14, 0.35, 7.0),
        glow(0.12, 0.80, 0.05, 0x6ae8e0, 0.22, 0.5, 2.2),
        glow(0.88, 0.82, 0.05, 0x6ae8e0, 0.22, 0.5, 2.6),
        glow(0.50, 0.86, 0.14, 0x30d8d0, 0.10, 0.4, 5.0),
    ],
    beams: &[
        beam(0.52, 0.10, -0.08, 0x9cffe8, 0.08, 12.0),
        beam(0.72, 0.07, 0.06, 0x9ad8ff, 0.06, 9.0),
    ],
};

static SKY: Profile = Profile {
    floor: 0.744,
    parallax: SKY_CLOUDS,
    mist: &[
        mist(0.46, 0.18, 3.0, 0.18, 0xfff4e4, 0.10, 5),
        fog_front(mist(0.90, 0.10, 4.0, 0.65, 0xffffff, 0.08, 4)),
    ],
    motes: &[
        motes(Petal, 32, -8.0, 12.0, 4.2, [0.05, 0.95], 0xffb8d2, 0.75),
        motes(Leaf, 14, -6.0, 10.0, 4.0, [0.2, 0.95], 0x9ad86a, 0.6),
        motes(Bird, 4, 0.0, 22.0, 6.0, [0.08, 0.34], 0x2c3440, 0.7),
        dust(16, 0xfff6dc, 0.4),
    ],
    glows: &[
        glow(0.79, 0.18, 0.10, 0xfff2c0, 0.34, 0.08, 8.0),
        glow(0.25, 0.52, 0.06, 0x8fd8ff, 0.12, 0.3, 5.0),
        glow(0.50, 0.72, 0.12, 0xffffff, 0.10, 0.2, 6.0),
        glow(0.06, 0.62, 0.04, 0xffd080, 0.25, 0.4, 2.9),
        glow(0.94, 0.62, 0.04, 0xffd080, 0.25, 0.4, 3.3),
    ],
    beams: &[
        beam(0.78, 0.12, -0.14, 0xfff0c0, 0.10, 11.0),
        beam(0.66, 0.07, -0.08, 0xfff6dc, 0.07, 8.0),
    ],
};

static ATLANTIS: Profile = Profile {
    floor: 0.776,
    parallax: ATLANTIS_CAUSTICS,
    mist: &[
        mist(0.56, 0.22, 2.2, 0.26, 0x1c8a9a, 0.12, 6),
        fog_front(mist(0.90, 0.12, 3.2, 0.68, 0x38d8d0, 0.07, 4)),
    ],
    motes: &[
        motes(Firefly, 34, 6.0, 3.0, 1.6, [0.12, 0.98], 0x9cffe8, 0.85),
        motes(Dust, 28, 3.0, 2.0, 1.4, [0.0, 0.8], 0x9cffe8, 0.35),
        motes(Petal, 10, 8.0, 4.0, 3.2, [0.2, 0.8], 0xff8a9a, 0.5),
        in_front(motes(Spark, 8, 14.0, 2.0, 1.6, [0.1, 1.0], 0x9cffe8, 0.65)),
    ],
    glows: &[
        glow(0.32, 0.42, 0.14, 0x38d8d0, 0.14, 0.35, 5.0),
        glow(0.74, 0.44, 0.16, 0x2a9ab0, 0.12, 0.3, 6.0),
        glow(0.36, 0.64, 0.04, 0xff6a7a, 0.24, 0.5, 2.8),
        glow(0.88, 0.66, 0.04, 0xffb07a, 0.24, 0.5, 3.2),
        glow(0.50, 0.80, 0.16, 0x38d8d0, 0.08, 0.3, 5.4),
        glow(0.16, 0.76, 0.045, 0x9cffe8, 0.20, 0.5, 3.6),
        glow(0.84, 0.78, 0.045, 0x9cffe8, 0.20, 0.5, 4.0),
    ],
    beams: &[
        beam(0.22, 0.10, 0.14, 0x9cffe8, 0.07, 11.0),
        beam(0.52, 0.09, 0.08, 0x9cffe8, 0.07, 9.0),
        beam(0.80, 0.10, -0.10, 0x9cffe8, 0.06, 13.0),
    ],
};

static FOUNDRY: Profile = Profile {
    floor: 0.748,
    parallax: FOUNDRY_GEARS,
    mist: &[
        mist(0.34, 0.20, 4.0, 0.22, 0x4a3c3a, 0.16, 6),
        fog_front(mist(0.88, 0.12, 5.0, 0.65, 0xc87a44, 0.08, 4)),
    ],
    motes: &[
        motes(Ember, 44, 20.0, 8.0, 1.7, [0.18, 1.0], 0xff9a3a, 0.9),
        motes(Dust, 24, -4.0, 14.0, 1.7, [0.0, 0.9], 0x9a8a80, 0.45),
        in_front(motes(Ember, 8, 36.0, 12.0, 2.5, [0.1, 1.0], 0xffd070, 0.7)),
    ],
    glows: &[
        glow(0.10, 0.70, 0.10, 0xff7a2a, 0.30, 0.55, 2.0),
        glow(0.31, 0.72, 0.08, 0xff7a2a, 0.26, 0.5, 2.4),
        glow(0.79, 0.71, 0.09, 0xff7a2a, 0.28, 0.5, 2.2),
        glow(0.90, 0.70, 0.10, 0xff7a2a, 0.30, 0.55, 2.6),
        glow(0.50, 0.58, 0.10, 0xffb05a, 0.16, 0.4, 4.0),
        glow(0.42, 0.24, 0.06, 0x3fb8a8, 0.18, 0.3, 3.2),
    ],
    beams: &[beam(0.42, 0.08, 0.04, 0x3fb8a8, 0.07, 9.0)],
};

static HOLLOW: Profile = Profile {
    floor: 0.757,
    parallax: HOLLOW_NIGHT,
    mist: &[
        mist(0.64, 0.18, 2.2, 0.24, 0x6a54a4, 0.12, 6),
        mist(0.88, 0.12, 3.4, 0.68, 0x8a78c8, 0.09, 5),
    ],
    motes: &[
        motes(Leaf, 28, -10.0, 10.0, 4.0, [0.05, 0.95], 0xd86a2a, 0.75),
        motes(Firefly, 12, 3.0, 4.0, 1.5, [0.35, 0.9], 0x9cff70, 0.8),
        motes(Dust, 18, 2.0, 6.0, 1.5, [0.1, 0.95], 0xd8c8ff, 0.4),
        motes(Petal, 8, -8.0, 8.0, 3.6, [0.1, 0.95], 0xffa050, 0.65),
    ],
    glows: &[
        glow(0.75, 0.24, 0.11, 0xe8e0c8, 0.26, 0.05, 10.0),
        glow(0.07, 0.77, 0.04, 0xff8a2a, 0.34, 0.55, 2.0),
        glow(0.92, 0.78, 0.04, 0xff8a2a, 0.34, 0.55, 2.4),
        glow(0.25, 0.83, 0.035, 0xff8a2a, 0.28, 0.55, 2.8),
        glow(0.73, 0.79, 0.035, 0xff8a2a, 0.28, 0.55, 3.1),
        glow(0.12, 0.55, 0.05, 0xffab4a, 0.18, 0.4, 4.2),
        glow(0.80, 0.57, 0.05, 0x8cff5a, 0.16, 0.4, 4.6),
    ],
    beams: &[beam(0.75, 0.12, -0.04, 0xe8dcff, 0.08, 12.0)],
};

static ORBITAL: Profile = Profile {
    floor: 0.748,
    parallax: ORBITAL_SPACE,
    mist: &[
        mist(0.68, 0.14, 1.4, 0.18, 0x1c3c70, 0.10, 5),
        fog_front(mist(0.92, 0.10, 2.0, 0.66, 0x3ce8ff, 0.06, 4)),
    ],
    motes: &[
        motes(Dust, 32, 1.0, 3.0, 1.4, [0.0, 0.9], 0xd8e8ff, 0.4),
        motes(Spark, 18, 2.0, 4.0, 1.4, [0.2, 0.9], 0x3ce8ff, 0.7),
        motes(Firefly, 10, 0.0, 2.0, 1.3, [0.1, 0.7], 0xffb84a, 0.7),
        in_front(motes(Dust, 8, -1.0, 5.0, 1.8, [0.0, 1.0], 0x9ad8ff, 0.35)),
    ],
    glows: &[
        glow(0.72, 0.56, 0.22, 0x3a8ae0, 0.12, 0.1, 9.0),
        glow(0.90, 0.16, 0.10, 0xffd27a, 0.28, 0.1, 7.0),
        glow(0.25, 0.26, 0.10, 0x3ce8ff, 0.16, 0.35, 3.2),
        glow(0.12, 0.74, 0.06, 0x3ce8ff, 0.26, 0.4, 2.4),
        glow(0.48, 0.74, 0.06, 0x3ce8ff, 0.26, 0.4, 2.8),
        glow(0.83, 0.74, 0.06, 0x3ce8ff, 0.26, 0.4, 2.6),
        glow(0.06, 0.80, 0.05, 0xffb84a, 0.20, 0.3, 3.6),
        glow(0.95, 0.76, 0.05, 0xff3a8a, 0.18, 0.35, 4.0),
    ],
    beams: &[beam(0.88, 0.10, -0.10, 0xffe2a0, 0.08, 12.0)],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    Some(match id {
        "glacier_lagoon" => &GLACIER,
        "sky_archipelago" => &SKY,
        "atlantis_depths" => &ATLANTIS,
        "steampunk_foundry" => &FOUNDRY,
        "haunted_hollow" => &HOLLOW,
        "orbital_station" => &ORBITAL,
        _ => return None,
    })
}
