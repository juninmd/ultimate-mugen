use crate::gfx::Texture2D;
use ume_engine::matchs::Rite;

pub(super) struct Set {
    pub wide: &'static str,
    pub close: &'static str,
    pub arena: [&'static str; 3],
    pub dawn: &'static str,
    pub path: [[f32; 3]; 2],
}

const ECLIPSE: Set = Set {
    wide: "finale/eclipse_gate.png",
    close: "finale/eclipse_throne.png",
    arena: ["finale/eclipse_moon.png", "finale/eclipse_sun.png", "finale/eclipse_void.png"],
    dawn: "finale/eclipse_dawn.png",
    path: [[715.0, 552.0, 118.0], [622.0, 498.0, 64.0]],
};
const ASH: Set = Set {
    wide: "finale/ash_road.png",
    close: "finale/ash_maw.png",
    arena: ["finale/ash_gate.png"; 3],
    dawn: "finale/ash_dawn.png",
    path: [[550.0, 552.0, 118.0], [655.0, 497.0, 64.0]],
};
const CROWN: Set = Set {
    wide: "finale/crown_aisle.png",
    close: "finale/crown_throne.png",
    arena: ["finale/crown_hall.png"; 3],
    dawn: "finale/crown_dawn.png",
    path: [[562.0, 552.0, 118.0], [655.0, 480.0, 64.0]],
};

const LOTUS: Set = Set {
    wide: "finale/lotus_temple.png",
    close: "finale/lotus_crimson.png",
    arena: ["finale/lotus_temple.png", "finale/lotus_crimson.png", "finale/lotus_spectral.png"],
    dawn: "finale/eclipse_dawn.png",
    path: [[715.0, 552.0, 118.0], [622.0, 498.0, 64.0]],
};
const FROZEN: Set = Set {
    wide: "finale/frozen_crown.png",
    close: "finale/frozen_crown.png",
    arena: ["finale/frozen_crown.png"; 3],
    dawn: "finale/crown_dawn.png",
    path: [[562.0, 552.0, 118.0], [655.0, 480.0, 64.0]],
};
const FROST_SANCTUM: Set = Set {
    wide: "finale/frost_sanctum.png",
    close: "finale/frost_sanctum.png",
    arena: ["finale/frost_sanctum.png"; 3],
    dawn: "finale/eclipse_dawn.png",
    path: [[715.0, 552.0, 118.0], [622.0, 498.0, 64.0]],
};
const TEMPEST: Set = Set {
    wide: "finale/tempest_deck.png",
    close: "finale/tempest_deck.png",
    arena: ["finale/tempest_deck.png"; 3],
    dawn: "finale/crown_dawn.png",
    path: [[550.0, 552.0, 118.0], [655.0, 497.0, 64.0]],
};
const PETAL: Set = Set {
    wide: "finale/petal_sanctum.png",
    close: "finale/petal_sanctum.png",
    arena: ["finale/petal_sanctum.png"; 3],
    dawn: "finale/eclipse_dawn.png",
    path: [[715.0, 552.0, 118.0], [622.0, 498.0, 64.0]],
};
const BLACK_MOON: Set = Set {
    wide: "finale/black_moon_altar.png",
    close: "finale/black_moon_altar.png",
    arena: ["finale/black_moon_altar.png"; 3],
    dawn: "finale/crown_dawn.png",
    path: [[550.0, 552.0, 118.0], [655.0, 497.0, 64.0]],
};

pub(super) fn set(boss: &str) -> &'static Set {
    match boss.strip_prefix("umf:").unwrap_or(boss) {
        "garan" => &ASH,
        "valdric" => &CROWN,
        "suzume" => &LOTUS,
        "sylene" => &FROZEN,
        "kaname" => &FROST_SANCTUM,
        "marlow" => &TEMPEST,
        "byakuren" => &PETAL,
        "shion" => &BLACK_MOON,
        _ => &ECLIPSE,
    }
}

const STORM: Set = Set {
    arena: ["finale/eclipse_moon.png", "finale/eclipse_void.png", "finale/storm_eye.png"],
    ..ECLIPSE
};

const CALDERA: Set = Set {
    arena: ["finale/ash_gate.png", "finale/ash_gate.png", "finale/caldera.png"],
    ..ASH
};

const GHOST_DECK: Set = Set {
    arena: ["finale/tempest_deck.png", "finale/tempest_deck.png", "finale/ghost_deck.png"],
    ..TEMPEST
};

const CROWN_FALL: Set = Set {
    arena: ["finale/crown_hall.png", "finale/crown_hall.png", "finale/crown_fall.png"],
    ..CROWN
};

const WHITE_COURT: Set = Set {
    arena: ["finale/frozen_crown.png", "finale/frozen_crown.png", "finale/white_court.png"],
    ..FROZEN
};

const MOONLESS_SHRINE: Set = Set {
    arena: ["finale/black_moon_altar.png", "finale/black_moon_altar.png", "finale/moonless_shrine.png"],
    ..BLACK_MOON
};

const MIRROR_GARDEN: Set = Set {
    arena: ["finale/lotus_spectral.png", "finale/lotus_spectral.png", "finale/mirror_garden.png"],
    ..LOTUS
};

const BELL_FIELD: Set = Set {
    arena: ["finale/frost_sanctum.png", "finale/frost_sanctum.png", "finale/bell_field.png"],
    ..FROST_SANCTUM
};

const PETAL_EYE: Set = Set {
    arena: ["finale/petal_sanctum.png", "finale/petal_sanctum.png", "finale/petal_eye.png"],
    ..PETAL
};

pub(super) fn for_scene(boss: &str, kind: u8) -> &'static Set {
    let rite = crate::boss::rite(boss, crate::boss::phases(boss)).filter(|_| matches!(kind, 5 | 21));
    match rite {
        Some(Rite::Tempest) => &STORM,
        Some(Rite::Caldera) => &CALDERA,
        Some(Rite::Deck) => &GHOST_DECK,
        Some(Rite::Throne) => &CROWN_FALL,
        Some(Rite::Whiteout) => &WHITE_COURT,
        Some(Rite::Moonless) => &MOONLESS_SHRINE,
        Some(Rite::Mirage) => &MIRROR_GARDEN,
        Some(Rite::Toll) => &BELL_FIELD,
        Some(Rite::Bloom) => &PETAL_EYE,
        None => set(boss),
    }
}

impl Set {
    pub(super) fn files(&self) -> [&'static str; 6] {
        [self.wide, self.close, self.arena[0], self.arena[1], self.arena[2], self.dawn]
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static HELD: std::cell::RefCell<std::collections::HashMap<&'static str, Option<Texture2D>>> = std::cell::RefCell::default();
}

#[cfg(not(target_arch = "wasm32"))]
fn bytes(file: &str) -> &'static [u8] {
    use ume_content::art;
    match file {
        "finale/eclipse_gate.png" => art::FINALE_ECLIPSE_GATE,
        "finale/eclipse_throne.png" => art::FINALE_ECLIPSE_THRONE,
        "finale/eclipse_moon.png" => art::FINALE_ECLIPSE_MOON,
        "finale/eclipse_sun.png" => art::FINALE_ECLIPSE_SUN,
        "finale/eclipse_void.png" => art::FINALE_ECLIPSE_VOID,
        "finale/eclipse_dawn.png" => art::FINALE_ECLIPSE_DAWN,
        "finale/ash_road.png" => art::FINALE_ASH_ROAD,
        "finale/ash_maw.png" => art::FINALE_ASH_MAW,
        "finale/ash_gate.png" => art::FINALE_ASH_GATE,
        "finale/ash_dawn.png" => art::FINALE_ASH_DAWN,
        "finale/crown_aisle.png" => art::FINALE_CROWN_AISLE,
        "finale/crown_throne.png" => art::FINALE_CROWN_THRONE,
        "finale/crown_hall.png" => art::FINALE_CROWN_HALL,
        "finale/crown_dawn.png" => art::FINALE_CROWN_DAWN,
        "finale/lotus_temple.png" => art::FINALE_LOTUS_TEMPLE,
        "finale/lotus_crimson.png" => art::FINALE_LOTUS_CRIMSON,
        "finale/lotus_spectral.png" => art::FINALE_LOTUS_SPECTRAL,
        "finale/frozen_crown.png" => art::FINALE_FROZEN_CROWN,
        "finale/frost_sanctum.png" => art::FINALE_FROST_SANCTUM,
        "finale/tempest_deck.png" => art::FINALE_TEMPEST_DECK,
        "finale/petal_sanctum.png" => art::FINALE_PETAL_SANCTUM,
        "finale/black_moon_altar.png" => art::FINALE_BLACK_MOON_ALTAR,
        "finale/storm_eye.png" => art::FINALE_STORM_EYE,
        "finale/caldera.png" => art::FINALE_CALDERA,
        "finale/ghost_deck.png" => art::FINALE_GHOST_DECK,
        "finale/white_court.png" => art::FINALE_WHITE_COURT,
        "finale/moonless_shrine.png" => art::FINALE_MOONLESS_SHRINE,
        "finale/mirror_garden.png" => art::FINALE_MIRROR_GARDEN,
        "finale/bell_field.png" => art::FINALE_BELL_FIELD,
        "finale/petal_eye.png" => art::FINALE_PETAL_EYE,
        "finale/crown_fall.png" => art::FINALE_CROWN_FALL,
        _ => &[],
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn get(file: &'static str) -> Option<Texture2D> {
    HELD.with(|held| held.borrow_mut().entry(file).or_insert_with(|| crate::screen_art::decode(bytes(file))).clone())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn warm(_: &Set) {}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn release() {
    HELD.with(|held| held.borrow_mut().clear());
}

#[cfg(target_arch = "wasm32")]
pub(super) fn get(file: &'static str) -> Option<Texture2D> {
    crate::screen_art::fetch::get("assets/stages/", file, crate::screen_art::decode)
}

#[cfg(target_arch = "wasm32")]
pub(super) fn warm(set: &Set) {
    for file in set.files() {
        get(file);
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn release() {
    crate::screen_art::fetch::release("finale/");
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn every_camera_angle_of_every_boss_is_shipped() {
        for boss in ["oboro", "umf:garan", "valdric", "suzume", "sylene", "kaname", "marlow", "byakuren", "shion", "someone_else"] {
            for file in set(boss).files().into_iter().chain(for_scene(boss, 5).files()) {
                let image = crate::stages::decode_illustration(bytes(file)).unwrap_or_else(|error| panic!("{file}: {error}"));
                assert!(image.w >= 1280 && image.h >= 720, "{file} is too small for a full screen shot");
            }
        }
    }
}
