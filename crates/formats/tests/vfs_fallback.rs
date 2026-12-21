use ume_formats::vfs::{resolve_key, Vfs};

const CHAR_DEF: &str = "[Files]\ncns = x.cns\nsprite = x.sff\n";

fn pack(files: &[(&str, &str)]) -> Vfs {
    let mut vfs = Vfs::new();
    for (key, body) in files {
        vfs.insert((*key).into(), body.as_bytes().to_vec());
    }
    vfs
}

#[test]
fn a_missing_file_is_not_borrowed_from_another_character() {
    let vfs = pack(&[
        ("pack/ryu/ryu.def", CHAR_DEF),
        ("pack/ryu/sound.snd", "ryu"),
        ("pack/ken/ken.def", CHAR_DEF),
    ]);
    assert_eq!(resolve_key(&vfs, "pack/ken", "sound.snd"), None);
    assert_eq!(
        resolve_key(&vfs, "pack/ryu", "sound.snd").as_deref(),
        Some("pack/ryu/sound.snd")
    );
}

#[test]
fn shared_folders_still_resolve_by_basename() {
    let vfs = pack(&[
        ("pack/chars/kfm/kfm.def", CHAR_DEF),
        (
            "pack/data/system.def",
            "[Files]\nspr = system.sff\nselect = select.def\n",
        ),
        ("pack/data/common1.cns", "common"),
        ("pack/font/f-4x6.fnt", "font"),
    ]);
    assert_eq!(
        resolve_key(&vfs, "pack/chars/kfm", "common1.cns").as_deref(),
        Some("pack/data/common1.cns")
    );
    assert_eq!(
        resolve_key(&vfs, "", "f-4x6.fnt").as_deref(),
        Some("pack/font/f-4x6.fnt")
    );
}

#[test]
fn files_in_a_parent_folder_of_the_character_still_resolve() {
    let vfs = pack(&[
        ("pack/shared.def", CHAR_DEF),
        ("pack/shared.snd", "snd"),
        ("pack/kfm/kfm.def", CHAR_DEF),
    ]);
    assert_eq!(
        resolve_key(&vfs, "pack/kfm", "shared.snd").as_deref(),
        Some("pack/shared.snd")
    );
}
