#[cfg(not(target_arch = "wasm32"))]
use super::decode_illustration;
use super::{illustrated, StageEntry, StageKind};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, OnceLock};
#[cfg(not(target_arch = "wasm32"))]
use ume_engine::chardef::ImageData;

pub const FRONTIER_IDS: [&str; 6] = [
    "glacier_lagoon",
    "sky_archipelago",
    "atlantis_depths",
    "steampunk_foundry",
    "haunted_hollow",
    "orbital_station",
];

#[cfg(not(target_arch = "wasm32"))]
const THUMB_BYTES: [&[u8]; 6] = [
    ume_content::art::THUMBS_GLACIER_LAGOON,
    ume_content::art::THUMBS_SKY_ARCHIPELAGO,
    ume_content::art::THUMBS_ATLANTIS_DEPTHS,
    ume_content::art::THUMBS_STEAMPUNK_FOUNDRY,
    ume_content::art::THUMBS_HAUNTED_HOLLOW,
    ume_content::art::THUMBS_ORBITAL_STATION,
];

#[cfg(not(target_arch = "wasm32"))]
const STAGE_BYTES: [&[u8]; 6] = [
    ume_content::art::GLACIER_LAGOON,
    ume_content::art::SKY_ARCHIPELAGO,
    ume_content::art::ATLANTIS_DEPTHS,
    ume_content::art::STEAMPUNK_FOUNDRY,
    ume_content::art::HAUNTED_HOLLOW,
    ume_content::art::ORBITAL_STATION,
];

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration_preview(id: &str) -> Option<Arc<ImageData>> {
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 6] = [const { OnceLock::new() }; 6];
    let index = FRONTIER_IDS.iter().position(|name| *name == id)?;
    IMAGES[index]
        .get_or_init(|| decode_illustration(THUMB_BYTES[index]).ok())
        .clone()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration(id: &str) -> Option<Arc<ImageData>> {
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 6] = [const { OnceLock::new() }; 6];
    let index = FRONTIER_IDS.iter().position(|name| *name == id)?;
    IMAGES[index]
        .get_or_init(|| decode_illustration(STAGE_BYTES[index]).ok())
        .clone()
}

fn entry(
    id: &'static str,
    name: &'static str,
    music: u32,
    kind: StageKind,
    thumb: [[u8; 3]; 3],
) -> StageEntry {
    StageEntry {
        id: id.into(),
        name: name.into(),
        thumb,
        build: std::sync::Arc::new(move || illustrated(id, name, music, kind)),
    }
}

pub fn builtin() -> Vec<StageEntry> {
    vec![
        entry(
            "glacier_lagoon",
            "Lagoa Glacial — Aurora Boreal",
            26,
            StageKind::GlacierLagoon,
            [[7, 20, 38], [47, 216, 208], [125, 255, 176]],
        ),
        entry(
            "sky_archipelago",
            "Arquipélago nas Nuvens",
            27,
            StageKind::SkyArchipelago,
            [[86, 184, 255], [207, 239, 255], [79, 196, 106]],
        ),
        entry(
            "atlantis_depths",
            "Atlântida Submersa",
            28,
            StageKind::AtlantisDepths,
            [[6, 26, 58], [12, 106, 120], [56, 216, 208]],
        ),
        entry(
            "steampunk_foundry",
            "Fundição a Vapor — Distrito das Engrenagens",
            29,
            StageKind::SteampunkFoundry,
            [[26, 20, 18], [184, 120, 58], [255, 138, 42]],
        ),
        entry(
            "haunted_hollow",
            "Vale Assombrado — Lua de Outono",
            30,
            StageKind::HauntedHollow,
            [[26, 18, 56], [255, 138, 42], [140, 255, 90]],
        ),
        entry(
            "orbital_station",
            "Estação Orbital — Cais Estelar",
            31,
            StageKind::OrbitalStation,
            [[4, 8, 20], [216, 226, 238], [60, 232, 255]],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontier_stages_decode_art_and_thumbnails() {
        assert_eq!(FRONTIER_IDS.len(), 6);
        for id in FRONTIER_IDS {
            let thumb = illustration_preview(id).expect("thumb");
            assert_eq!(thumb.w, 240);
            assert_eq!(thumb.h, 135);
            assert!(Arc::ptr_eq(&thumb, &illustration_preview(id).unwrap()));
            #[cfg(not(target_arch = "wasm32"))]
            {
                let full = illustration(id).expect("full illustration");
                assert_eq!((full.w, full.h), (1672, 941));
            }
        }
        assert!(illustration_preview("glacier_lagoon").is_some());
        assert!(illustration_preview("missing_stage").is_none());
    }

    #[test]
    fn frontier_entries_are_unique_and_build() {
        let entries = builtin();
        assert_eq!(entries.len(), 6);
        let mut ids: Vec<_> = entries.iter().map(|e| e.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 6);
        for entry in &entries {
            let stage = (entry.build)();
            assert_eq!(stage.id, entry.id);
            assert_eq!(stage.info.name, entry.name);
            assert!(matches!(
                stage.kind,
                StageKind::GlacierLagoon
                    | StageKind::SkyArchipelago
                    | StageKind::AtlantisDepths
                    | StageKind::SteampunkFoundry
                    | StageKind::HauntedHollow
                    | StageKind::OrbitalStation
            ));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn frontier_stages_have_decodable_sixteen_frame_loops() {
        for id in FRONTIER_IDS {
            let frames = super::super::looping::frames(id);
            assert_eq!(frames.len(), 16, "{id}");
            assert!(
                frames.iter().all(|frame| (frame.w, frame.h) == (1672, 941)),
                "{id}"
            );
            assert_ne!(
                frames.first().unwrap().rgba(),
                frames.last().unwrap().rgba(),
                "{id}"
            );
            assert_ne!(
                frames.first().unwrap().rgba(),
                frames.get(1).unwrap().rgba(),
                "{id}"
            );
        }
    }
}
