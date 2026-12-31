use super::*;

#[test]
fn a_whole_installed_catalog_keeps_the_art_of_every_fighter() {
    let Some(checkout) = std::env::var_os("UME_FIGHTERS_CHECKOUT") else {
        return;
    };
    let mut waiting: Vec<_> = std::fs::read_dir(std::path::Path::new(&checkout).join("umf"))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|end| end == "zip"))
        .collect();
    let mut registry = Registry::new();
    for _ in 0..2 {
        registry.import_errors.clear();
        registry.imported_packs.clear();
        waiting.retain(|pack| {
            let failed = registry.import_errors.len();
            registry.import_zip(&std::fs::read(pack).unwrap()).unwrap();
            registry.import_errors.len() > failed
        });
    }
    let without_art: Vec<&str> = registry
        .chars
        .iter()
        .filter(|entry| {
            let drawn = entry
                .load(1)
                .is_ok_and(|def| def.sprites.values().any(|sprite| sprite.image.is_some()));
            entry.unload();
            !drawn
        })
        .map(|entry| entry.id.as_str())
        .collect();
    assert!(waiting.is_empty(), "{:?}", registry.import_errors);
    assert!(
        without_art.is_empty(),
        "{} of {} fighters lost their art: {without_art:?}",
        without_art.len(),
        registry.chars.len()
    );
}
