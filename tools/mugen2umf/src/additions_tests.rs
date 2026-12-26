use crate::source::Source;
use crate::{additions, bundle, convert, extra, parity, routes};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use ume_formats::vfs::{add_zip, Vfs};

pub struct Folder(pub PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn kfm() -> Source {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/mugen/elecbyte.zip"
    ))
    .unwrap();
    let mut vfs = Vfs::new();
    add_zip(&mut vfs, &bytes, "").unwrap();
    Source {
        vfs,
        def: "chars/kfm/kfm.def".into(),
    }
}

pub fn layered(name: &str, raw: Value) -> Result<(Folder, bundle::Loaded), String> {
    let out = Folder(std::env::temp_dir().join(format!("mugen2umf-{name}-{}", std::process::id())));
    let bundle_dir = out.0.join("bundle");
    std::fs::create_dir_all(&bundle_dir).unwrap();
    let extra_path = out.0.join("extra.json");
    std::fs::write(&extra_path, raw.to_string()).unwrap();
    let mut made = convert::convert(&kfm(), "kfm_plus", None).unwrap();
    extra::layer(&mut made, &extra_path)?;
    convert::write(&made, &bundle_dir, "kfm_plus").unwrap();
    let loaded = bundle::load(&bundle_dir)?;
    Ok((out, loaded))
}

#[test]
fn a_new_size_and_new_actions_change_the_fighter_but_not_the_original_data() {
    let extra = json!({
        "mugenConstants": {"size.yscale": 1.8},
        "mugenAnims": {"9100": {"frames": [{"g": 0, "i": 0, "t": 4}, {"g": 0, "i": 1, "t": -1}]}},
    });
    let (_folder, loaded) = layered("additions", extra).unwrap();
    let full = Arc::new(bundle::compile(&loaded, 1, true).unwrap());
    assert_eq!((full.scale_x, full.scale_y), (1.0, 1.8));
    assert_eq!(full.anims[&9100].frames.len(), 2);
    let src = kfm();
    let sources = ume_engine::loader::read_mugen_sources(&src.vfs, &src.def).unwrap();
    let orig = Arc::new(ume_engine::loader::assemble_mugen_char(
        sources.clone(),
        1,
        true,
    ));
    let base = Arc::new(bundle::compile_base(&loaded, 1, true).unwrap());
    let report = parity::parity(
        "kfm",
        &orig,
        &base,
        &full,
        &routes::routes(&sources, &orig.commands),
    );
    assert!(report.identical, "{}", report.markdown());
}

#[test]
fn additions_never_replace_what_the_original_has() {
    let refused = |name: &str, raw: Value| layered(name, raw).err().expect("must be refused");
    let anim = refused("taken-anim", json!({"mugenAnims": {"0": {"frames": []}}}));
    assert!(anim.contains("already exists"), "{anim}");
}

#[test]
fn an_exact_fighter_transforms_into_its_own_named_forms() {
    let form = |id: &str, name: &str| json!({"id": id, "name": name, "cost": 1000, "awakening": {"element": "ki", "color": "#cfd8ff"}});
    let (_folder, loaded) = layered(
        "forms",
        json!({"abilities": {"forms": [form("one", "First"), form("two", "Second")]}}),
    )
    .unwrap();
    let full = bundle::compile(&loaded, 1, true).unwrap();
    let names: Vec<&str> = full.forms.iter().map(|form| form.name.as_str()).collect();
    assert_eq!(names, ["First", "Second"]);
    assert!(
        full.forms.iter().all(|form| form.look.is_some()),
        "each form has its own aura"
    );
}

fn repainted(palettes: Value) -> Result<convert::Bundle, String> {
    let mut made = convert::convert(&kfm(), "kfm_pal", None).unwrap();
    made.files.push(("pal1.act".into(), vec![7; 768]));
    let mut keys = json!({ "mugenPalettes": palettes })
        .as_object()
        .unwrap()
        .clone();
    additions::apply(&mut made, &mut keys).map(|_| made)
}

#[test]
fn a_new_palette_recolors_only_the_listed_indexes() {
    let made = repainted(json!({"9": {"from": 1, "colors": {"250": "#102030"}}})).unwrap();
    let act = &made
        .files
        .iter()
        .find(|(name, _)| name == "pal9.act")
        .unwrap()
        .1;
    let changed: Vec<usize> = (0..768).filter(|&at| act[at] != 7).collect();
    assert_eq!(changed, [15, 16, 17], "an .act file stores index 255 first");
    assert_eq!(act[15..18], [0x10, 0x20, 0x30]);
    assert_eq!(made.json["mugen"]["added"]["palettes"], json!([9]));
}

#[test]
fn a_bad_palette_is_refused() {
    let refused = |palettes: Value| repainted(palettes).err().expect("must be refused");
    assert!(refused(json!({"13": {"from": 1, "colors": {}}})).contains("out of"));
    assert!(refused(json!({"9": {"from": 2, "colors": {}}})).contains("no palette 2"));
    assert!(refused(json!({"9": {"from": 1, "colors": {"250": "silver"}}})).contains("bad color"));
}

#[test]
fn a_retired_command_leaves_the_fighter_but_stays_in_the_original_data() {
    let has = |d: &ume_engine::chardef::CharDef, name: &str| {
        let listed = d.movelist.iter().any(|mv| mv.command == name);
        let typed = d.commands.iter().any(|c| c.name == name);
        let cpu = d.ai_commands.iter().any(|c| c == name);
        (typed, listed, cpu)
    };
    let extra = json!({"mugenRetired": ["qcf_x"]});
    let (_folder, loaded) = layered("retired", extra).unwrap();
    let full = bundle::compile(&loaded, 1, false).unwrap();
    let base = bundle::compile_base(&loaded, 1, false).unwrap();
    assert_eq!(has(&full, "QCF_x"), (false, false, false));
    assert_eq!(has(&base, "QCF_x"), (true, true, true));
    assert_eq!(has(&full, "QCF_y"), has(&base, "QCF_y"));
}

#[test]
fn a_command_the_fighter_never_had_cannot_be_retired() {
    let error = layered("retired-unknown", json!({"mugenRetired": ["SPECIAL 99"]})).err();
    assert!(error.unwrap().contains("no command SPECIAL 99"));
}
