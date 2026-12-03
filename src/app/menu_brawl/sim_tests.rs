use super::*;

fn run(seconds: f32) -> (MenuBrawl, bool, bool) {
    let mut brawl = MenuBrawl::default();
    let (mut hurt, mut fell) = (false, false);
    for _ in 0..(seconds * 60.0) as usize {
        brawl.step(1.0 / 60.0);
        hurt |= brawl.fighters.iter().any(|f| f.phase == Phase::Hurt);
        fell |= brawl.fighters.iter().any(|f| f.phase == Phase::Fall);
    }
    (brawl, hurt, fell)
}

#[test]
fn the_brawl_keeps_everyone_on_the_stage_and_trades_blows() {
    let (brawl, hurt, fell) = run(60.0);
    assert!(hurt && fell, "a background brawl needs hits and knockdowns");
    assert!(brawl.fighters.iter().all(|f| (X_MIN..=X_MAX).contains(&f.x)));
}

#[test]
fn the_brawl_is_deterministic_so_screenshots_are_stable() {
    let (a, ..) = run(20.0);
    let (b, ..) = run(20.0);
    assert!(a.fighters.iter().zip(&b.fighters).all(|(x, y)| x.x == y.x && x.phase == y.phase));
}
