use std::path::Path;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_formats::vfs::{add_zip, find_char_defs, Vfs};
use ume_native::{compile_native, insert_installed_sprites, parse_char};

const WATCHED_TICKS: usize = 24;

fn open_zip(path: &Path) -> Result<Vfs, String> {
    let mut vfs = Vfs::new();
    add_zip(
        &mut vfs,
        &std::fs::read(path).map_err(|e| e.to_string())?,
        "",
    )
    .map_err(|e| e.to_string())?;
    Ok(vfs)
}

fn read_fighter(path: &Path) -> Result<Arc<CharDef>, String> {
    let vfs = open_zip(path)?;
    if let Some(def) = find_char_defs(&vfs).into_iter().next() {
        return ume_engine::loader::load_mugen_char(&vfs, &def, 1, true).map(Arc::new);
    }
    let sheet = vfs
        .keys()
        .find(|key| key.ends_with(".json") && !key.contains("/sprites/"))
        .cloned()
        .ok_or("no fighter json")?;
    let fighter = parse_char(&String::from_utf8_lossy(
        &vfs.get(&sheet).ok_or("unreadable json")?,
    ))?;
    let art = vfs
        .keys()
        .filter_map(|key| Some((key.split_once("/sprites/")?.1.to_string(), vfs.handle(key)?)))
        .collect();
    insert_installed_sprites(fighter.sprite_dir(), art)?;
    Ok(Arc::new(compile_native(&fighter, 1, true)))
}

struct Dash {
    distance: f32,
    fastest: f32,
    states: Vec<i32>,
    crossed: bool,
}

fn dash(def: &Arc<CharDef>, key: u32, gap: f32) -> Dash {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def.clone(), 1, 0, 2);
    m.start_round();
    for _ in 0..1500 {
        if m.round_state == 2 && m.fighters.iter().all(|f| f.ctrl && f.state_no == 0) {
            break;
        }
        m.tick(&[0, 0]);
    }
    let start = if key == k::R { -gap / 2.0 } else { 0.0 };
    m.fighters[0].pos.x = start;
    m.fighters[1].pos.x = start + gap;
    for bits in [0, key, 0] {
        m.tick(&[bits, 0]);
    }
    let from = m.fighters[0].pos.x;
    let mut seen = Dash {
        distance: 0.0,
        fastest: 0.0,
        states: vec![],
        crossed: false,
    };
    let mut last = from;
    for _ in 0..WATCHED_TICKS {
        m.tick(&[key, 0]);
        let f = &m.fighters[0];
        seen.fastest = seen.fastest.max((f.pos.x - last).abs());
        last = f.pos.x;
        seen.crossed |= f.pos.x > m.fighters[1].pos.x;
        if seen.states.last() != Some(&f.state_no) {
            seen.states.push(f.state_no);
        }
    }
    seen.distance = last - from;
    seen
}

fn main() {
    println!("fighter\tforward\tfastest\tforward_states\tback\tfastest\tback_states\tcrossed\tdash_states");
    for path in std::env::args().skip(1) {
        let path = Path::new(&path);
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match read_fighter(path) {
            Ok(def) => {
                let (ahead, back, near) = (
                    dash(&def, k::R, 280.0),
                    dash(&def, k::L, 100.0),
                    dash(&def, k::R, 70.0),
                );
                println!(
                    "{name}\t{:.1}\t{:.1}\t{:?}\t{:.1}\t{:.1}\t{:?}\t{}\t{:?}",
                    ahead.distance,
                    ahead.fastest,
                    ahead.states,
                    back.distance,
                    back.fastest,
                    back.states,
                    near.crossed,
                    def.dash_states().list()
                );
            }
            Err(error) => println!("{name}\tERROR {error}"),
        }
    }
}
