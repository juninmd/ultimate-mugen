use super::{illustrated, Stage, StageKind};
use ume_engine::matchs::StageInfo;

pub const MOON: Arena = Arena { id: "finale/eclipse_moon", name: "Salão do Eclipse — Lua Rubra", music: 0 };
pub const SUN: Arena = Arena { id: "finale/eclipse_sun", name: "Salão do Eclipse — Sol Negro", music: 1 };
pub const VOID: Arena = Arena { id: "finale/eclipse_void", name: "Salão do Eclipse — Vazio Primordial", music: 3 };
pub const ASH: Arena = Arena { id: "finale/ash_gate", name: "Portão das Cinzas", music: 2 };
pub const CROWN: Arena = Arena { id: "finale/crown_hall", name: "Trono da Estrela Rubra", music: 4 };
pub const LOTUS: Arena = Arena { id: "finale/lotus_temple", name: "Templo do Lótus Carmesim", music: 5 };
pub const LOTUS_CRIMSON: Arena = Arena { id: "finale/lotus_crimson", name: "Lótus Escarlate — Sombra Carmesim", music: 6 };
pub const LOTUS_SPECTRAL: Arena = Arena { id: "finale/lotus_spectral", name: "Lótus Escarlate — Jardim Espectral", music: 7 };
pub const FROZEN_CROWN: Arena = Arena { id: "finale/frozen_crown", name: "Coroa Glacial — Inverno Eterno", music: 5 };
pub const FROST_SANCTUM: Arena = Arena { id: "finale/frost_sanctum", name: "Santuário da Lâmina de Gelo", music: 6 };
pub const TEMPEST_DECK: Arena = Arena { id: "finale/tempest_deck", name: "Convés da Tempestade Salgada", music: 8 };
pub const PETAL_SANCTUM: Arena = Arena { id: "finale/petal_sanctum", name: "Santuário das Mil Pétalas", music: 9 };
pub const BLACK_MOON_ALTAR: Arena = Arena { id: "finale/black_moon_altar", name: "Altar da Lua Negra", music: 10 };
pub const STORM_EYE: Arena = Arena { id: "finale/storm_eye", name: "Olho da Tormenta", music: 8 };
pub const CALDERA: Arena = Arena { id: "finale/caldera", name: "Coração do Vulcão", music: 2 };
pub const GHOST_DECK: Arena = Arena { id: "finale/ghost_deck", name: "Navio do Kraken", music: 8 };
pub const CROWN_FALL: Arena = Arena { id: "finale/crown_fall", name: "Trono em Queda", music: 4 };
pub const WHITE_COURT: Arena = Arena { id: "finale/white_court", name: "Nevasca Eterna", music: 5 };
pub const MOONLESS_SHRINE: Arena = Arena { id: "finale/moonless_shrine", name: "Santuário Sem Lua", music: 10 };
pub const MIRROR_GARDEN: Arena = Arena { id: "finale/mirror_garden", name: "Jardim dos Espelhos", music: 9 };
pub const BELL_FIELD: Arena = Arena { id: "finale/bell_field", name: "Campo do Último Sino", music: 6 };
pub const PETAL_EYE: Arena = Arena { id: "finale/petal_eye", name: "Olho das Mil Pétalas", music: 9 };
pub const IRON_COURT: Arena = Arena { id: "finale/iron_court", name: "Corte de Ferro", music: 4 };
pub const ARENAS: [Arena; 23] = [
    MOON, SUN, VOID, ASH, CROWN, LOTUS, LOTUS_CRIMSON, LOTUS_SPECTRAL, FROZEN_CROWN, FROST_SANCTUM,
    TEMPEST_DECK, PETAL_SANCTUM, BLACK_MOON_ALTAR, STORM_EYE, CALDERA, GHOST_DECK, CROWN_FALL,
    WHITE_COURT,
    MOONLESS_SHRINE,
    MIRROR_GARDEN,
    BELL_FIELD,
    PETAL_EYE,
    IRON_COURT,
];

const REACH: f32 = 300.0;
const SKY: f32 = -50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arena {
    pub id: &'static str,
    pub name: &'static str,
    music: u32,
}

impl Arena {
    pub fn build(self) -> Stage {
        let mut stage = illustrated(self.id, self.name, crate::audio::score::first_epic() + self.music, StageKind::Arena);
        stage.info = StageInfo { bound_left: -REACH, bound_right: REACH, bound_high: SKY, ..stage.info };
        stage
    }
}

pub(super) fn known(id: &str) -> bool {
    ARENAS.iter().any(|arena| arena.id == id)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn illustration(id: &str) -> Option<std::sync::Arc<ume_engine::chardef::ImageData>> {
    use ume_content::art;
    let index = ARENAS.iter().position(|arena| arena.id == id)?;
    let bytes: &[u8] = match index {
        0 => art::FINALE_ECLIPSE_MOON,
        1 => art::FINALE_ECLIPSE_SUN,
        2 => art::FINALE_ECLIPSE_VOID,
        3 => art::FINALE_ASH_GATE,
        4 => art::FINALE_CROWN_HALL,
        5 => art::FINALE_LOTUS_TEMPLE,
        6 => art::FINALE_LOTUS_CRIMSON,
        7 => art::FINALE_LOTUS_SPECTRAL,
        8 => art::FINALE_FROZEN_CROWN,
        9 => art::FINALE_FROST_SANCTUM,
        10 => art::FINALE_TEMPEST_DECK,
        11 => art::FINALE_PETAL_SANCTUM,
        12 => art::FINALE_BLACK_MOON_ALTAR,
        13 => art::FINALE_STORM_EYE,
        14 => art::FINALE_CALDERA,
        15 => art::FINALE_GHOST_DECK,
        16 => art::FINALE_CROWN_FALL,
        17 => art::FINALE_WHITE_COURT,
        18 => art::FINALE_MOONLESS_SHRINE,
        19 => art::FINALE_MIRROR_GARDEN,
        20 => art::FINALE_BELL_FIELD,
        21 => art::FINALE_PETAL_EYE,
        _ => art::FINALE_IRON_COURT,
    };
    super::decode_illustration(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finale_arenas_stay_out_of_the_stage_select_and_have_their_own_art() {
        let listed: Vec<String> = crate::stages::builtin().into_iter().map(|entry| entry.id).collect();
        for arena in ARENAS {
            assert!(!listed.iter().any(|id| id == arena.id), "{} leaked into the stage list", arena.id);
            let image = illustration(arena.id).expect(arena.id);
            assert_eq!((image.w, image.h), (1672, 941), "{}", arena.id);
        }
    }

    #[test]
    fn the_centerpiece_of_every_arena_is_in_frame_at_ground_level() {
        for arena in ARENAS {
            let info = arena.build().info;
            let tall = (info.zoffset - info.bound_high) / 0.85;
            let top = 0.85 - info.zoffset / tall;
            assert!(top < 0.2, "{} hides {top} of its art above the camera", arena.id);
        }
    }
}
