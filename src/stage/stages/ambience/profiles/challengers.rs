use super::super::MoteKind::*;
use super::super::Profile;
use super::*;
use crate::stages::finale::{
    BELL_FIELD, BLACK_MOON_ALTAR, CALDERA, CROWN_FALL, FROST_SANCTUM, FROZEN_CROWN, GHOST_DECK,
    IRON_COURT, LOTUS, LOTUS_CRIMSON, LOTUS_SPECTRAL, MIRROR_GARDEN, MOONLESS_SHRINE, PETAL_EYE,
    PETAL_SANCTUM, STORM_EYE, TEMPEST_DECK, WHITE_COURT,
};

static LOTUS_TEMPLE: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.72, 0.16, 4.0, 0.3, 0xe060a0, 0.12, 5)],
    motes: &[
        motes(Petal, 34, -8.0, 9.0, 4.2, [0.05, 0.95], 0xff6aa8, 0.8),
        motes(Firefly, 10, 3.0, 4.0, 1.5, [0.45, 0.85], 0xffd0e8, 0.8),
    ],
    glows: &[glow(0.5, 0.26, 0.16, 0xff5a9a, 0.24, 0.25, 4.0)],
    beams: &[],
};
static LOTUS_SHADOW: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.70, 0.18, -5.0, 0.3, 0xc04080, 0.14, 6)],
    motes: &[
        motes(Petal, 38, -10.0, -8.0, 4.0, [0.0, 0.95], 0xff3a70, 0.75),
        in_front(motes(Petal, 8, -18.0, 14.0, 5.5, [0.0, 1.0], 0xff9ac0, 0.6)),
    ],
    glows: &[glow(0.5, 0.28, 0.20, 0xd02060, 0.28, 0.4, 2.8)],
    beams: &[beam(0.35, 0.06, -0.1, 0xff80b0, 0.07, 8.0)],
};
static LOTUS_SPIRIT: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.75, 0.15, 5.0, 0.3, 0x40d0e0, 0.12, 5)],
    motes: &[
        motes(Spark, 32, 16.0, -7.0, 1.6, [0.1, 0.95], 0x70e8ff, 0.85),
        motes(Petal, 16, -12.0, 10.0, 4.0, [0.0, 0.9], 0xb0f0ff, 0.65),
    ],
    glows: &[glow(0.5, 0.24, 0.20, 0x30c8ff, 0.26, 0.45, 3.2)],
    beams: &[],
};
static HURRICANE: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.74, 0.16, 9.0, 0.3, 0x9ad8d0, 0.14, 6)],
    motes: &[
        motes(Dust, 26, 1.0, 26.0, 1.6, [0.1, 0.95], 0xd0fff4, 0.55),
        motes(Spark, 12, 9.0, 12.0, 1.4, [0.3, 0.9], 0x8ffff0, 0.7),
    ],
    glows: &[glow(0.5, 0.26, 0.20, 0xc8fff4, 0.22, 0.30, 4.5)],
    beams: &[],
};
static VOLCANO_HEART: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.72, 0.16, 5.0, 0.3, 0xff8040, 0.12, 5)],
    motes: &[
        motes(Spark, 34, 22.0, 5.0, 1.7, [0.1, 0.95], 0xffa040, 0.85),
        motes(Dust, 18, -5.0, 6.0, 1.7, [0.0, 0.9], 0x50303c, 0.6),
    ],
    glows: &[glow(0.5, 0.38, 0.18, 0xff6a20, 0.26, 0.55, 1.4)],
    beams: &[],
};
static KRAKEN_SEA: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.72, 0.16, 7.0, 0.3, 0x7fd8c4, 0.15, 6)],
    motes: &[
        motes(Dust, 30, 14.0, 40.0, 1.4, [0.0, 0.95], 0xc8fff0, 0.45),
        motes(Spark, 12, 6.0, 8.0, 1.5, [0.3, 0.9], 0x6cffc8, 0.7),
    ],
    glows: &[glow(0.5, 0.52, 0.14, 0xffa030, 0.20, 0.40, 2.2)],
    beams: &[],
};
static FREEFALL: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.70, 0.14, 9.0, 0.3, 0xe07a9c, 0.10, 5)],
    motes: &[
        motes(Spark, 26, 9.0, 60.0, 1.6, [0.0, 0.95], 0xffc46a, 0.7),
        motes(Dust, 16, 12.0, 70.0, 1.4, [0.0, 0.95], 0xff8fa6, 0.4),
    ],
    glows: &[glow(0.5, 0.20, 0.12, 0xff3a56, 0.26, 0.50, 2.4)],
    beams: &[],
};
static IRON_HALL: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.74, 0.12, 3.0, 0.2, 0x5a4a78, 0.10, 4)],
    motes: &[
        motes(Dust, 22, 3.0, -4.0, 1.4, [0.1, 0.95], 0xffc890, 0.45),
        motes(Spark, 12, 4.0, 12.0, 1.4, [0.3, 0.95], 0xff9a4a, 0.6),
    ],
    glows: &[glow(0.5, 0.16, 0.10, 0xff3040, 0.22, 0.40, 3.0)],
    beams: &[],
};
static FROZEN: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.72, 0.16, 2.0, 0.3, 0xa8d8ff, 0.14, 5)],
    motes: &[
        motes(Snow, 46, -9.0, 3.0, 2.0, [0.0, 0.98], 0xd8f0ff, 0.85),
        motes(Dust, 18, 2.0, 4.0, 1.5, [0.2, 0.95], 0xffffff, 0.45),
    ],
    glows: &[glow(0.5, 0.24, 0.17, 0x80c8ff, 0.24, 0.20, 5.0)],
    beams: &[beam(0.4, 0.08, 0.12, 0xd0f0ff, 0.08, 10.0)],
};
static FROST: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.74, 0.14, -3.0, 0.3, 0xb8e0ff, 0.12, 5)],
    motes: &[
        motes(Snow, 38, -7.0, -4.0, 1.8, [0.0, 0.98], 0xe8f8ff, 0.8),
        motes(Spark, 12, 8.0, 3.0, 1.4, [0.35, 0.9], 0x9ad8ff, 0.7),
    ],
    glows: &[glow(0.5, 0.3, 0.15, 0x70b8ff, 0.22, 0.25, 4.4)],
    beams: &[],
};
static TEMPEST: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.66, 0.20, 7.0, 0.35, 0x3a7088, 0.14, 6)],
    motes: &[
        motes(Spark, 20, 4.0, 18.0, 1.6, [0.1, 0.9], 0x80e8ff, 0.75),
        motes(Dust, 34, 1.0, 22.0, 1.7, [0.2, 1.0], 0xc8e8f0, 0.45),
    ],
    glows: &[
        glow(0.5, 0.2, 0.15, 0xffe080, 0.22, 0.35, 3.0),
        glow(0.68, 0.3, 0.12, 0x40c0e0, 0.20, 0.5, 2.2),
    ],
    beams: &[beam(0.28, 0.10, 0.18, 0xbfefff, 0.08, 7.0)],
};
static PETALS: Profile = Profile {
    floor: 0.8,
    parallax: &[],
    mist: &[mist(0.66, 0.20, 3.0, 0.3, 0xe0f4ec, 0.10, 5)],
    motes: &[
        motes(Petal, 48, -7.0, 7.0, 4.0, [0.0, 0.96], 0xffb8d8, 0.78),
        motes(Bird, 3, 0.0, 12.0, 6.0, [0.08, 0.3], 0x203028, 0.6),
    ],
    glows: &[glow(0.5, 0.42, 0.10, 0xffe0f0, 0.18, 0.2, 6.0)],
    beams: &[beam(0.5, 0.12, 0.05, 0xfff0f8, 0.08, 10.0)],
};
static BLACK_MOON: Profile = Profile {
    floor: 0.78,
    parallax: &[],
    mist: &[mist(0.70, 0.18, -4.0, 0.3, 0x604080, 0.15, 6)],
    motes: &[
        motes(Dust, 38, 2.0, -5.0, 1.6, [0.1, 0.95], 0xc0a8e0, 0.5),
        motes(Spark, 14, 6.0, -3.0, 1.5, [0.3, 0.95], 0x9a60ff, 0.75),
    ],
    glows: &[glow(0.5, 0.22, 0.18, 0x8040c0, 0.26, 0.30, 4.8)],
    beams: &[],
};
static WHITE_NIGHT: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.72, 0.16, 10.0, 0.3, 0xbfe6ff, 0.08, 5)],
    motes: &[
        motes(Snow, 70, -26.0, 34.0, 2.2, [0.0, 0.98], 0xeaf8ff, 0.85),
        in_front(motes(Snow, 16, -44.0, 52.0, 3.6, [0.0, 1.0], 0xffffff, 0.7)),
    ],
    glows: &[glow(0.5, 0.36, 0.14, 0x8ae6ff, 0.10, 0.30, 4.0)],
    beams: &[],
};
static MOONLESS_NIGHT: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.72, 0.18, -3.0, 0.3, 0x5a3078, 0.14, 5)],
    motes: &[
        motes(Dust, 34, 2.0, -4.0, 1.6, [0.1, 0.95], 0xd8ccff, 0.5),
        motes(Petal, 14, -5.0, 6.0, 2.6, [0.0, 0.96], 0xd02040, 0.7),
    ],
    glows: &[glow(0.5, 0.30, 0.20, 0x8a5cff, 0.16, 0.30, 5.2)],
    beams: &[
        beam(0.28, 0.10, 0.10, 0xd8dcff, 0.12, 9.0),
        beam(0.74, 0.08, -0.08, 0xd8dcff, 0.10, 12.0),
    ],
};
static MIRROR_DAWN: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.68, 0.14, 4.0, 0.3, 0xffc0b8, 0.12, 5)],
    motes: &[
        motes(Petal, 34, -8.0, 7.0, 3.4, [0.0, 0.96], 0xffa0c0, 0.8),
        motes(Spark, 12, 3.0, -2.0, 1.4, [0.5, 0.95], 0xfff0d8, 0.7),
    ],
    glows: &[glow(0.5, 0.40, 0.16, 0xffb090, 0.16, 0.25, 5.0)],
    beams: &[],
};
static LAST_DUSK: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.72, 0.14, 6.0, 0.3, 0xffc070, 0.12, 5)],
    motes: &[
        motes(Dust, 36, 14.0, -3.0, 2.0, [0.1, 0.95], 0xffe0a0, 0.7),
        motes(Spark, 12, 8.0, -5.0, 1.4, [0.4, 0.95], 0xffb050, 0.7),
    ],
    glows: &[glow(0.5, 0.62, 0.24, 0xffb050, 0.18, 0.25, 5.4)],
    beams: &[],
};
static LAST_SPRING: Profile = Profile {
    floor: 0.80,
    parallax: &[],
    mist: &[mist(0.74, 0.12, 8.0, 0.35, 0xd890d8, 0.12, 5)],
    motes: &[
        motes(Dust, 48, 34.0, 10.0, 2.2, [0.05, 0.95], 0xffa8d0, 0.85),
        motes(Spark, 12, 9.0, -4.0, 1.4, [0.4, 0.95], 0xffe0f4, 0.6),
    ],
    glows: &[glow(0.5, 0.40, 0.26, 0xff90c8, 0.16, 0.3, 5.0)],
    beams: &[],
};

pub(super) fn profile(id: &str) -> Option<&'static Profile> {
    [
        (LOTUS, &LOTUS_TEMPLE),
        (LOTUS_CRIMSON, &LOTUS_SHADOW),
        (LOTUS_SPECTRAL, &LOTUS_SPIRIT),
        (FROZEN_CROWN, &FROZEN),
        (FROST_SANCTUM, &FROST),
        (TEMPEST_DECK, &TEMPEST),
        (PETAL_SANCTUM, &PETALS),
        (BLACK_MOON_ALTAR, &BLACK_MOON),
        (STORM_EYE, &HURRICANE),
        (CALDERA, &VOLCANO_HEART),
        (GHOST_DECK, &KRAKEN_SEA),
        (CROWN_FALL, &FREEFALL),
        (WHITE_COURT, &WHITE_NIGHT),
        (MOONLESS_SHRINE, &MOONLESS_NIGHT),
        (MIRROR_GARDEN, &MIRROR_DAWN),
        (BELL_FIELD, &LAST_DUSK),
        (PETAL_EYE, &LAST_SPRING),
        (IRON_COURT, &IRON_HALL),
    ]
    .into_iter()
    .find(|(arena, _)| arena.id == id)
    .map(|(_, profile)| profile)
}
