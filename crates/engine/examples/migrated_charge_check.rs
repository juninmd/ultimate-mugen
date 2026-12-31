use std::path::Path;
use std::sync::Arc;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_engine::rules::CHARGE_COMMAND;

const HOLD_TICKS: usize = 150;
const RELEASE_TICKS: usize = 90;

fn read_meta(folder: &Path, name: &str) -> Option<Arc<Vec<u8>>> {
    ["", "sprites"]
        .iter()
        .find_map(|sub| std::fs::read(folder.join(sub).join(name)).ok())
        .map(Arc::new)
}

fn charge(def: Arc<ume_engine::chardef::CharDef>) -> (i32, f32, bool) {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def, 1, 0, 2);
    m.start_round();
    let mut wait = 0;
    while (m.round_state != 2 || !m.fighters[0].ctrl) && wait < 4000 {
        m.tick(&[0, 0]);
        wait += 1;
    }
    m.fighters[0].power = 0.0;
    let mut state = 0;
    for _ in 0..HOLD_TICKS {
        m.tick(&[k::S, 0]);
        state = m.fighters[0].state_no;
    }
    let gained = m.fighters[0].power;
    for _ in 0..RELEASE_TICKS {
        m.tick(&[0, 0]);
    }
    (state, gained, m.fighters[0].ctrl)
}

fn main() {
    let mut failed = 0;
    for folder in std::env::args().skip(1) {
        let folder = Path::new(&folder);
        let Ok(files) = std::fs::read_dir(folder) else {
            continue;
        };
        let Some(json) = files
            .filter_map(|f| f.ok().map(|f| f.path()))
            .find(|p| p.extension().is_some_and(|x| x == "json") && !p.ends_with("meta.json"))
        else {
            continue;
        };
        let fighter = ume_native::parse_char(&std::fs::read_to_string(&json).unwrap()).unwrap();
        let Some(spec) = fighter.mugen.as_ref() else {
            continue;
        };
        let def = Arc::new(ume_native::exact::compile_exact_with(
            &fighter,
            spec,
            &|name| read_meta(folder, name),
            1,
            false,
            None,
        ));
        let listed = def.commands.iter().any(|c| c.name == CHARGE_COMMAND);
        let (state, gained, free) = charge(def);
        let ok = gained > 1000.0 && free;
        failed += usize::from(!ok);
        println!("{} {:<28} state {state:>5} power {gained:>6.0} listed {listed} free after release {free}", if ok { "ok  " } else { "FAIL" }, fighter.name);
    }
    println!("{failed} without a working charge");
}
