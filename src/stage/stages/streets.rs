#[cfg(not(target_arch = "wasm32"))]
use super::decode_illustration;
use super::{illustrated, StageEntry, StageKind};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, OnceLock};
#[cfg(not(target_arch = "wasm32"))]
use ume_engine::chardef::ImageData;

pub const STREET_IDS: [&str; 5] = [
    "junkyard",
    "street_bar",
    "street_restaurant",
    "barbershop",
    "football_pitch",
];

#[cfg(not(target_arch = "wasm32"))]
const THUMB_BYTES: [&[u8]; 5] = [
    ume_content::art::THUMBS_JUNKYARD,
    ume_content::art::THUMBS_STREET_BAR,
    ume_content::art::THUMBS_STREET_RESTAURANT,
    ume_content::art::THUMBS_BARBERSHOP,
    ume_content::art::THUMBS_FOOTBALL_PITCH,
];

#[cfg(not(target_arch = "wasm32"))]
const STAGE_BYTES: [&[u8]; 5] = [
    ume_content::art::JUNKYARD,
    ume_content::art::STREET_BAR,
    ume_content::art::STREET_RESTAURANT,
    ume_content::art::BARBERSHOP,
    ume_content::art::FOOTBALL_PITCH,
];

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration_preview(id: &str) -> Option<Arc<ImageData>> {
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 5] = [const { OnceLock::new() }; 5];
    let index = STREET_IDS.iter().position(|name| *name == id)?;
    IMAGES[index]
        .get_or_init(|| decode_illustration(THUMB_BYTES[index]).ok())
        .clone()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration(id: &str) -> Option<Arc<ImageData>> {
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 5] = [const { OnceLock::new() }; 5];
    let index = STREET_IDS.iter().position(|name| *name == id)?;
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
            "junkyard",
            "Ferro-Velho — Pátio das Sucatas",
            6,
            [[126, 76, 84], [163, 103, 75], [90, 67, 52]],
        ),
        entry(
            "street_bar",
            "Boteco da Esquina — Brasil",
            6,
            [[103, 69, 91], [209, 154, 119], [121, 93, 75]],
        ),
        entry(
            "street_restaurant",
            "Restaurante da Avenida — Noite",
            32,
            [[26, 26, 52], [152, 107, 79], [109, 89, 76]],
        ),
        entry(
            "barbershop",
            "Barbearia Clássica — Rua do Centro",
            10,
            [[118, 69, 86], [134, 102, 83], [131, 112, 99]],
        ),
        entry(
            "football_pitch",
            "Estádio de Futebol — Arquibancada Lotada",
            6,
            [[48, 55, 67], [105, 116, 86], [57, 143, 68]],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn street_stages_decode_full_images_and_thumbnails() {
        assert_eq!(STREET_IDS.len(), 5);
        for id in STREET_IDS {
            let thumb = illustration_preview(id).expect("thumb");
            assert_eq!((thumb.w, thumb.h), (240, 135));
            #[cfg(not(target_arch = "wasm32"))]
            {
                let full = illustration(id).expect("full illustration");
                assert_eq!((full.w, full.h), (1672, 941));
            }
        }
        assert!(illustration_preview("missing_street").is_none());
    }

    #[test]
    fn street_entries_build_valid_stages() {
        let entries = builtin();
        assert_eq!(entries.len(), 5);
        for entry in entries {
            let stage = (entry.build)();
            assert_eq!(stage.id, entry.id);
            assert_eq!(stage.info.name, entry.name);
        }
    }
}
