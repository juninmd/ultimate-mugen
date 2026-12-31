use super::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/chars");

fn packaged(id: &str, probe: &str) -> Vfs {
    let json = std::fs::read_to_string(format!("{DIR}/{id}.json")).unwrap();
    let renamed = json.replacen(
        &format!("\"id\": \"{id}\""),
        &format!("\"id\": \"{probe}\""),
        1,
    );
    assert_ne!(json, renamed);
    let mut vfs = Vfs::new();
    vfs.insert(
        ume_formats::vfs::norm_path(&format!("{probe}/{id}.json")),
        renamed.into_bytes(),
    );
    for file in std::fs::read_dir(format!("{DIR}/sprites/{id}"))
        .unwrap()
        .flatten()
    {
        let name = file.file_name().to_string_lossy().into_owned();
        vfs.insert(
            ume_formats::vfs::norm_path(&format!("{probe}/sprites/{name}")),
            std::fs::read(file.path()).unwrap(),
        );
    }
    vfs
}

fn shape(def: &CharDef) -> Vec<((i32, i32), u32, u32, u64)> {
    let mut rows: Vec<_> = def
        .sprites
        .iter()
        .filter_map(|(key, sprite)| {
            let image = sprite.image.as_ref()?;
            let sum = image.rgba().iter().fold(0u64, |sum, byte| {
                sum.wrapping_mul(31).wrapping_add(*byte as u64)
            });
            Some((*key, image.w as u32, image.h as u32, sum))
        })
        .collect();
    rows.sort_unstable();
    rows
}

#[test]
fn an_imported_fighter_looks_and_sounds_like_the_original_even_when_loaded_off_thread() {
    let mut registry = Registry::new();
    registry.add_umf_bundles(&packaged("kaito", "roundtrip_probe"));
    let find = |id: &str| registry.chars.iter().find(|entry| entry.id == id).unwrap();
    let original = find("umf:kaito").load(1).unwrap();
    let imported = find("umf:roundtrip_probe")
        .spawn_load(1)
        .unwrap()
        .join()
        .unwrap()
        .unwrap();
    assert!(shape(&original).len() > 50);
    assert_eq!(shape(&imported), shape(&original));
    let sounds = |def: &CharDef| {
        let mut keys: Vec<_> = def
            .sounds
            .iter()
            .map(|(key, wav)| (*key, wav.len()))
            .collect();
        keys.sort_unstable();
        keys
    };
    assert!(sounds(&original).iter().any(|(key, _)| *key == (200, 0)));
    assert_eq!(sounds(&imported), sounds(&original));
}
