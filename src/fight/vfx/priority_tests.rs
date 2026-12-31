use super::{sheet::SheetKind, Vfx, MAX_FLOATS, MAX_PARTS, MAX_RINGS};

#[test]
fn a_crowd_of_cpu_effects_never_evicts_the_players_particles() {
    let mut v = Vfx::new();
    v.set_priority(false);
    for _ in 0..MAX_PARTS / 2 {
        v.glow(0.0, 0.0, 4.0, 1.0, [1.0, 0.0, 0.0]);
    }
    v.set_priority(true);
    v.glow(1.0, 2.0, 6.0, 1.0, [0.0, 1.0, 0.0]);
    v.set_priority(false);
    for _ in 0..MAX_PARTS / 2 {
        v.glow(3.0, 4.0, 4.0, 1.0, [1.0, 0.0, 0.0]);
    }
    v.trim_parts();
    assert!(v.parts.len() <= MAX_PARTS);
    assert!(
        v.parts.iter().any(|p| p.priority && p.x == 1.0),
        "the player's particle survived the crowd"
    );
}

#[test]
fn rings_floats_and_sheets_reserve_room_for_the_player() {
    let mut v = Vfx::new();
    v.set_priority(false);
    for _ in 0..MAX_RINGS * 2 {
        v.ring(0.0, 0.0, 20.0, 0.4, 1.0, [1.0, 0.0, 0.0]);
    }
    for _ in 0..MAX_FLOATS * 2 {
        v.float(0.0, 0.0, "cpu".into(), 6.0, [1.0, 0.0, 0.0]);
    }
    for _ in 0..40 {
        v.sheets.spawn(SheetKind::HitSpark, 0.0, 0.0, 20.0, 0.0);
    }
    v.set_priority(true);
    v.ring(7.0, 0.0, 40.0, 0.5, 2.0, [0.0, 1.0, 0.0]);
    v.float(7.0, 0.0, "player".into(), 8.0, [0.0, 1.0, 0.0]);
    v.sheets.spawn(SheetKind::SuperFlash, 7.0, 0.0, 40.0, 0.0);
    assert!(v.rings.len() <= MAX_RINGS && v.rings.iter().any(|r| r.priority && r.x == 7.0));
    assert!(
        v.floats.len() <= MAX_FLOATS && v.floats.iter().any(|f| f.priority && f.text == "player")
    );
    assert!(v.sheets.count() <= 20 && v.sheets.has_priority_at(7.0));
}
