use super::super::MoteKind::*;
use super::super::Profile;
use super::*;

static TAJ: Profile = Profile {
    floor: 0.755,
    parallax: super::super::parallax::TAJ,
    mist: &[
        mist(0.60, 0.20, 3.0, 0.3, 0xffe8ee, 0.10, 5),
        mist(0.80, 0.14, 3.0, 0.4, 0xffffff, 0.14, 5),
    ],
    motes: &[
        motes(Petal, 14, -7.0, 8.0, 4.0, [0.0, 0.95], 0xffd0e0, 0.7),
        motes(Dust, 16, 2.0, 10.0, 1.5, [0.3, 0.95], 0xffffff, 0.4),
        motes(Dust, 12, 2.0, 10.0, 1.5, [0.3, 0.95], 0xfff8ff, 0.35),
    ],
    glows: &[
        glow(0.68, 0.48, 0.10, 0xffe8c0, 0.30, 0.1, 9.0),
        glow(0.50, 0.78, 0.14, 0xffe8d8, 0.08, 0.1, 9.0),
        glow(0.26, 0.42, 0.07, 0xffe8c8, 0.18, 0.2, 7.0),
    ],
    beams: &[
        beam(0.72, 0.10, -0.06, 0xfff4e0, 0.09, 12.0),
        beam(0.66, 0.06, -0.10, 0xfff4e0, 0.07, 9.0),
        beam(0.30, 0.07, 0.10, 0xfff8e8, 0.06, 10.0),
    ],
};

static GIZA: Profile = Profile {
    floor: 0.787,
    parallax: super::super::parallax::PYRAMIDS,
    mist: &[
        mist(0.55, 0.16, 5.0, 0.3, 0xf0c080, 0.14, 5),
        mist(0.82, 0.12, 6.0, 0.6, 0xf0c080, 0.12, 4),
    ],
    motes: &[
        motes(Dust, 44, 2.0, 30.0, 1.6, [0.3, 1.0], 0xf0c890, 0.55),
        motes(Dust, 20, 2.0, 26.0, 1.7, [0.25, 1.0], 0xffdca8, 0.5),
    ],
    glows: &[
        glow(0.75, 0.34, 0.12, 0xffd860, 0.32, 0.15, 8.0),
        glow(0.24, 0.42, 0.09, 0xffc060, 0.18, 0.2, 7.0),
    ],
    beams: &[
        beam(0.75, 0.10, -0.08, 0xffe0a0, 0.09, 12.0),
        beam(0.26, 0.08, 0.10, 0xffe4b0, 0.06, 10.0),
    ],
};

static HANGING: Profile = Profile {
    floor: 0.795,
    parallax: super::super::parallax::GARDENS,
    mist: &[
        mist(0.65, 0.24, 3.0, 0.3, 0xe0f4ec, 0.12, 5),
        mist(0.42, 0.14, 3.0, 0.2, 0xd8f4f0, 0.09, 5),
    ],
    motes: &[
        motes(Petal, 16, -6.0, 6.0, 4.0, [0.0, 0.95], 0xffb0d0, 0.7),
        motes(Bird, 3, 0.0, 12.0, 6.0, [0.08, 0.3], 0x203028, 0.6),
        dust(14, 0xfff8d0, 0.4),
        motes(Leaf, 10, -8.0, 8.0, 4.0, [0.1, 0.9], 0x7ad090, 0.55),
    ],
    glows: &[
        glow(0.75, 0.46, 0.04, 0xa0f0ff, 0.15, 0.4, 2.2),
        glow(0.59, 0.67, 0.035, 0xa0f0ff, 0.12, 0.4, 2.6),
        glow(0.36, 0.72, 0.03, 0xa0f0ff, 0.10, 0.3, 3.0),
        glow(0.18, 0.40, 0.06, 0xffe090, 0.22, 0.3, 4.0),
        glow(0.84, 0.38, 0.06, 0xffe090, 0.22, 0.3, 4.6),
    ],
    beams: &[
        beam(0.50, 0.12, 0.05, 0xf0ffd8, 0.08, 10.0),
        beam(0.85, 0.08, -0.05, 0xf0ffd8, 0.07, 12.0),
        beam(0.30, 0.06, 0.08, 0xf0ffd8, 0.06, 9.0),
    ],
};

static ARTEMIS: Profile = Profile {
    floor: 0.8,
    parallax: super::super::parallax::ARTEMIS,
    mist: &[
        mist(0.60, 0.18, 3.0, 0.3, 0x9ccfd8, 0.12, 5),
        fog_front(mist(0.92, 0.10, 5.0, 0.7, 0xa8d0c8, 0.08, 4)),
    ],
    motes: &[
        motes(Dust, 16, 2.0, 4.0, 1.5, [0.1, 0.9], 0xe0f8f0, 0.4),
        motes(Leaf, 8, -9.0, 7.0, 4.0, [0.0, 0.95], 0x78b878, 0.6),
        motes(Petal, 6, -8.0, 4.0, 3.5, [0.0, 0.9], 0xf8fff8, 0.6),
        motes(Firefly, 8, 4.0, 4.0, 1.5, [0.2, 0.85], 0xc8fff8, 0.75),
    ],
    glows: &[
        glow(0.266, 0.138, 0.08, 0xe0f0ff, 0.30, 0.05, 9.0),
        glow(0.69, 0.53, 0.05, 0xffd870, 0.20, 0.1, 7.0),
        glow(0.263, 0.69, 0.04, 0xffb050, 0.40, 0.6, 1.2),
        glow(0.335, 0.70, 0.03, 0xffb050, 0.30, 0.6, 1.4),
        glow(0.50, 0.69, 0.04, 0xffb050, 0.40, 0.6, 1.1),
        glow(0.676, 0.69, 0.03, 0xffb050, 0.30, 0.6, 1.5),
        glow(0.742, 0.69, 0.04, 0xffb050, 0.40, 0.6, 1.3),
        glow(0.885, 0.70, 0.03, 0xffb050, 0.30, 0.6, 1.6),
        glow(0.50, 0.56, 0.08, 0xffd870, 0.16, 0.2, 7.0),
    ],
    beams: &[
        beam(0.266, 0.10, 0.08, 0xe0f0ff, 0.08, 12.0),
        beam(0.50, 0.07, 0.04, 0xd8f0ff, 0.06, 10.0),
    ],
};

static ZEUS: Profile = Profile {
    floor: 0.805,
    parallax: super::super::parallax::ZEUS,
    mist: &[mist(0.55, 0.25, 2.0, 0.2, 0xffe0b0, 0.08, 4)],
    motes: &[
        motes(Dust, 18, 1.0, 4.0, 1.5, [0.1, 0.8], 0xfff0d0, 0.4),
        motes(Ember, 10, 8.0, 3.0, 1.4, [0.35, 0.8], 0xffc060, 0.75),
    ],
    glows: &[
        glow(0.158, 0.34, 0.04, 0xffb050, 0.35, 0.5, 1.6),
        glow(0.272, 0.43, 0.03, 0xffb050, 0.30, 0.5, 1.9),
        glow(0.323, 0.43, 0.03, 0xffb050, 0.30, 0.5, 1.7),
        glow(0.727, 0.42, 0.03, 0xffb050, 0.30, 0.5, 2.1),
        glow(0.84, 0.35, 0.04, 0xffb050, 0.35, 0.5, 1.5),
        glow(0.50, 0.36, 0.18, 0xffc060, 0.12, 0.15, 6.0),
        glow(0.50, 0.62, 0.10, 0xffb050, 0.16, 0.3, 5.0),
    ],
    beams: &[beam(0.50, 0.08, 0.04, 0xffe0a0, 0.07, 10.0)],
};

static MAUSOLEUM: Profile = Profile {
    floor: 0.815,
    parallax: super::super::parallax::MAUSOLEUM,
    mist: &[
        mist(0.52, 0.12, 4.0, 0.5, 0xf8d8b8, 0.12, 4),
        mist(0.80, 0.12, 4.0, 0.5, 0xf0e0c0, 0.10, 4),
    ],
    motes: &[
        motes(Dust, 26, 2.0, 16.0, 1.6, [0.2, 1.0], 0xf0dcb0, 0.5),
        motes(Bird, 2, 0.0, 14.0, 6.0, [0.08, 0.25], 0x303030, 0.6),
        motes(Dust, 14, 2.0, 12.0, 1.5, [0.25, 0.95], 0xffe8c8, 0.4),
    ],
    glows: &[
        glow(0.75, 0.42, 0.10, 0xffd8a0, 0.30, 0.1, 8.0),
        glow(0.24, 0.44, 0.07, 0xffe0b8, 0.18, 0.2, 7.0),
    ],
    beams: &[
        beam(0.74, 0.10, -0.10, 0xffe8b8, 0.09, 12.0),
        beam(0.26, 0.07, 0.08, 0xfff0d0, 0.06, 10.0),
    ],
};

static RHODES: Profile = Profile {
    floor: 0.745,
    parallax: super::super::parallax::COLOSSUS,
    mist: &[
        mist(0.25, 0.30, 4.0, 0.2, 0x3a7a88, 0.14, 6),
        fog_front(mist(0.75, 0.10, 6.0, 0.6, 0x9ad8e0, 0.08, 4)),
    ],
    motes: &[
        motes(Dust, 34, -40.0, -8.0, 1.0, [0.0, 0.85], 0xb8e8ff, 0.35),
        motes(Spark, 10, -8.0, 16.0, 1.6, [0.2, 0.9], 0xf0e8a0, 0.7),
    ],
    glows: &[
        glow(0.449, 0.064, 0.07, 0xff7040, 0.40, 0.3, 2.0),
        glow(0.80, 0.38, 0.08, 0xc8a8ff, 0.25, 0.9, 4.5),
        glow(0.50, 0.62, 0.08, 0xff9060, 0.12, 0.4, 2.5),
        glow(0.22, 0.64, 0.06, 0xffa050, 0.24, 0.5, 2.2),
        glow(0.78, 0.62, 0.06, 0xffa050, 0.24, 0.5, 2.6),
    ],
    beams: &[beam(0.44, 0.08, -0.06, 0xffd090, 0.07, 9.0)],
};

static PHAROS: Profile = Profile {
    floor: 0.787,
    parallax: super::super::parallax::LIGHTHOUSE,
    mist: &[
        mist(0.55, 0.12, 4.0, 0.3, 0x9ab8d0, 0.10, 5),
        mist(0.72, 0.10, 6.0, 0.5, 0x6a8ab0, 0.08, 4),
    ],
    motes: &[
        motes(Dust, 30, -2.0, 0.0, 1.0, [0.0, 0.5], 0xf0f8ff, 0.35),
        motes(Dust, 16, -3.0, 2.0, 1.2, [0.0, 0.55], 0xd8ecff, 0.4),
    ],
    glows: &[
        glow(0.347, 0.138, 0.07, 0xffe8a0, 0.55, 0.15, 2.4),
        glow(0.206, 0.154, 0.05, 0xd8e0f0, 0.15, 0.05, 10.0),
        glow(0.80, 0.72, 0.05, 0xc8f0ff, 0.10, 0.5, 2.8),
        glow(0.66, 0.62, 0.07, 0x80b8ff, 0.14, 0.3, 5.0),
        glow(0.50, 0.44, 0.05, 0xffe0a0, 0.18, 0.45, 2.6),
    ],
    beams: &[beam(0.347, 0.08, 0.22, 0xffe4a0, 0.08, 5.0)],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    Some(match id {
        "taj_mahal" => &TAJ,
        "pyramids_giza" => &GIZA,
        "hanging_gardens" => &HANGING,
        "temple_artemis" => &ARTEMIS,
        "statue_zeus" => &ZEUS,
        "mausoleum_halicarnassus" => &MAUSOLEUM,
        "colossus_rhodes" => &RHODES,
        "lighthouse_alexandria" => &PHAROS,
        "paris" => &super::paris::PARIS,
        _ => return None,
    })
}
