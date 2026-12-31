mod air_var;
mod anims;
mod charge_pose;
mod detail;
mod effects;
mod ki;
mod menu;
mod overlay;
mod pack;
mod shared;
mod spec;
mod start_taunt;
mod thumb;

pub use anims::{export_anims, import_anims};
pub use effects::{effect_numbers, EFFECT_BLOCK};
pub use overlay::{overlay_block, overlay_moves};
pub use pack::{decode_pack, encode_pack, unpack, Art, PackMeta, SpriteMeta, META};
pub use spec::{AddedArt, ExactAnim, ExactFrame, MugenFile, MugenSpec};
pub(super) use thumb::thumbnail;

use super::compile::extras::passives_cns;
use super::pack::read_sprite;
use super::pixel::sprite_roots;
use super::types::NativeChar;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use ume_engine::chardef::{CharDef, Source, FORCE};
use ume_engine::cns::parse_states;
use ume_engine::loader::{assemble_mugen_char, MugenSources, MugenText};

fn text(f: &MugenFile) -> MugenText {
    MugenText::new(f.name.clone(), f.text.clone())
}

fn wanted_sprites(spec: &MugenSpec, only: Option<&[i32]>) -> Option<HashSet<(i32, i32)>> {
    let only = only?;
    let mut keys: HashSet<(i32, i32)> = spec
        .anims
        .iter()
        .filter(|(id, _)| only.contains(id))
        .flat_map(|(_, a)| a.frames.iter().map(|f| (f.g, f.i)))
        .collect();
    keys.extend([(9000, 0), (9000, 1)]);
    Some(keys)
}

pub type Reader<'a> = &'a (dyn Fn(&str) -> Option<Arc<Vec<u8>>> + Sync);

pub fn sources(
    nc: &NativeChar,
    spec: &MugenSpec,
    read: Reader,
    with_images: bool,
    only: Option<&[i32]>,
) -> MugenSources {
    let meta = read(META).and_then(|bytes| serde_json::from_slice::<PackMeta>(&bytes).ok());
    let wanted = if with_images {
        wanted_sprites(spec, only)
    } else {
        Some(HashSet::new())
    };
    let decoded = meta.map(|meta| unpack(&meta, read, wanted.as_ref(), Art::OnDraw, true));
    let (sff, sounds, pal_files, packed, densities) = match decoded {
        Some(p) => (Some(p.sff), p.sounds, p.acts, p.packed, p.densities),
        None => (
            None,
            HashMap::new(),
            vec![None; 12],
            HashMap::new(),
            HashMap::new(),
        ),
    };
    MugenSources {
        id: format!("umf:{}", nc.id),
        name: spec.credit("name").unwrap_or(&nc.name).to_string(),
        display_name: nc.name.clone(),
        author: spec.credit("author").unwrap_or(&nc.author).to_string(),
        localcoord: spec.drawing_size(),
        mugen_version: spec.mugen_version.clone(),
        stcommon: spec.stcommon.as_ref().map(text),
        cns: text(&spec.cns),
        st: spec.st.iter().map(text).collect(),
        cmd: text(&spec.cmd),
        sff,
        anims: import_anims(&spec.anims),
        sounds,
        pal_files,
        packed,
        densities,
    }
}

fn retire_commands(spec: &MugenSpec, d: &mut CharDef) {
    if !spec.retired.is_empty() {
        d.commands.retain(|command| !spec.is_retired(&command.name));
        d.movelist.retain(|mv| !spec.is_retired(&mv.command));
        d.ai_commands.retain(|name| !spec.is_retired(name));
    }
}

fn rename_moves(d: &mut CharDef, spec: &MugenSpec) {
    for mv in &mut d.movelist {
        if let Some(name) = spec
            .names
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(&mv.command))
            .map(|(_, v)| v)
        {
            mv.name = name.clone();
        }
    }
}

fn pack_root(nc: &NativeChar) -> Option<PathBuf> {
    sprite_roots(nc.sprite_dir())
        .into_iter()
        .find(|root| read_sprite(root, META).is_some())
}

pub fn compile_exact(
    nc: &NativeChar,
    spec: &MugenSpec,
    pal_no: i32,
    with_images: bool,
    only: Option<&[i32]>,
) -> CharDef {
    let root = pack_root(nc).unwrap_or_default();
    compile_exact_with(
        nc,
        spec,
        &|name| read_sprite(&root, name),
        pal_no,
        with_images,
        only,
    )
}

pub fn compile_exact_with(
    nc: &NativeChar,
    spec: &MugenSpec,
    read: Reader,
    pal_no: i32,
    with_images: bool,
    only: Option<&[i32]>,
) -> CharDef {
    if let Some(shown) = only {
        return menu::compile(nc, spec, read, pal_no, with_images, shown);
    }
    let mut d = compile_original(nc, spec, read, pal_no, with_images, None);
    let anim_no: HashMap<String, i32> = spec
        .anims
        .keys()
        .map(|id| (id.to_string(), *id))
        .chain(effect_numbers(nc))
        .collect();
    ki::add_charge(nc, spec, &anim_no, &mut d);
    d
}

fn apply_constants(spec: &MugenSpec, d: &mut CharDef) {
    if !spec.constants.is_empty() {
        d.constants.extend(
            spec.constants
                .iter()
                .map(|(key, value)| (key.to_ascii_lowercase(), *value)),
        );
        d.refresh_sizes();
    }
    d.stand_as_tall_as(spec.stature.unwrap_or(1.0));
}

pub fn compile_original(
    nc: &NativeChar,
    spec: &MugenSpec,
    read: Reader,
    pal_no: i32,
    with_images: bool,
    only: Option<&[i32]>,
) -> CharDef {
    let mut d = assemble_mugen_char(
        sources(nc, spec, read, with_images, only),
        pal_no,
        with_images,
    );
    apply_constants(spec, &mut d);
    d.constants.extend(
        nc.stats
            .attack
            .filter(|level| *level != d.force())
            .map(|level| (FORCE.to_string(), level)),
    );
    let effects = effect_numbers(nc);
    effects::add_effects(nc, &effects, with_images, only, &mut d);
    let anim_no: HashMap<String, i32> = spec
        .anims
        .keys()
        .map(|id| (id.to_string(), *id))
        .chain(effects)
        .collect();
    let move_states = overlay_moves(nc, &anim_no, &mut d);
    let routes_before = d.states.get(&-1).map_or(0, |s| s.controllers.len());
    if let Some(passives) = &nc.passives {
        d.passives = passives.rules();
        parse_states(&passives_cns(nc), &mut d.states, true);
    }
    super::scripts::compile_scripts(nc.scripts.as_ref(), &anim_no, &move_states, &mut d.states);
    if let Some(routes) = d.states.get_mut(&-1) {
        let added = routes.controllers.len().saturating_sub(routes_before);
        routes.controllers.rotate_right(added);
    }
    retire_commands(spec, &mut d);
    super::scripts::script_commands(nc.scripts.as_ref(), &mut d.commands, &mut d.movelist);
    rename_moves(&mut d, spec);
    describe(nc, pal_no, with_images, only, &mut d);
    d
}

fn describe(
    nc: &NativeChar,
    pal_no: i32,
    with_images: bool,
    only: Option<&[i32]>,
    d: &mut CharDef,
) {
    d.source = Source::Mugen;
    d.series = nc.series.clone();
    d.description = nc.description.clone().unwrap_or_default();
    d.intro = nc.intro.clone().unwrap_or_default();
    d.taunt = nc.taunt.clone().unwrap_or_default();
    d.win_quote = nc.win_quote.clone().unwrap_or_default();
    d.boss = nc.boss;
    d.element = nc.element;
    d.form_name = nc.form.clone().unwrap_or_default();
    d.awakening = super::awakening::look(nc);
    if nc
        .abilities
        .as_ref()
        .is_some_and(|abilities| !abilities.forms.is_empty())
    {
        d.forms = super::forms::build_forms(nc, pal_no, with_images, only);
    }
    let cv = u32::from_str_radix(nc.color.trim_start_matches('#'), 16).unwrap_or(0x5a648c);
    d.color = [(cv >> 16) as u8, (cv >> 8) as u8, cv as u8];
    d.rivals = ume_engine::rivals::Rivals::new(&nc.id, &nc.rivals);
    d.speech = nc.speech.clone();
    if let Some(p) = &nc.profile {
        d.element = d.element.or_else(|| {
            p.element
                .as_deref()
                .and_then(ume_engine::element::Element::parse)
        });
        d.weakness = p
            .weakness
            .as_deref()
            .and_then(ume_engine::element::Element::parse);
    }
}
