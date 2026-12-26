use super::effects::{add_effects, effect_numbers};
use super::spec::MugenSpec;
use super::{
    apply_constants, describe, import_anims, unpack, wanted_sprites, Art, PackMeta, Reader, META,
};
use crate::types::NativeChar;
use ume_engine::chardef::CharDef;
use ume_engine::loader::{assemble_mugen_char, without_states, MugenSources, MugenText};

fn menu_sources(
    nc: &NativeChar,
    spec: &MugenSpec,
    read: Reader,
    with_images: bool,
    shown: &[i32],
) -> MugenSources {
    let meta = read(META)
        .filter(|_| with_images)
        .and_then(|bytes| serde_json::from_slice::<PackMeta>(&bytes).ok());
    let pack = meta.map(|meta| {
        unpack(
            &meta,
            read,
            wanted_sprites(spec, Some(shown)).as_ref(),
            Art::OnDraw,
            false,
        )
    });
    let (sff, pal_files, packed, densities) = pack.map_or_else(
        || (None, vec![None; 12], Default::default(), Default::default()),
        |pack| (Some(pack.sff), pack.acts, pack.packed, pack.densities),
    );
    let anims = spec
        .anims
        .iter()
        .filter(|(id, _)| shown.contains(id))
        .map(|(id, anim)| (*id, anim.clone()))
        .collect();
    MugenSources {
        id: format!("umf:{}", nc.id),
        name: spec.credit("name").unwrap_or(&nc.name).to_string(),
        display_name: nc.name.clone(),
        author: spec.credit("author").unwrap_or(&nc.author).to_string(),
        localcoord: spec.drawing_size(),
        mugen_version: spec.mugen_version.clone(),
        cns: MugenText::new(spec.cns.name.clone(), without_states(&spec.cns.text)),
        sff,
        anims: import_anims(&anims),
        pal_files,
        packed,
        densities,
        ..Default::default()
    }
}

pub(super) fn compile(
    nc: &NativeChar,
    spec: &MugenSpec,
    read: Reader,
    pal_no: i32,
    with_images: bool,
    shown: &[i32],
) -> CharDef {
    let mut d = assemble_mugen_char(
        menu_sources(nc, spec, read, with_images, shown),
        pal_no,
        with_images,
    );
    apply_constants(spec, &mut d);
    add_effects(nc, &effect_numbers(nc), with_images, Some(shown), &mut d);
    describe(nc, pal_no, with_images, Some(shown), &mut d);
    d
}

#[cfg(test)]
mod tests;
