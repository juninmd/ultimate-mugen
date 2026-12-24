use super::{illustrated, Stage, StageKind};
use ume_engine::matchs::StageInfo;

pub const MOON: Arena = Arena { id: "finale/eclipse_moon", name: "Salão do Eclipse — Lua Rubra", music: 0 };
pub const SUN: Arena = Arena { id: "finale/eclipse_sun", name: "Salão do Eclipse — Sol Negro", music: 1 };
pub const VOID: Arena = Arena { id: "finale/eclipse_void", name: "Salão do Eclipse — Vazio Primordial", music: 3 };
pub const ASH: Arena = Arena { id: "finale/ash_gate", name: "Portão das Cinzas", music: 2 };
pub const CROWN: Arena = Arena { id: "finale/crown_hall", name: "Trono da Estrela Rubra", music: 4 };
pub const ARENAS: [Arena; 5] = [MOON, SUN, VOID, ASH, CROWN];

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

pub fn arena(boss: &str, phase: usize) -> Arena {
    match boss.strip_prefix("umf:").unwrap_or(boss) {
        "garan" => ASH,
        "valdric" => CROWN,
        _ => [MOON, SUN, VOID][phase.clamp(1, 3) - 1],
    }
}

pub(super) fn known(id: &str) -> bool {
    ARENAS.iter().any(|arena| arena.id == id)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn illustration(id: &str) -> Option<std::sync::Arc<ume_engine::chardef::ImageData>> {
    use ume_content::art;
    let bytes: &[u8] = match ARENAS.iter().position(|arena| arena.id == id)? {
        0 => art::FINALE_ECLIPSE_MOON,
        1 => art::FINALE_ECLIPSE_SUN,
        2 => art::FINALE_ECLIPSE_VOID,
        3 => art::FINALE_ASH_GATE,
        _ => art::FINALE_CROWN_HALL,
    };
    super::decode_illustration(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oboro_gets_a_new_arena_in_every_phase_and_the_other_bosses_keep_theirs() {
        assert_eq!([1, 2, 3].map(|phase| arena("umf:oboro", phase)), [MOON, SUN, VOID]);
        assert_eq!([arena("garan", 1), arena("umf:valdric", 1)], [ASH, CROWN]);
        assert_eq!([arena("oboro", 0), arena("oboro", 9)], [MOON, VOID]);
    }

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
