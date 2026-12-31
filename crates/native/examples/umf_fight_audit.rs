use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::InputSource;
use ume_engine::matchs::{Event, Match};
use ume_formats::vfs::{add_zip, find_char_defs, Vfs};
use ume_native::{compile_native, insert_installed_sprites, parse_char, NativeChar};

const FIGHT_TICKS: usize = 60 * 60;
const STUCK_TICKS: i32 = 300;
const UNDER_FLOOR: f32 = 20.0;
const FAR_AWAY: f32 = 900.0;

fn open_zip(path: &str) -> Result<Vfs, String> {
    let mut vfs = Vfs::new();
    add_zip(
        &mut vfs,
        &std::fs::read(path).map_err(|e| e.to_string())?,
        "",
    )
    .map_err(|e| e.to_string())?;
    Ok(vfs)
}

fn read_pack(path: &str) -> Result<NativeChar, String> {
    let vfs = open_zip(path)?;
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
    Ok(fighter)
}

fn read_rival() -> Result<Arc<CharDef>, String> {
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mugen/elecbyte.zip");
    let vfs = open_zip(&bundled.to_string_lossy())?;
    let def = find_char_defs(&vfs)
        .into_iter()
        .find_map(|def| ume_engine::loader::load_mugen_char(&vfs, &def, 1, true).ok());
    def.map(Arc::new).ok_or_else(|| "no bundled rival".into())
}

#[derive(Default)]
struct Fight {
    worst_ms: f64,
    hits: [usize; 2],
    damage: [f32; 2],
    off_stage: usize,
    stuck: BTreeMap<(usize, i32), i32>,
}

fn fight(left: &Arc<CharDef>, right: &Arc<CharDef>) -> Fight {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(left.clone(), 0, 6, 1);
    m.add_player(right.clone(), 1, 6, 2);
    m.start_round();
    let mut pilots = [Ai::new(6, 7), Ai::new(6, 13)];
    let mut seen = Fight::default();
    let mut without_control = [0i32; 2];
    let mut last_life = [0f32; 2];
    for _ in 0..FIGHT_TICKS {
        let roots = m.root_indices();
        let inputs = [pilots[0].poll(&m, roots[0]), pilots[1].poll(&m, roots[1])];
        let started = Instant::now();
        m.tick(&inputs);
        seen.worst_ms = seen.worst_ms.max(started.elapsed().as_secs_f64() * 1000.0);
        for event in m.events.drain(..) {
            if let Event::Hit { attacker_side, .. } = event {
                seen.hits[attacker_side.min(1)] += 1;
            }
        }
        for (side, &root) in m.root_indices().iter().enumerate() {
            let f = &m.fighters[root];
            seen.damage[1 - side] += (last_life[side] - f.life).max(0.0);
            last_life[side] = f.life;
            let held =
                m.round_state == 2 && f.alive && !f.ctrl && m.pause.is_none() && f.bind.is_none();
            without_control[side] = if held { without_control[side] + 1 } else { 0 };
            if without_control[side] > STUCK_TICKS {
                let longest = seen.stuck.entry((side, f.state_no)).or_default();
                *longest = (*longest).max(without_control[side]);
            }
            seen.off_stage += (f.pos.y > UNDER_FLOOR
                || f.pos.x.abs() > FAR_AWAY
                || !f.pos.y.is_finite()) as usize;
        }
        if m.match_over {
            break;
        }
    }
    seen
}

fn report(path: &str, rival: &Arc<CharDef>) -> Result<String, String> {
    let fighter = read_pack(path)?;
    let started = Instant::now();
    let def = Arc::new(compile_native(&fighter, 1, true));
    let load_ms = started.elapsed().as_secs_f64() * 1000.0;
    let seen = fight(&def, rival);
    Ok(format!(
        "{}\tload={load_ms:.0}ms\tworst_tick={:.2}ms\thits={:?}\tdamage={:.0}/{:.0}\toff_stage={}\tstuck={:?}\t{}",
        fighter.id, seen.worst_ms, seen.hits, seen.damage[0], seen.damage[1], seen.off_stage, seen.stuck,
        def.diagnostics().summary().replace(['\n', '\t'], " "),
    ))
}

fn main() -> Result<(), String> {
    let packs: Vec<String> = std::env::args().skip(1).collect();
    if packs.is_empty() {
        return Err("usage: umf_fight_audit <pack.zip>...".into());
    }
    let rival = read_rival()?;
    let mut failed = 0;
    for path in &packs {
        let line = std::panic::catch_unwind(|| report(path, &rival))
            .unwrap_or_else(|_| Err("panicked".into()));
        failed += line.is_err() as usize;
        println!(
            "{}",
            line.unwrap_or_else(|error| format!("{path}\tERROR {error}"))
        );
    }
    if failed > 0 {
        Err(format!("{failed} of {} packs failed", packs.len()))
    } else {
        Ok(())
    }
}
