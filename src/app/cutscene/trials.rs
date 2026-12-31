use super::*;
use crate::app::arcade::AUDIENCE;
use ume_engine::matchs::Rite;

const STORM: Set = Set {
    arena: [
        "finale/eclipse_moon.png",
        "finale/eclipse_void.png",
        "finale/storm_eye.png",
    ],
    ..ECLIPSE
};

const CALDERA: Set = Set {
    arena: [
        "finale/ash_gate.png",
        "finale/ash_gate.png",
        "finale/caldera.png",
    ],
    ..ASH
};

const GHOST_DECK: Set = Set {
    arena: [
        "finale/tempest_deck.png",
        "finale/tempest_deck.png",
        "finale/ghost_deck.png",
    ],
    ..TEMPEST
};

const CROWN_FALL: Set = Set {
    arena: [
        "finale/crown_hall.png",
        "finale/iron_court.png",
        "finale/crown_fall.png",
    ],
    ..CROWN
};

const IRON_COURT: Set = Set {
    arena: [
        "finale/crown_hall.png",
        "finale/crown_hall.png",
        "finale/iron_court.png",
    ],
    ..CROWN
};

const WHITE_COURT: Set = Set {
    arena: [
        "finale/frozen_crown.png",
        "finale/frozen_crown.png",
        "finale/white_court.png",
    ],
    ..FROZEN
};

const MOONLESS_SHRINE: Set = Set {
    arena: [
        "finale/black_moon_altar.png",
        "finale/black_moon_altar.png",
        "finale/moonless_shrine.png",
    ],
    ..BLACK_MOON
};

const MIRROR_GARDEN: Set = Set {
    arena: [
        "finale/lotus_spectral.png",
        "finale/lotus_spectral.png",
        "finale/mirror_garden.png",
    ],
    ..LOTUS
};

const BELL_FIELD: Set = Set {
    arena: [
        "finale/frost_sanctum.png",
        "finale/frost_sanctum.png",
        "finale/bell_field.png",
    ],
    ..FROST_SANCTUM
};

const PETAL_EYE: Set = Set {
    arena: [
        "finale/petal_sanctum.png",
        "finale/petal_sanctum.png",
        "finale/petal_eye.png",
    ],
    ..PETAL
};

pub(in crate::app::cutscene) fn for_scene(boss: &str, kind: u8) -> &'static Set {
    let steps_back = usize::from(kind == AUDIENCE);
    let phase = crate::boss::phases(boss).saturating_sub(steps_back);
    let rite = crate::boss::rite(boss, phase).filter(|_| matches!(kind, 5 | 21 | AUDIENCE));
    match rite {
        Some(Rite::Tempest) => &STORM,
        Some(Rite::Caldera) => &CALDERA,
        Some(Rite::Deck) => &GHOST_DECK,
        Some(Rite::Court) => &IRON_COURT,
        Some(Rite::Throne) => &CROWN_FALL,
        Some(Rite::Whiteout) => &WHITE_COURT,
        Some(Rite::Moonless) => &MOONLESS_SHRINE,
        Some(Rite::Mirage) => &MIRROR_GARDEN,
        Some(Rite::Toll) => &BELL_FIELD,
        Some(Rite::Bloom) => &PETAL_EYE,
        None => set(boss),
    }
}
