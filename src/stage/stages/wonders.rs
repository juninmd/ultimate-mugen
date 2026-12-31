#[cfg(not(target_arch = "wasm32"))]
use super::decode_illustration;
use super::{illustrated, StageEntry, StageKind};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, OnceLock};
#[cfg(not(target_arch = "wasm32"))]
use ume_engine::chardef::ImageData;

pub const WONDER_IDS: [&str; 15] = [
    "great_wall",
    "petra",
    "christ_redeemer",
    "texas",
    "chichen_itza",
    "colosseum",
    "taj_mahal",
    "pyramids_giza",
    "hanging_gardens",
    "temple_artemis",
    "statue_zeus",
    "mausoleum_halicarnassus",
    "colossus_rhodes",
    "lighthouse_alexandria",
    "paris",
];

#[cfg(not(target_arch = "wasm32"))]
const THUMB_BYTES: [&[u8]; 15] = [
    ume_content::art::THUMBS_GREAT_WALL,
    ume_content::art::THUMBS_PETRA,
    ume_content::art::THUMBS_CHRIST_REDEEMER,
    ume_content::art::THUMBS_TEXAS,
    ume_content::art::THUMBS_CHICHEN_ITZA,
    ume_content::art::THUMBS_COLOSSEUM,
    ume_content::art::THUMBS_TAJ_MAHAL,
    ume_content::art::THUMBS_PYRAMIDS_GIZA,
    ume_content::art::THUMBS_HANGING_GARDENS,
    ume_content::art::THUMBS_TEMPLE_ARTEMIS,
    ume_content::art::THUMBS_STATUE_ZEUS,
    ume_content::art::THUMBS_MAUSOLEUM_HALICARNASSUS,
    ume_content::art::THUMBS_COLOSSUS_RHODES,
    ume_content::art::THUMBS_LIGHTHOUSE_ALEXANDRIA,
    ume_content::art::THUMBS_PARIS,
];

#[cfg(not(target_arch = "wasm32"))]
const STAGE_BYTES: [&[u8]; 15] = [
    ume_content::art::GREAT_WALL,
    ume_content::art::PETRA,
    ume_content::art::CHRIST_REDEEMER,
    ume_content::art::TEXAS,
    ume_content::art::CHICHEN_ITZA,
    ume_content::art::COLOSSEUM,
    ume_content::art::TAJ_MAHAL,
    ume_content::art::PYRAMIDS_GIZA,
    ume_content::art::HANGING_GARDENS,
    ume_content::art::TEMPLE_ARTEMIS,
    ume_content::art::STATUE_ZEUS,
    ume_content::art::MAUSOLEUM_HALICARNASSUS,
    ume_content::art::COLOSSUS_RHODES,
    ume_content::art::LIGHTHOUSE_ALEXANDRIA,
    ume_content::art::PARIS,
];

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration_preview(id: &str) -> Option<Arc<ImageData>> {
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 15] = [const { OnceLock::new() }; 15];
    let index = WONDER_IDS.iter().position(|name| *name == id)?;
    IMAGES[index]
        .get_or_init(|| decode_illustration(THUMB_BYTES[index]).ok())
        .clone()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration(id: &str) -> Option<Arc<ImageData>> {
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 15] = [const { OnceLock::new() }; 15];
    let index = WONDER_IDS.iter().position(|name| *name == id)?;
    IMAGES[index]
        .get_or_init(|| decode_illustration(STAGE_BYTES[index]).ok())
        .clone()
}

fn entry(id: &'static str, name: &'static str, music: u32, thumb: [[u8; 3]; 3]) -> StageEntry {
    StageEntry {
        id: id.into(),
        name: name.into(),
        thumb,
        build: std::sync::Arc::new(move || illustrated(id, name, music, StageKind::Arena)),
    }
}

pub fn builtin() -> Vec<StageEntry> {
    vec![
        entry(
            "great_wall",
            "Grande Muralha da China",
            7,
            [[145, 138, 144], [128, 122, 115], [95, 80, 66]],
        ),
        entry(
            "petra",
            "Petra — Al-Khazneh",
            8,
            [[139, 105, 90], [165, 87, 51], [185, 116, 68]],
        ),
        entry(
            "christ_redeemer",
            "Cristo Redentor — Corcovado",
            9,
            [[110, 96, 113], [118, 85, 77], [121, 94, 90]],
        ),
        entry(
            "texas",
            "Cidade do Interior — Texas, EUA",
            10,
            [[198, 90, 99], [164, 89, 63], [201, 112, 58]],
        ),
        entry(
            "chichen_itza",
            "Chichén Itzá — Templo de Kukulcán",
            11,
            [[80, 51, 94], [92, 61, 62], [135, 113, 91]],
        ),
        entry(
            "colosseum",
            "Coliseu de Roma",
            12,
            [[167, 126, 115], [127, 81, 65], [221, 165, 86]],
        ),
        entry(
            "taj_mahal",
            "Taj Mahal — Palácio de Mármore",
            13,
            [[223, 205, 207], [174, 151, 129], [219, 211, 203]],
        ),
        entry(
            "pyramids_giza",
            "Pirâmides de Gizé",
            14,
            [[216, 129, 44], [141, 91, 46], [160, 105, 51]],
        ),
        entry(
            "hanging_gardens",
            "Jardins Suspensos da Babilônia",
            15,
            [[168, 200, 192], [154, 160, 125], [123, 140, 132]],
        ),
        entry(
            "temple_artemis",
            "Templo de Ártemis em Éfeso",
            16,
            [[47, 74, 78], [55, 86, 86], [146, 171, 169]],
        ),
        entry(
            "statue_zeus",
            "Estátua de Zeus em Olímpia",
            17,
            [[81, 62, 43], [113, 79, 41], [112, 93, 79]],
        ),
        entry(
            "mausoleum_halicarnassus",
            "Mausoléu de Halicarnasso",
            18,
            [[228, 183, 127], [186, 164, 119], [211, 194, 172]],
        ),
        entry(
            "colossus_rhodes",
            "Colosso de Rodes",
            19,
            [[64, 106, 122], [77, 102, 117], [94, 110, 101]],
        ),
        entry(
            "lighthouse_alexandria",
            "Farol de Alexandria — Pharos",
            20,
            [[71, 67, 58], [29, 38, 54], [149, 153, 156]],
        ),
        entry(
            "paris",
            "Paris — Cais do Sena",
            32,
            [[138, 104, 196], [238, 132, 150], [132, 88, 84]],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wonder_stages_decode_full_images_and_thumbnails() {
        assert_eq!(WONDER_IDS.len(), 15);
        for id in WONDER_IDS {
            let thumb = illustration_preview(id).expect("thumb");
            assert_eq!((thumb.w, thumb.h), (240, 135));
            #[cfg(not(target_arch = "wasm32"))]
            {
                let full = illustration(id).expect("full illustration");
                assert_eq!((full.w, full.h), (1672, 941));
            }
        }
    }

    #[test]
    fn wonder_entries_build_valid_stages() {
        let entries = builtin();
        assert_eq!(entries.len(), 15);
        for entry in entries {
            assert!(!entry.name.is_empty());
            let stage = (entry.build)();
            assert_eq!(stage.info.name, entry.name);
        }
    }
}
