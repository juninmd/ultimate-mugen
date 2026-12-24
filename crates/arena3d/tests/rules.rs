use ume_arena3d::*;

fn world() -> World {
    let mut world = World::new();
    world.ring.phase = Phase::Fight;
    world.drain();
    world
}

fn run(world: &mut World, steps: usize, mut intents: impl FnMut(usize) -> [Intent; 2]) -> Vec<Event> {
    let mut events = Vec::new();
    for i in 0..steps {
        world.step(intents(i));
        events.extend(world.drain());
    }
    events
}

fn has(events: &[Event], wanted: fn(&EventKind) -> bool) -> bool {
    events.iter().any(|e| wanted(&e.kind))
}

fn close(world: &mut World) {
    world.fighters[0].z = 1.6;
    world.fighters[1].z = 0.0;
}

const NONE: fn() -> Intent = Intent::default;

#[test]
fn three_light_presses_land_the_full_string_and_knock_the_rival_away() {
    let mut w = world();
    close(&mut w);
    let events = run(&mut w, 130, |i| [Intent { light: i % 12 == 0, ..NONE() }, NONE()]);
    assert!(w.fighters[1].hp <= 850.0, "hp {}", w.fighters[1].hp);
    assert!(events.iter().filter(|e| matches!(e.kind, EventKind::Hit { .. })).count() >= 4);
}

#[test]
fn side_dodge_beats_a_wave_that_would_hit_a_standing_target() {
    let hurt = |dodge: bool| {
        let mut w = world();
        w.fighters[0].energy = 100.0;
        run(&mut w, 110, |i| {
            let side = if dodge && i > 24 && i < 44 { 1.0 } else { 0.0 };
            [Intent { wave: i == 0, ..NONE() }, Intent { x: side, dash: dodge && i == 26, ..NONE() }]
        });
        w.fighters[1].hp < 1000.0
    };
    assert!(hurt(false));
    assert!(!hurt(true));
}

#[test]
fn a_late_guard_parries_and_an_early_one_only_blocks() {
    for (from, parried) in [(1, true), (0, false)] {
        let mut w = world();
        close(&mut w);
        if !parried {
            run(&mut w, 20, |_| [NONE(), Intent { guard: true, ..NONE() }]);
        }
        let events = run(&mut w, 30, |i| [Intent { light: i == 0, ..NONE() }, Intent { guard: i >= from, ..NONE() }]);
        assert_eq!(has(&events, |k| matches!(k, EventKind::Parry { .. })), parried);
        assert_eq!(has(&events, |k| matches!(k, EventKind::Block { .. })), !parried);
    }
}

#[test]
fn a_hit_from_behind_ignores_the_guard_direction_and_hurts_more() {
    let damage = |turned: bool| {
        let mut w = world();
        close(&mut w);
        let mut dealt = 0.0;
        for i in 0..14 {
            if turned {
                w.fighters[1].yaw = std::f32::consts::PI;
            }
            w.step([Intent { light: i == 0, ..NONE() }, NONE()]);
            dealt += w.drain().map(|e| if let EventKind::Hit { damage, .. } = e.kind { damage } else { 0.0 }).sum::<f32>();
        }
        dealt
    };
    assert!(damage(true) > damage(false));
}

#[test]
fn heavy_launches_and_pursuit_follows_into_the_air() {
    let mut w = world();
    close(&mut w);
    w.fighters[0].energy = 60.0;
    let mut top = 0.0f32;
    let mut events = Vec::new();
    for i in 0..60 {
        w.step([Intent { heavy: i == 0, dash: i == 34, ..NONE() }, NONE()]);
        events.extend(w.drain());
        top = top.max(w.fighters[0].y);
    }
    assert!(has(&events, |k| *k == EventKind::Vanish));
    assert!(top > 0.9);
}

#[test]
fn a_pillar_stops_waves_and_breaks() {
    let mut w = world();
    let pillar = w.pillars[0];
    let away = pillar.x.hypot(pillar.z);
    for (f, r) in w.fighters.iter_mut().zip([5.0, 12.0]) {
        (f.x, f.z) = (pillar.x / away * r, pillar.z / away * r);
    }
    w.fighters[0].energy = 100.0;
    run(&mut w, 100, |i| [Intent { wave: i % 60 == 0, ..NONE() }, NONE()]);
    assert_eq!(w.fighters[1].hp, 1000.0);
    assert!(!w.pillars[0].standing());
}

#[test]
fn the_special_needs_full_energy_and_stops_the_rival_while_it_charges() {
    let mut w = world();
    let events = run(&mut w, 2, |_| [Intent { special: true, ..NONE() }, NONE()]);
    assert!(has(&events, |k| *k == EventKind::Denied));
    run(&mut w, 20, |_| [NONE(), NONE()]);
    w.fighters[0].energy = 100.0;
    let before = w.fighters[1].x;
    run(&mut w, 30, |i| [Intent { special: i == 0, ..NONE() }, Intent { x: 1.0, ..NONE() }]);
    assert_eq!(w.caster(), Some(0));
    assert!((w.fighters[1].x - before).abs() < 0.5);
}

#[test]
fn training_never_ends_the_round() {
    let mut w = world();
    w.ring.training = true;
    w.fighters[1].hp = 5.0;
    close(&mut w);
    run(&mut w, 60 * 95, |i| [Intent { light: i % 20 == 0, ..NONE() }, NONE()]);
    assert_eq!(w.ring.phase, Phase::Fight);
    assert_eq!(w.fighters[1].hp, 1.0);
}
