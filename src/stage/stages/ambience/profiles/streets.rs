use super::super::MoteKind::*;
use super::super::Profile;
use super::*;

static JUNKYARD: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[
        mist(0.62, 0.14, 3.2, 0.24, 0xd88854, 0.11, 5),
        fog_front(mist(0.92, 0.08, 4.0, 0.65, 0xc87a48, 0.06, 4)),
    ],
    motes: &[
        motes(Ember, 14, 8.0, 12.0, 2.2, [0.45, 0.92], 0xffaa44, 0.65),
        dust(26, 0xffd090, 0.42),
    ],
    glows: &[
        glow(0.50, 0.46, 0.14, 0xffc864, 0.26, 0.06, 8.0),
        glow(0.41, 0.67, 0.05, 0xffb848, 0.24, 0.14, 2.6),
        glow(0.59, 0.67, 0.05, 0xffb848, 0.24, 0.14, 3.1),
    ],
    beams: &[beam(0.50, 0.14, -0.08, 0xffc878, 0.08, 10.0)],
};

static STREET_BAR: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[fog_front(mist(0.90, 0.08, 2.2, 0.55, 0xffc888, 0.05, 4))],
    motes: &[
        motes(Firefly, 12, 4.0, 8.0, 2.4, [0.18, 0.76], 0xffe488, 0.70),
        dust(18, 0xffd49a, 0.32),
    ],
    glows: &[
        glow(0.28, 0.64, 0.08, 0xffbe54, 0.28, 0.10, 3.0),
        glow(0.50, 0.64, 0.08, 0xffbe54, 0.28, 0.10, 3.4),
        glow(0.72, 0.64, 0.08, 0xffbe54, 0.28, 0.10, 2.8),
        glow(0.25, 0.22, 0.04, 0xffe688, 0.24, 0.16, 2.1),
        glow(0.75, 0.22, 0.04, 0xffe688, 0.24, 0.16, 2.5),
    ],
    beams: &[],
};

static STREET_RESTAURANT: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.68, 0.10, 1.8, 0.22, 0x3a4068, 0.09, 4)],
    motes: &[
        dust(20, 0xffe0a8, 0.30),
        motes(Firefly, 8, 3.0, 5.0, 2.0, [0.28, 0.80], 0xffd888, 0.55),
    ],
    glows: &[
        glow(0.27, 0.60, 0.09, 0xffc062, 0.30, 0.08, 3.6),
        glow(0.50, 0.60, 0.09, 0xffc062, 0.30, 0.08, 4.0),
        glow(0.73, 0.60, 0.09, 0xffc062, 0.30, 0.08, 3.2),
        glow(0.06, 0.40, 0.06, 0xffda84, 0.32, 0.10, 2.7),
        glow(0.94, 0.40, 0.06, 0xffda84, 0.32, 0.10, 2.9),
    ],
    beams: &[],
};

static BARBERSHOP: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.56, 0.12, 2.6, 0.20, 0xffb890, 0.09, 5)],
    motes: &[
        motes(Leaf, 10, -8.0, 11.0, 3.5, [0.08, 0.92], 0xd88248, 0.62),
        dust(18, 0xffe0b8, 0.34),
    ],
    glows: &[
        glow(0.30, 0.62, 0.08, 0xffca72, 0.26, 0.08, 3.5),
        glow(0.70, 0.62, 0.08, 0xffca72, 0.26, 0.08, 3.8),
        glow(0.44, 0.62, 0.04, 0xff5462, 0.26, 0.18, 1.8),
        glow(0.56, 0.62, 0.04, 0x4a8aff, 0.26, 0.18, 1.8),
        glow(0.06, 0.38, 0.05, 0xffd680, 0.30, 0.12, 2.6),
    ],
    beams: &[beam(0.24, 0.10, 0.12, 0xffc888, 0.07, 11.0)],
};

static FOOTBALL_PITCH: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.48, 0.12, 2.8, 0.20, 0x9ac8ff, 0.08, 5)],
    motes: &[
        motes(Spark, 22, -6.0, 14.0, 2.4, [0.22, 0.85], 0xffe244, 0.62),
        motes(Spark, 14, -5.0, -10.0, 2.2, [0.25, 0.82], 0x46e078, 0.56),
        dust(20, 0xe8f6ff, 0.32),
    ],
    glows: &[
        glow(0.10, 0.09, 0.09, 0xe8f6ff, 0.38, 0.05, 4.0),
        glow(0.35, 0.09, 0.09, 0xe8f6ff, 0.38, 0.05, 4.3),
        glow(0.66, 0.09, 0.09, 0xe8f6ff, 0.38, 0.05, 3.8),
        glow(0.90, 0.09, 0.09, 0xe8f6ff, 0.38, 0.05, 4.1),
    ],
    beams: &[
        beam(0.12, 0.11, 0.22, 0xd8f0ff, 0.09, 9.0),
        beam(0.88, 0.11, -0.22, 0xd8f0ff, 0.09, 9.5),
    ],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    match id {
        "junkyard" => Some(&JUNKYARD),
        "street_bar" => Some(&STREET_BAR),
        "street_restaurant" => Some(&STREET_RESTAURANT),
        "barbershop" => Some(&BARBERSHOP),
        "football_pitch" => Some(&FOOTBALL_PITCH),
        _ => None,
    }
}
