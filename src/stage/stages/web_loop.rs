use super::looping::KEYFRAME_COUNT;
use std::cell::RefCell;
use std::sync::Arc;
use ume_content::{STAGE_LOOP_IDS, STAGE_LOOP_MIDPOINT_IDS};
use ume_engine::chardef::ImageData;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
    fn ume_fetch_asset(path: &str) -> js_sys::Promise;
}

type Frames = Vec<Arc<ImageData>>;

thread_local! {
    static LOADED: RefCell<Option<(String, Frames)>> = const { RefCell::new(None) };
    static WANTED: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn frames(id: &str) -> Frames {
    LOADED.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .filter(|(key, _)| key == id)
            .map_or_else(Vec::new, |(_, frames)| frames.clone())
    })
}

fn wanted(id: &str) -> bool {
    WANTED.with(|wanted| wanted.borrow().as_deref() == Some(id))
}

fn want(id: Option<&str>) {
    WANTED.with(|wanted| *wanted.borrow_mut() = id.map(str::to_string));
}

pub fn stream(id: &str) {
    if wanted(id) {
        return;
    }
    if !STAGE_LOOP_IDS.contains(&id) || !frames(id).is_empty() {
        return want(None);
    }
    want(Some(id));
    let id = id.to_string();
    wasm_bindgen_futures::spawn_local(async move {
        let images = load(&id).await;
        if !wanted(&id) {
            return;
        }
        want(None);
        if let Some(images) = images {
            LOADED.with(|cache| *cache.borrow_mut() = Some((id, images)));
        }
    });
}

async fn load(id: &str) -> Option<Frames> {
    let suffixes: &[&str] = if STAGE_LOOP_MIDPOINT_IDS.contains(&id) {
        &["", "-mid"]
    } else {
        &[""]
    };
    let downloads: Vec<JsFuture> = (0..KEYFRAME_COUNT)
        .flat_map(|frame| {
            suffixes
                .iter()
                .map(move |suffix| format!("assets/stages/animation/{id}/{frame:02}{suffix}.png"))
        })
        .map(|path| JsFuture::from(ume_fetch_asset(&path)))
        .collect();
    let mut images = Vec::with_capacity(downloads.len());
    for download in downloads {
        let data = js_sys::Uint8Array::new(&download.await.ok()?);
        if !wanted(id) {
            return None;
        }
        images.push(
            super::web_decode::decode_opaque_illustration(&data)
                .await
                .ok()?,
        );
    }
    Some(images)
}
