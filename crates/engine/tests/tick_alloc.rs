use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::InputSource;
use ume_engine::loader::load_mugen_char;
use ume_engine::matchs::{Match, Rite};
use ume_formats::vfs::{add_zip, find_char_defs, Vfs};

struct Counting;
thread_local! { static ALLOCS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
fn count() {
    ALLOCS.with(|c| c.set(c.get() + 1));
}
fn allocs() -> usize {
    ALLOCS.with(|c| c.get())
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count();
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count();
        System.realloc(p, l, n)
    }
}
#[global_allocator]
static A: Counting = Counting;

#[test]
fn tick_allocations() {
    let mut v = Vfs::new();
    add_zip(
        &mut v,
        include_bytes!("../../../assets/mugen/elecbyte.zip"),
        "",
    )
    .unwrap();
    let def = find_char_defs(&v).into_iter().next().unwrap();
    let d = Arc::new(load_mugen_char(&v, &def, 1, false).unwrap());
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(d.clone(), 0, 8, 1);
    m.add_player(d, 1, 8, 2);
    m.start_round();
    for _ in 0..200 {
        m.tick(&[0, 0]);
    }
    let before = allocs();
    let n = 600;
    for _ in 0..n {
        m.tick(&[0, 0]);
    }
    let per = (allocs() - before) as f64 / n as f64;
    println!("allocations per tick: {per:.2}");
    assert!(per <= 0.5, "match tick allocates {per:.2} times per tick");
}

#[test]
fn ten_fighters_tick_time() {
    let mut v = Vfs::new();
    add_zip(
        &mut v,
        include_bytes!("../../../assets/mugen/elecbyte.zip"),
        "",
    )
    .unwrap();
    let def = find_char_defs(&v).into_iter().next().unwrap();
    let d = Arc::new(load_mugen_char(&v, &def, 1, false).unwrap());
    let mut m = Match::new(common_def(), None, flat_stage());
    m.team_simul = true;
    for k in 0..10 {
        m.add_player(d.clone(), k % 2, 8, 1 + k as i32 % 4);
    }
    m.start_round();
    let inputs = [0u32; 10];
    for _ in 0..200 {
        m.tick(&inputs);
    }
    let n = 1000;
    let t = std::time::Instant::now();
    for _ in 0..n {
        m.tick(&inputs);
    }
    let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
    println!("10-fighter tick: {us:.1} us");
    if !cfg!(debug_assertions) {
        assert!(us < 1000.0, "10-fighter tick took {us:.1} us");
    }
}

#[test]
fn boss_mode_twenty_vs_one_ticks_without_allocating() {
    let mut v = Vfs::new();
    add_zip(
        &mut v,
        include_bytes!("../../../assets/mugen/elecbyte.zip"),
        "",
    )
    .unwrap();
    let def = find_char_defs(&v).into_iter().next().unwrap();
    let d = Arc::new(load_mugen_char(&v, &def, 1, false).unwrap());
    let mut m = Match::new(common_def(), None, flat_stage());
    m.team_simul = true;
    m.add_player(d.clone(), 1, 8, 2);
    for _ in 0..20 {
        m.add_player(d.clone(), 0, 8, 1);
    }
    m.start_round();
    assert!(m.enable_boss());
    let inputs = [0u32; 21];
    for _ in 0..200 {
        m.tick(&inputs);
    }
    let before = allocs();
    let n = 600;
    let t = std::time::Instant::now();
    for _ in 0..n {
        m.tick(&inputs);
    }
    let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
    let per = (allocs() - before) as f64 / n as f64;
    println!("boss 20v1 tick: {us:.1} us, {per:.2} allocations");
    assert!(per <= 0.5, "boss tick allocates {per:.2} times per tick");
    if !cfg!(debug_assertions) {
        assert!(us < 2000.0, "boss 20v1 tick took {us:.1} us");
    }
}

#[test]
fn a_hundred_arena_foes_tick_without_allocating() {
    let mut v = Vfs::new();
    add_zip(
        &mut v,
        include_bytes!("../../../assets/mugen/elecbyte.zip"),
        "",
    )
    .unwrap();
    let def = find_char_defs(&v).into_iter().next().unwrap();
    let d = Arc::new(load_mugen_char(&v, &def, 1, false).unwrap());
    for teams in [2, 4] {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.team_simul = true;
        m.add_player(d.clone(), 0, 8, 1);
        for _ in 0..100 {
            m.add_player(d.clone(), 1, 8, 2);
        }
        m.start_round();
        m.enable_power_arena();
        m.enable_swarm(100);
        m.enable_factions(teams);
        let mut cpus: Vec<Ai> = (0..101).map(|seed| Ai::new(4, seed + 1)).collect();
        let mut inputs = [0u32; 101];
        for _ in 0..400 {
            m.tick(&inputs);
        }
        let (before, start) = (allocs(), std::time::Instant::now());
        for _ in 0..300 {
            m.tick(&inputs);
        }
        let (per, idle) = (
            (allocs() - before) as f64 / 300.0,
            start.elapsed().as_secs_f64() * 1e6 / 300.0,
        );
        let (mut think, mut fight, mut worst) = (0.0, 0.0, 0.0f64);
        for _ in 0..600 {
            let t = std::time::Instant::now();
            for (i, ai) in cpus.iter_mut().enumerate() {
                inputs[i] = ai.poll(&m, i);
            }
            let polled = t.elapsed().as_secs_f64() * 1e6;
            m.tick(&inputs);
            let all = t.elapsed().as_secs_f64() * 1e6;
            think += polled;
            fight += all - polled;
            worst = worst.max(all);
        }
        println!("{teams} teams, 100 foes: idle {idle:.0} us, {per:.2} allocations; fighting ai {:.0} us + tick {:.0} us, worst {worst:.0} us", think / 600.0, fight / 600.0);
        assert!(per <= 0.5, "a full arena allocates {per:.2} times per tick");
        if !cfg!(debug_assertions) {
            assert!(
                (think + fight) / 600.0 < 8000.0,
                "a full arena takes {:.0} us",
                (think + fight) / 600.0
            );
        }
    }
}

#[test]
fn the_ordeals_tick_without_allocating() {
    for rite in [
        Rite::Tempest,
        Rite::Caldera,
        Rite::Deck,
        Rite::Throne,
        Rite::Whiteout,
        Rite::Moonless,
        Rite::Mirage,
        Rite::Toll,
        Rite::Bloom,
        Rite::Court,
    ] {
        ordeal_ticks_without_allocating(rite);
    }
}

fn ordeal_ticks_without_allocating(rite: Rite) {
    let mut v = Vfs::new();
    add_zip(
        &mut v,
        include_bytes!("../../../assets/mugen/elecbyte.zip"),
        "",
    )
    .unwrap();
    let def = find_char_defs(&v).into_iter().next().unwrap();
    let d = Arc::new(load_mugen_char(&v, &def, 1, false).unwrap());
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(d.clone(), 0, 8, 1);
    m.add_player(d.clone(), 1, 8, 2);
    if rite == Rite::Court {
        m.team_simul = true;
        for _ in 0..5 {
            m.add_player(d.clone(), 1, 8, 2);
        }
    }
    m.start_round();
    assert!(m.enable_ordeal(rite));
    for _ in 0..200 {
        m.tick(&[0, 0]);
    }
    let before = allocs();
    let n = 2400;
    let mut perils = 0;
    for _ in 0..n {
        m.tick(&[0, 0]);
        perils += m
            .ordeal
            .as_ref()
            .map_or(0, |ordeal| ordeal.live_perils().count());
    }
    let per = (allocs() - before) as f64 / n as f64;
    println!("{rite:?} tick: {per:.2} allocations, {perils} perils seen");
    assert!(perils > 0, "{rite:?} never threw anything");
    assert!(per <= 0.5, "{rite:?} allocates {per:.2} times per tick");
}
