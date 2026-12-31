use super::{clean_id, LocalText, FINAL_BOSSES};
use crate::stages::finale::{self, Arena};

pub const FIRST_AND_FINAL_BOSS: &str = "oboro";
pub const SAGA_STEPS: usize = FINAL_BOSSES.len() + 1;

pub const SANCTUARY_WARDENS: [&str; 8] = [
    "garan", "valdric", "suzume", "sylene", "kaname", "marlow", "byakuren", "shion",
];

#[derive(Clone, Copy, Debug)]
pub struct SanctuaryHouse {
    pub boss: &'static str,
    pub house_num: u8,
    pub title: LocalText,
    pub pact_link: LocalText,
    pub arena: Arena,
}

const fn lt(pt: &'static str, en: &'static str, es: &'static str) -> LocalText {
    LocalText::new(pt, en, es)
}

pub const HOUSES: [SanctuaryHouse; 9] = [
    SanctuaryHouse {
        boss: "garan",
        house_num: 1,
        title: lt("I Casa — Templo das Cinzas", "House I — Temple of Ashes", "Casa I — Templo de las Cenizas"),
        pact_link: lt(
            "Oboro selou o Portão das Cinzas como o primeiro degrau do Santuário; Garan guarda o fogo antes do trono de Valdric.",
            "Oboro sealed the Gate of Ashes as the first step of the Sanctuary; Garan guards the fire before Valdric's throne.",
            "Oboro selló el Portal de las Cenizas como el primer peldaño del Santuario; Garan guarda el fuego antes del trono de Valdric.",
        ),
        arena: finale::HOUSE_ASHES,
    },
    SanctuaryHouse {
        boss: "valdric",
        house_num: 2,
        title: lt("II Casa — Templo da Coroa Escarlate", "House II — Temple of the Scarlet Crown", "Casa II — Templo de la Corona Escarlata"),
        pact_link: lt(
            "Valdric jurou sua coroa extinta a Oboro para erguer a segunda casa, desprezando as chamas de Garan e vigiando as sombras de Suzume.",
            "Valdric pledged his fallen crown to Oboro to raise the second house, scorning Garan's flames and watching Suzume's shadows.",
            "Valdric juró su corona extinta a Oboro para alzar la segunda casa, despreciando las llamas de Garan y vigilando las sombras de Suzume.",
        ),
        arena: finale::HOUSE_CROWN,
    },
    SanctuaryHouse {
        boss: "suzume",
        house_num: 3,
        title: lt("III Casa — Templo dos Espelhos", "House III — Temple of Mirrors", "Casa III — Templo de los Espejos"),
        pact_link: lt(
            "Oboro apagou o clã Kagerou e aprisionou Suzume nos espelhos da terceira casa, passagem obrigatória rumo ao gelo de Sylene.",
            "Oboro erased the Kagerou clan and bound Suzume to the mirrors of the third house, the only passage toward Sylene's frost.",
            "Oboro borró al clan Kagerou y ató a Suzume a los espejos de la tercera casa, paso obligado hacia el hielo de Sylene.",
        ),
        arena: finale::HOUSE_MIRRORS,
    },
    SanctuaryHouse {
        boss: "sylene",
        house_num: 4,
        title: lt("IV Casa — Templo do Gelo Eterno", "House IV — Temple of Eternal Frost", "Casa IV — Templo del Hielo Eterno"),
        pact_link: lt(
            "Em troca do pacto com Oboro, o reino glacial de Sylene nunca derrete; quem cruza seus cristais enfrenta o aço silencioso de Kaname.",
            "Through Oboro's pact, Sylene's glacial kingdom never thaws; whoever crosses her crystals faces Kaname's silent steel.",
            "Por el pacto con Oboro, el reino glacial de Sylene jamás se derrite; quien cruza sus cristales enfrenta el acero silencioso de Kaname.",
        ),
        arena: finale::HOUSE_FROST,
    },
    SanctuaryHouse {
        boss: "kaname",
        house_num: 5,
        title: lt("V Casa — Templo da Lâmina Silenciosa", "House V — Temple of the Silent Blade", "Casa V — Templo de la Hoja Silenciosa"),
        pact_link: lt(
            "Kaname guarda o sino central do Santuário entre o inverno de Sylene e os mares tempestuosos de Marlow, julgando quem merece subir até Oboro.",
            "Kaname guards the central Sanctuary bell between Sylene's winter and Marlow's storm seas, judging who deserves to climb toward Oboro.",
            "Kaname guarda la campana central del Santuario entre el invierno de Sylene y los mares de Marlow, juzgando quién merece subir hacia Oboro.",
        ),
        arena: finale::HOUSE_BLADE,
    },
    SanctuaryHouse {
        boss: "marlow",
        house_num: 6,
        title: lt("VI Casa — Templo da Tempestade", "House VI — Temple of the Tempest", "Casa VI — Templo de la Tempestad"),
        pact_link: lt(
            "O capitão Marlow conduz os desafiantes através do mar astral do Eclipse até os jardins elevados de Byakuren.",
            "Captain Marlow ferries challengers across the astral sea of the Eclipse up to Byakuren's elevated gardens.",
            "El capitán Marlow conduce a los retadores por el mar astral del Eclipse hasta los jardines elevados de Byakuren.",
        ),
        arena: finale::HOUSE_TEMPEST,
    },
    SanctuaryHouse {
        boss: "byakuren",
        house_num: 7,
        title: lt("VII Casa — Templo das Mil Pétalas", "House VII — Temple of a Thousand Petals", "Casa VII — Templo de los Mil Pétalos"),
        pact_link: lt(
            "Byakuren aceitou o Eclipse de Oboro para manter a primavera eterna na sétima casa, última barreira nobre antes do altar de Shion.",
            "Byakuren accepted Oboro's Eclipse to keep spring eternal in the seventh house, the last noble barrier before Shion's altar.",
            "Byakuren aceptó el Eclipse de Oboro para mantener la primavera eterna en la séptima casa, última barrera noble antes del altar de Shion.",
        ),
        arena: finale::HOUSE_PETALS,
    },
    SanctuaryHouse {
        boss: "shion",
        house_num: 8,
        title: lt("VIII Casa — Templo da Lua Negra", "House VIII — Temple of the Black Moon", "Casa VIII — Templo de la Luna Negra"),
        pact_link: lt(
            "Forjado pelo eclipse de Oboro após o exílio, Shion guarda o último degrau; quando sua lua cai, abre-se a Casa Suprema de Oboro.",
            "Forged by Oboro's eclipse after his exile, Shion guards the last step; when his moon falls, Oboro's Supreme House opens.",
            "Forjado por el eclipse de Oboro tras su exilio, Shion guarda el último peldaño; cuando cae su luna, se abre la Casa Suprema de Oboro.",
        ),
        arena: finale::HOUSE_BLACK_MOON,
    },
    SanctuaryHouse {
        boss: "oboro",
        house_num: 9,
        title: lt("Casa Suprema — Santuário do Eclipse", "Supreme House — Sanctuary of the Eclipse", "Casa Suprema — Santuario del Eclipse"),
        pact_link: lt(
            "Primeiro vilão a testar o desafiante e arquiteto oculto das Casas do Eclipse, Oboro aguarda no cume com o poder de todos os pactos.",
            "First villain to test the challenger and hidden architect of the Eclipse Houses, Oboro awaits at the summit with the power of every pact.",
            "Primer villano en probar al retador y arquitecto oculto de las Casas del Eclipse, Oboro espera en la cima con el poder de todos los pactos.",
        ),
        arena: finale::HOUSE_ECLIPSE,
    },
];

pub fn house_for(boss_id: &str) -> SanctuaryHouse {
    let id = clean_id(boss_id);
    HOUSES
        .iter()
        .copied()
        .find(|h| h.boss == id)
        .unwrap_or(HOUSES[HOUSES.len() - 1])
}

pub fn house_arena(boss_id: &str) -> Arena {
    house_for(boss_id).arena
}

pub fn final_summit_boss(player_id: &str) -> &'static str {
    if clean_id(player_id) == FIRST_AND_FINAL_BOSS {
        "suzume"
    } else {
        FIRST_AND_FINAL_BOSS
    }
}

pub fn gauntlet_order(player_id: &str, mate_id: Option<&str>) -> Vec<&'static str> {
    let player = clean_id(player_id);
    let mate = mate_id.map(clean_id);
    let summit = final_summit_boss(player);
    SANCTUARY_WARDENS
        .iter()
        .copied()
        .filter(|&id| id != player && Some(id) != mate && id != summit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_final_boss_owns_a_unique_sanctuary_house_with_complete_lore() {
        let mut arenas = std::collections::BTreeSet::new();
        for id in FINAL_BOSSES {
            let h = house_for(id);
            assert_eq!(h.boss, id);
            assert!((1..=9).contains(&h.house_num));
            assert!(h.title.is_complete(), "{id}");
            assert!(h.pact_link.is_complete(), "{id}");
            assert!(arenas.insert(h.arena.id), "duplicate house arena for {id}");
        }
        assert_eq!(house_for(FIRST_AND_FINAL_BOSS).house_num, 9);
    }

    #[test]
    fn gauntlet_contains_only_villains_and_ends_at_oboro() {
        let order = gauntlet_order("kaito", None);
        assert_eq!(order, SANCTUARY_WARDENS);
        assert!(order.iter().all(|id| FINAL_BOSSES.contains(id)));
        assert!(!order.contains(&FIRST_AND_FINAL_BOSS));
        assert_eq!(final_summit_boss("kaito"), FIRST_AND_FINAL_BOSS);
        assert_eq!(final_summit_boss("oboro"), "suzume");
        assert!(!gauntlet_order("oboro", None).contains(&"suzume"));
    }

    #[test]
    fn oboro_is_both_the_first_and_final_main_villain() {
        let mut prog = crate::boss::BossProgression::default();
        assert_eq!(prog.current_boss_id("kaito"), FIRST_AND_FINAL_BOSS);
        assert!(!prog.is_final_gauntlet());
        prog.clears = FINAL_BOSSES.len();
        assert!(prog.is_final_gauntlet());
        assert_eq!(prog.current_boss_id("kaito"), FIRST_AND_FINAL_BOSS);
        assert_eq!(prog.current_boss_id("oboro"), "suzume");
    }
}
