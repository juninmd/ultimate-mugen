use super::sources::{MugenSources, MugenText};
use super::{assemble_mugen_char, info_text};
use crate::chardef::{Animation, CharDef};
use std::collections::{HashMap, HashSet};
use ume_formats::air::parse_air;
use ume_formats::ini::{find_section, parse_ini_no_lines};
use ume_formats::sff::decode_sff_only;
use ume_formats::vfs::{norm_path, resolve, resolve_key, text, Vfs};

const PORTRAITS: [(i32, i32); 2] = [(9000, 0), (9000, 1)];

pub fn without_states(cns: &str) -> String {
    let mut kept = String::new();
    let mut keep = true;
    for line in cns.lines() {
        if let Some(section) = line.trim_start().strip_prefix('[') {
            keep = !section
                .trim_start()
                .get(..5)
                .is_some_and(|word| word.eq_ignore_ascii_case("state"));
        }
        if keep {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

fn pictures(anims: &HashMap<i32, Animation>) -> HashSet<(i32, i32)> {
    anims
        .values()
        .flat_map(|anim| anim.frames.iter().map(|frame| (frame.group, frame.index)))
        .chain(PORTRAITS)
        .collect()
}

pub fn mugen_sprite_key(vfs: &Vfs, def_path: &str) -> Option<String> {
    let def_path = norm_path(def_path);
    let base = def_path.rsplit_once('/').map_or("", |(base, _)| base);
    let secs = parse_ini_no_lines(&text(vfs.get(&def_path)?));
    resolve_key(vfs, base, find_section(&secs, "files")?.get("sprite")?)
}

pub fn load_mugen_menu(
    vfs: &Vfs,
    def_path: &str,
    pal_no: i32,
    shown: &[i32],
) -> Result<CharDef, String> {
    let def_path = norm_path(def_path);
    let base = def_path
        .rsplit_once('/')
        .map(|(base, _)| base.to_string())
        .unwrap_or_default();
    let secs = parse_ini_no_lines(&text(vfs.get(&def_path).ok_or("def not found")?));
    let info = find_section(&secs, "info");
    let files = find_section(&secs, "files");
    let file = |key: &str| {
        files
            .and_then(|section| section.get(key))
            .and_then(|name| resolve(vfs, &base, name))
    };
    let mut anims = file("anim")
        .map(|bytes| parse_air(&text(bytes)))
        .unwrap_or_default();
    anims.retain(|no, _| shown.contains(no));
    let wanted = pictures(&anims);
    let sff = file("sprite")
        .map(|bytes| {
            decode_sff_only(bytes.as_ref(), |group, index| {
                wanted.contains(&(group, index))
            })
        })
        .transpose()?;
    let cns = file("cns").map(text).unwrap_or_default();
    let name = info_text(info, "name")
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| def_path.clone());
    let sources = MugenSources {
        id: format!("mugen:{def_path}"),
        author: info_text(info, "author").unwrap_or_default(),
        localcoord: info.and_then(|s| s.get("localcoord")).map(str::to_string),
        mugen_version: info.and_then(|s| s.get("mugenversion")).map(str::to_string),
        display_name: info_text(info, "displayname")
            .filter(|shown| !shown.is_empty())
            .unwrap_or_else(|| name.clone()),
        name,
        cns: MugenText::new("", without_states(&cns)),
        sff,
        anims,
        pal_files: (1..=12)
            .map(|no| file(&format!("pal{no}")).map(|act| act.to_vec()))
            .collect(),
        ..Default::default()
    };
    let mut d = assemble_mugen_char(sources, pal_no, true);
    d.stand_as_tall_as(1.0);
    Ok(d)
}

#[cfg(test)]
mod tests;
