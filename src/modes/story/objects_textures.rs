use crate::gfx::*;
use std::cell::RefCell;
use std::collections::HashMap;
use ume_formats::png::decode_png;

macro_rules! bundled {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../../../assets/props/story/", $name, ".png")))),*]
    };
}

const BUNDLED: &[(&str, &[u8])] = bundled![
    "crate",
    "barrel",
    "car",
    "apple",
    "pizza",
    "roast",
    "gem",
    "battery",
    "truck",
    "log",
    "boulder",
    "wheel",
    "rocket",
    "sign",
    "spear",
    "ember",
    "lantern",
    "cage",
    "bomb",
    "powder",
    "popcorn_cart",
    "noodle_cart",
    "biker",
    "wheelie",
    "thief",
    "patrol",
    "dog",
    "cat",
    "monkey",
    "cow",
    "ox",
    "bull",
    "boar",
    "rat",
    "pigeon",
    "crow",
    "vulture",
    "dropping",
    "drone",
    "neighbour",
    "popcorn_bucket",
    "coconut",
    "coffee",
    "loot",
];

pub fn is_bundled(sprite: &str) -> bool {
    BUNDLED.iter().any(|(name, _)| *name == sprite)
}

thread_local! {
    static TEXTURES: RefCell<HashMap<String, Option<Texture2D>>> = RefCell::default();
}

pub fn with_texture(sprite: &str, paint: impl FnOnce(&Texture2D)) {
    TEXTURES.with(|cache| {
        let mut cache = cache.borrow_mut();
        let slot = cache.entry(sprite.to_string()).or_insert_with(|| {
            let png = BUNDLED.iter().find(|(name, _)| *name == sprite)?.1;
            let d = decode_png(png).ok()?;
            let rgba = d
                .rgba
                .clone()
                .unwrap_or_else(|| ume_formats::png::png_indexed_to_rgba(&d));
            let texture = Texture2D::from_rgba8(d.width as u16, d.height as u16, &rgba);
            texture.set_filter(FilterMode::Nearest);
            Some(texture)
        });
        if let Some(texture) = slot.as_ref() {
            paint(texture);
        }
    });
}
