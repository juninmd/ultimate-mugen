use super::pack::act_name;
use super::{decode_pack, pack_root, MugenSpec, PackMeta, META};
use crate::pack::read_sprite;
use crate::types::NativeChar;
use ume_engine::chardef::Sprite;
use ume_engine::loader::portrait_from;
use ume_formats::act::decode_act;

const PORTRAITS: [(i32, i32); 2] = [(9000, 1), (9000, 0)];

fn palette(root: &std::path::Path, pal_no: i32) -> Option<Vec<u8>> {
    [pal_no.max(1), 1]
        .into_iter()
        .find_map(|no| read_sprite(root, &act_name(no as usize)).filter(|act| act.len() >= 768))
        .map(|act| decode_act(&act))
}

pub(crate) fn thumbnail(nc: &NativeChar, spec: &MugenSpec, pal_no: i32) -> Option<Sprite> {
    let root = pack_root(nc)?;
    let read = |name: &str| read_sprite(&root, name);
    let mut meta: PackMeta = serde_json::from_slice(&read(META)?).ok()?;
    let drawn = |key: (i32, i32)| {
        meta.sff
            .sprites
            .iter()
            .any(|s| (s.g, s.i) == key && s.file.is_some())
    };
    let idle = spec.anims.get(&0).and_then(|anim| {
        anim.frames
            .iter()
            .map(|frame| (frame.g, frame.i))
            .find(|key| drawn(*key))
    });
    let keys: Vec<(i32, i32)> = PORTRAITS.into_iter().chain(idle).collect();
    let wanted = keys.iter().copied().collect();
    meta.sff.sprites.retain(|s| keys.contains(&(s.g, s.i)));
    meta.sff.sprites.iter_mut().for_each(|s| s.detail = None);
    meta.acts.clear();
    let pack = decode_pack(&meta, &read, Some(&wanted), false);
    portrait_from(&pack.sff, palette(&root, pal_no).as_deref(), &keys)
}
