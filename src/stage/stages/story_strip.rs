use super::decode_illustration;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

pub const STORY_ARENAS: [&str; 5] = ["brazil", "neon", "bamboo", "volcano", "dojo"];

#[cfg(not(target_arch = "wasm32"))]
pub fn story_strip(arena: &str) -> Option<Arc<ImageData>> {
    use std::sync::OnceLock;
    static STRIPS: [OnceLock<Option<Arc<ImageData>>>; 5] = [const { OnceLock::new() }; 5];
    let index = STORY_ARENAS.iter().position(|name| *name == arena)?;
    let bytes: [&[u8]; 5] = [
        ume_content::art::STORY_BRAZIL,
        ume_content::art::STORY_NEON,
        ume_content::art::STORY_BAMBOO,
        ume_content::art::STORY_VOLCANO,
        ume_content::art::STORY_DOJO,
    ];
    let image = STRIPS[index]
        .get_or_init(|| decode_illustration(bytes[index]).ok())
        .clone()?;
    super::story_loop::register(index, &image);
    Some(image)
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WEB_STRIP: std::cell::RefCell<Option<(String, Arc<ImageData>)>> = const { std::cell::RefCell::new(None) };
    static WANT_STRIP: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
pub fn story_strip(arena: &str) -> Option<Arc<ImageData>> {
    let image = WEB_STRIP.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .filter(|(key, _)| key == arena)
            .map(|(_, image)| image.clone())
    })?;
    super::story_loop::register(STORY_ARENAS.iter().position(|name| *name == arena)?, &image);
    Some(image)
}

#[cfg(target_arch = "wasm32")]
pub fn want_story_strip(arena: &str) {
    WANT_STRIP.with(|want| *want.borrow_mut() = Some(arena.to_string()));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn want_story_strip(_arena: &str) {}

#[cfg(target_arch = "wasm32")]
pub async fn prepare() -> Result<(), String> {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        fn ume_fetch_asset(path: &str) -> js_sys::Promise;
    }
    let Some(arena) = WANT_STRIP.with(|want| want.borrow_mut().take()) else {
        return Ok(());
    };
    if story_strip(&arena).is_some() || !STORY_ARENAS.contains(&arena.as_str()) {
        return Ok(());
    }
    let data = js_sys::futures::JsFuture::from(ume_fetch_asset(&format!(
        "assets/stages/story/{arena}.png"
    )))
    .await
    .map_err(|e| format!("Story strip download failed: {e:?}"))?;
    let image =
        super::web_decode::decode_opaque_illustration(&js_sys::Uint8Array::new(&data)).await?;
    WEB_STRIP.with(|cache| *cache.borrow_mut() = Some((arena, image)));
    Ok(())
}

pub const BACKDROP_DELTA: f32 = 0.21;

pub fn illustration_layout(
    span: f32,
    aspect: f32,
    h: f32,
    view_w: f32,
    camera_x: f32,
    reach: f32,
) -> (f32, f32, f32) {
    if span > 0.0 {
        let h = h.max(span / aspect);
        let w = (h * aspect).max(view_w);
        let x = ((view_w - w) * 0.5 - camera_x * w / span).clamp(view_w - w, 0.0);
        return (h, w, x);
    }
    let w = (h * aspect).max(view_w + 2.0 * BACKDROP_DELTA * reach.abs());
    let x = ((view_w - w) * 0.5 - camera_x * BACKDROP_DELTA).clamp(view_w - w, 0.0);
    (w / aspect, w, x)
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn backdrop_scrolls_at_fixed_delta_for_every_zoom_and_never_pins() {
        let aspect = 1672.0 / 941.0;
        for zoom in [1.0f32, 1.3, 1.61] {
            let view_w = 426.67 * zoom;
            let h = 240.0 * zoom * 1.7;
            let at = |cam: f32| illustration_layout(0.0, aspect, h, view_w, cam, 680.0);
            let (_, w, left) = at(-680.0);
            let (_, _, right) = at(680.0);
            assert!(
                ((left - right) - 1360.0 * BACKDROP_DELTA).abs() < 0.01
                    && left <= 0.0
                    && right >= view_w - w
            );
            let (_, _, a) = at(100.0);
            let (_, _, b) = at(200.0);
            assert!(((a - b) - 100.0 * BACKDROP_DELTA).abs() < 0.01);
        }
    }
}
