#![cfg(fighters)]
use ume_native::effects::set_art_res;
use ume_native::{compile_native, compile_native_preview, NativeChar};

#[test]
fn preview_is_light_and_art_res_scales() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/chars/kaito.json");
    let fighter: NativeChar =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let full = compile_native(&fighter, 1, true);
    let preview = compile_native_preview(&fighter, 1);
    assert!(
        preview.anims.contains_key(&0) && preview.anims.contains_key(&181),
        "idle + win present"
    );
    assert!(
        preview.anims.len() <= 2 && preview.sprites.len() * 3 < full.sprites.len(),
        "preview rasterizes far fewer frames"
    );
    let shared = |k: &&(i32, i32)| {
        preview.sprites[*k].image.is_some()
            && full.sprites.get(*k).is_some_and(|s| s.image.is_some())
    };
    let key = *preview
        .sprites
        .keys()
        .filter(shared)
        .min()
        .expect("a sprite present in both");
    let base = &full.sprites[&key];
    set_art_res(6.0);
    let dense = &compile_native_preview(&fighter, 1).sprites[&key];
    assert!(
        dense.scale < base.scale && dense.width > base.width * 0.9,
        "6x art is denser than the default"
    );
}
