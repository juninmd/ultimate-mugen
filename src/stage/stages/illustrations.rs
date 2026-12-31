use super::*;

pub(super) const ILLUSTRATION_IDS: [&str; 7] = [
    "dojo", "neon", "bamboo", "plains", "spirit", "volcano", "brazil",
];

pub fn scene_ids() -> Vec<&'static str> {
    ILLUSTRATION_IDS
        .iter()
        .chain(wonders::WONDER_IDS.iter())
        .chain(frontiers::FRONTIER_IDS.iter())
        .chain(streets::STREET_IDS.iter())
        .copied()
        .collect()
}

pub(crate) fn decode_illustration(bytes: &[u8]) -> Result<Arc<ImageData>, String> {
    let png = ume_formats::png::decode_png(bytes).map_err(|e| e.to_string())?;
    let (width, height) = (png.width, png.height);
    let rgba = match png.rgba {
        Some(rgba) => rgba,
        None => ume_formats::png::png_indexed_to_rgba(&png),
    };
    Ok(ImageData::new(width, height, rgba))
}

#[cfg(target_arch = "wasm32")]
pub fn illustration_preview(id: &str) -> Option<Arc<ImageData>> {
    #[cfg(feature = "model3d")]
    if id == super::airport::ID {
        return Some(super::airport::preview());
    }
    if wonders::WONDER_IDS.contains(&id)
        || ILLUSTRATION_IDS.contains(&id)
        || frontiers::FRONTIER_IDS.contains(&id)
        || streets::STREET_IDS.contains(&id)
        || id == "example"
    {
        return super::web_preview::get(id);
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration_preview(id: &str) -> Option<Arc<ImageData>> {
    #[cfg(feature = "model3d")]
    if id == super::airport::ID {
        return Some(super::airport::preview());
    }
    if let Some(image) = wonders::illustration_preview(id)
        .or_else(|| frontiers::illustration_preview(id))
        .or_else(|| streets::illustration_preview(id))
    {
        return Some(image);
    }
    if id == "example" {
        static EXAMPLE: OnceLock<Option<Arc<ImageData>>> = OnceLock::new();
        return EXAMPLE
            .get_or_init(|| decode_illustration(ume_content::art::THUMBS_EXAMPLE).ok())
            .clone();
    }
    use std::sync::OnceLock;
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 7] = [const { OnceLock::new() }; 7];
    let index = ILLUSTRATION_IDS.iter().position(|name| *name == id)?;
    let bytes: [&[u8]; 7] = [
        ume_content::art::THUMBS_DOJO,
        ume_content::art::THUMBS_NEON,
        ume_content::art::THUMBS_BAMBOO,
        ume_content::art::THUMBS_PLAINS,
        ume_content::art::THUMBS_SPIRIT,
        ume_content::art::THUMBS_VOLCANO,
        ume_content::art::THUMBS_BRAZIL,
    ];
    IMAGES[index]
        .get_or_init(|| decode_illustration(bytes[index]).ok())
        .clone()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn illustration(id: &str) -> Option<Arc<ImageData>> {
    if let Some(image) = wonders::illustration(id)
        .or_else(|| frontiers::illustration(id))
        .or_else(|| streets::illustration(id))
        .or_else(|| finale::illustration(id))
    {
        return Some(image);
    }
    use std::sync::OnceLock;
    static IMAGES: [OnceLock<Option<Arc<ImageData>>>; 7] = [const { OnceLock::new() }; 7];
    let index = ILLUSTRATION_IDS.iter().position(|name| *name == id)?;
    let bytes: [&[u8]; 7] = [
        ume_content::art::DOJO,
        ume_content::art::NEON,
        ume_content::art::BAMBOO,
        ume_content::art::PLAINS,
        ume_content::art::SPIRIT,
        ume_content::art::VOLCANO,
        ume_content::art::BRAZIL,
    ];
    IMAGES[index]
        .get_or_init(|| decode_illustration(bytes[index]).ok())
        .clone()
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WEB_ILLUSTRATION: std::cell::RefCell<Option<(String, Arc<ImageData>)>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
pub fn illustration(id: &str) -> Option<Arc<ImageData>> {
    WEB_ILLUSTRATION.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .filter(|(key, _)| key == id)
            .map(|(_, image)| image.clone())
    })
}

#[cfg(target_arch = "wasm32")]
pub async fn prepare_illustration(id: &str) -> Result<(), String> {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        fn ume_fetch_asset(path: &str) -> js_sys::Promise;
    }
    let known = ILLUSTRATION_IDS.contains(&id)
        || wonders::WONDER_IDS.contains(&id)
        || frontiers::FRONTIER_IDS.contains(&id)
        || streets::STREET_IDS.contains(&id)
        || finale::known(id)
        || id == "example";
    if !known && illustration(id).is_none() {
        return Err(format!("Unknown stage: {id}"));
    }
    let still = illustration(id).is_none().then(|| {
        js_sys::futures::JsFuture::from(ume_fetch_asset(&format!("assets/stages/{id}.png")))
    });
    let strip = story_strip::prepare().await;
    if let Some(still) = still {
        let data = still
            .await
            .map_err(|e| format!("Stage download failed: {e:?}"))?;
        looping::stream(id);
        let image =
            super::web_decode::decode_opaque_illustration(&js_sys::Uint8Array::new(&data)).await?;
        WEB_ILLUSTRATION.with(|cache| *cache.borrow_mut() = Some((id.to_string(), image)));
    } else {
        looping::stream(id);
    }
    strip
}

fn blank_art() -> Arc<ImageData> {
    ImageData::new(16, 9, [24u8, 40, 64, 255].repeat(16 * 9))
}

pub(super) fn illustrated(
    id: &'static str,
    name: &'static str,
    music: u32,
    kind: StageKind,
) -> Stage {
    Stage {
        id,
        info: info(name),
        art: StageArt::Illustrated {
            image: illustration(id).unwrap_or_else(blank_art),
            frames: looping::frames(id),
            ambience: ambience::profile_for(id),
            span: 0.0,
        },
        music,
        kind,
        bgm: None,
    }
}
