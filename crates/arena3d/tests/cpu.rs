use ume_arena3d::*;

fn duel(seed: u32, level: Level) -> (World, usize) {
    let mut w = World::new();
    w.ring.phase = Phase::Fight;
    let mut cpus = [Cpu::new(Level::Normal, seed * 77), Cpu::new(level, seed * 991)];
    let mut steps = 0;
    while w.ring.phase == Phase::Fight && steps < 6000 {
        let intents = [cpus[0].decide(&w, 0), cpus[1].decide(&w, 1)];
        w.step(intents);
        w.drain();
        steps += 1;
        for f in &w.fighters {
            assert!((f.x + f.y + f.z + f.yaw).is_finite());
            assert!(f.x.hypot(f.z) < ARENA_RADIUS + 0.2);
            assert!(f.y < 9.0);
        }
    }
    (w, steps)
}

#[test]
fn matches_always_end_inside_the_arena_and_harder_cpus_win_more() {
    let wins = |level| (1..=24).filter(|&s| duel(s, level).0.winner == Some(1)).count();
    let (easy, hard) = (wins(Level::Easy), wins(Level::Hard));
    assert!(easy < hard, "easy {easy} hard {hard}");
    assert!((1..=24).all(|s| duel(s, Level::Normal).0.ring.phase == Phase::Over));
}

#[test]
fn the_same_seed_replays_the_same_fight() {
    let (a, b) = (duel(9, Level::Hard), duel(9, Level::Hard));
    assert_eq!(a.1, b.1);
    assert_eq!(a.0.fighters[0].hp.to_bits(), b.0.fighters[0].hp.to_bits());
}
