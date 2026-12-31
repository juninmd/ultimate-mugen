use super::*;
use crate::loader::load_mugen_char;
use ume_formats::vfs::add_zip;

const KFM: &str = "chars/kfm720/kfm720.def";

fn bundled() -> Vfs {
    let mut vfs = Vfs::new();
    let zip = include_bytes!("../../../../../assets/mugen/elecbyte.zip");
    add_zip(&mut vfs, zip, "").unwrap();
    vfs
}

#[test]
fn the_menu_draws_the_same_poses_as_the_fight_without_its_moves() {
    let vfs = bundled();
    let menu = load_mugen_menu(&vfs, KFM, 2, &[0, 181]).unwrap();
    let full = load_mugen_char(&vfs, KFM, 2, true).unwrap();
    assert_eq!(menu.constants, full.constants);
    assert_eq!(menu.palettes[&(1, 1)], full.palettes[&(1, 1)]);
    for frame in menu.anims.values().flat_map(|anim| &anim.frames) {
        let key = (frame.group, frame.index);
        assert_eq!(
            menu.indexed[&key].pixels.read(),
            full.indexed[&key].pixels.read()
        );
        assert_eq!(menu.indexed[&key].pal, full.indexed[&key].pal);
    }
    assert!(menu.anims.contains_key(&0) && !menu.anims.contains_key(&200));
    assert!(menu.states.is_empty() && menu.sounds.is_empty());
    assert!(menu.indexed.len() * 4 < full.indexed.len());
}

#[test]
fn a_fighter_without_its_sprite_file_is_reported_not_drawn_blank() {
    let mut vfs = Vfs::new();
    assert!(load_mugen_menu(&vfs, "a/a.def", 1, &[0]).is_err());
    vfs.insert("a/a.def".into(), b"[Files]\nsprite = a.sff\n".to_vec());
    vfs.insert("a/a.sff".into(), b"not a sprite file".to_vec());
    assert!(load_mugen_menu(&vfs, "a/a.def", 1, &[0]).is_err());
}
