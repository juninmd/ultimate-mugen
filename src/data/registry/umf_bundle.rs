use super::*;
use ume_formats::vfs::FileHandle;

const SPRITES: &str = "sprites/";
const EXTENSIONS: [&str; 5] = [".png", ".wav", ".act", ".ogg", ".glb"];
const DOCUMENTS: [&str; 3] = ["meta.json", "voice.json", "model.json"];

fn is_umf_fighter(json: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(json).is_ok_and(|value| {
        value
            .get("format")
            .and_then(|format| format.as_str())
            .is_some_and(|format| format.starts_with("umf/"))
            && value.get("moves").is_some()
            && value.get("anims").is_some()
    })
}

fn document(bytes: &[u8]) -> String {
    let body = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    std::str::from_utf8(body).map_or_else(|_| text(bytes), str::to_string)
}

fn sprite_files(vfs: &Vfs, dir: &str) -> Vec<(String, FileHandle)> {
    let prefix = format!("{dir}{SPRITES}");
    vfs.keys_from(&prefix)
        .map_while(|key| key.strip_prefix(&prefix).map(|name| (key, name)))
        .filter(|(_, name)| {
            !name.contains('/')
                && (EXTENSIONS.iter().any(|end| name.ends_with(end)) || DOCUMENTS.contains(name))
        })
        .filter_map(|(key, name)| Some((name.to_string(), vfs.handle(key)?)))
        .collect()
}

fn pack_owner<'a>(fighter: &'a NativeChar, files: &[(String, FileHandle)]) -> &'a str {
    let brings_a_model = files.iter().any(|(name, _)| name == "model.glb");
    if brings_a_model {
        &fighter.id
    } else {
        fighter.sprite_dir()
    }
}

impl Registry {
    /// Registers every UMF fighter found next to a `sprites/` folder in a pack: a json plus its PNG poses, no `.def`.
    pub(super) fn add_umf_bundles(&mut self, vfs: &Vfs) -> Vec<String> {
        let candidates: Vec<String> = vfs
            .keys()
            .filter(|key| {
                key.ends_with(".json") && !DOCUMENTS.iter().any(|name| key.ends_with(name))
            })
            .cloned()
            .collect();
        let mut added = Vec::new();
        for key in candidates {
            let Some(file) = vfs.get(&key) else { continue };
            let json = document(&file);
            if !is_umf_fighter(&json) {
                continue;
            }
            let dir = key
                .rsplit_once('/')
                .map(|(dir, _)| format!("{dir}/"))
                .unwrap_or_default();
            let files = sprite_files(vfs, &dir);
            let result = ume_native::parse_char(&json).and_then(|fighter| {
                if !files.is_empty() {
                    let owner = pack_owner(&fighter, &files);
                    ume_native::insert_installed_sprites(owner, files)?;
                }
                self.add_native_json(&json)
            });
            match result {
                Ok(_) => added.push(key),
                Err(error) => {
                    eprintln!("umf bundle {key}: {error}");
                    self.import_errors.push(format!("{key}: {error}"));
                }
            }
        }
        added
    }
}

#[cfg(all(test, fighters))]
mod tests {
    use super::*;

    fn fixture() -> Vfs {
        let mut fighter: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/chars/kaito.json")).unwrap();
        fighter["id"] = "bundle_probe".into();
        let mut vfs = Vfs::new();
        vfs.insert("probe/probe.json".into(), fighter.to_string().into_bytes());
        vfs.insert(
            "probe/sprites/01_idle.png".into(),
            include_bytes!("../../../assets/chars/sprites/kaito/01_idle.png").to_vec(),
        );
        vfs.insert("probe/sprites/notes.txt".into(), b"ignored".to_vec());
        vfs
    }

    #[test]
    fn json_with_sprites_folder_becomes_a_native_fighter() {
        let mut registry = Registry::new();
        let added = registry.add_umf_bundles(&fixture());
        assert_eq!(added, vec!["probe/probe.json".to_string()]);
        assert!(registry
            .chars
            .iter()
            .any(|entry| entry.id == "umf:bundle_probe"));
        assert!(ume_native::has_sprite_pack("bundle_probe"));
    }

    #[test]
    fn an_imported_fighter_keeps_the_accents_of_its_name() {
        let mut fighter: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/chars/kaito.json")).unwrap();
        fighter["id"] = "accent_probe".into();
        fighter["name"] = "Caburé Ñ 梟".into();
        let mut vfs = Vfs::new();
        vfs.insert(
            "probe/probe.json".into(),
            [b"\xef\xbb\xbf", fighter.to_string().as_bytes()].concat(),
        );
        let mut registry = Registry::new();
        registry.add_umf_bundles(&vfs);
        let entry = registry
            .chars
            .iter()
            .find(|entry| entry.id == "umf:accent_probe")
            .unwrap();
        assert_eq!(entry.name, "Caburé Ñ 梟");
    }

    #[test]
    fn a_3d_fighter_keeps_the_sprites_of_the_fighter_it_borrows_from() {
        let mut fighter: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/chars/kaito.json")).unwrap();
        fighter["id"] = "model_probe".into();
        fighter["spriteSet"] = "model_donor".into();
        let mut vfs = Vfs::new();
        vfs.insert("probe/probe.json".into(), fighter.to_string().into_bytes());
        for name in [
            "model.glb",
            "model.json",
            "voice.json",
            "voice.ogg",
            "meta.json",
        ] {
            vfs.insert(format!("probe/sprites/{name}"), b"{}".to_vec());
        }
        let mut registry = Registry::new();
        registry.add_umf_bundles(&vfs);
        assert!(
            ume_native::has_sprite_pack("model_probe")
                && !ume_native::has_sprite_pack("model_donor")
        );
        assert!(ume_native::sprite_pack_file("model_probe", "model.glb").is_some());
        assert!(ume_native::sprite_pack_file("model_probe", "voice.ogg").is_some());
    }

    #[test]
    fn plain_json_and_kits_are_not_fighters() {
        assert!(!is_umf_fighter(r#"{"format":"umf-kit/1","id":"x"}"#));
        assert!(!is_umf_fighter(r#"{"hello":1}"#));
        assert!(!is_umf_fighter("not json"));
    }

    #[test]
    fn real_goku_ssj4_bundle_registers_when_a_checkout_is_given() {
        let Some(checkout) = std::env::var_os("UME_FIGHTERS_CHECKOUT") else {
            return;
        };
        let dir = std::path::Path::new(&checkout).join("umf/Goku_SSJ4_UMF");
        let Ok(json) = std::fs::read(dir.join("goku_ssj4_umf.json")) else {
            return;
        };
        let mut vfs = Vfs::new();
        vfs.insert("g/goku_ssj4_umf.json".into(), json);
        for entry in std::fs::read_dir(dir.join("sprites")).unwrap().flatten() {
            vfs.insert(
                format!("g/sprites/{}", entry.file_name().to_string_lossy()),
                std::fs::read(entry.path()).unwrap(),
            );
        }
        let mut registry = Registry::new();
        let added = registry.add_umf_bundles(&vfs);
        assert_eq!(added.len(), 1, "{:?}", registry.import_errors);
        assert!(registry.import_errors.is_empty());
    }
}
