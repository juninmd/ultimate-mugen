use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use ume_engine::chardef::CharDef;
use ume_native::{compile_native, NativeChar};

pub type Fighter = (Arc<NativeChar>, Arc<CharDef>);

fn dir() -> String {
    std::env::var("UME_CHARS_DIR").unwrap_or_else(|_| "../../assets/chars".into())
}

pub fn native(id: &str) -> NativeChar {
    let path = format!("{}/{id}.json", dir());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn fighter(id: &str) -> Fighter {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<OnceLock<Fighter>>>>> = OnceLock::new();
    let slot = CACHE
        .get_or_init(Default::default)
        .lock()
        .unwrap()
        .entry(id.into())
        .or_default()
        .clone();
    slot.get_or_init(|| {
        let spec = native(id);
        let def = Arc::new(compile_native(&spec, 1, true));
        (Arc::new(spec), def)
    })
    .clone()
}

pub fn compiled(id: &str) -> Arc<CharDef> {
    fighter(id).1
}

pub fn is_3d(id: &str) -> bool {
    std::path::Path::new(&format!("{}/sprites/{id}/model.json", dir())).exists()
}

pub fn ids() -> Vec<String> {
    let mut ids: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|id| id != "index")
        .collect();
    ids.sort();
    ids
}

pub fn natives() -> Vec<NativeChar> {
    ids().iter().map(|id| native(id)).collect()
}

pub fn roster() -> impl Iterator<Item = Fighter> {
    ids().into_iter().map(|id| fighter(&id))
}
