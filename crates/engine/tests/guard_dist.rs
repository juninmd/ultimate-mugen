use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{Event, Match};

const STRIKE: &str = "
[Statedef 200]
type = S
movetype = A
physics = S
anim = 200
ctrl = 0

[State 200, hit]
type = HitDef
trigger1 = Time = 0
attr = S, NA
damage = 80, 10
hitflag = MAFD
guardflag = MA
pausetime = 0, 0
ground.velocity = -4
ground.hittime = 12
guard.dist = %DIST%

[State 200, end]
type = ChangeState
trigger1 = AnimTime = 0
value = 0
ctrl = 1
";

const SHOOTER: &str = "
[Statedef 1000]
type = S
movetype = A
physics = S
anim = 0

[State 1000, p]
type = Projectile
trigger1 = Time = 0
projanim = 1000
attr = S, NP
damage = 60, 8
hitflag = MAF
guardflag = MA
pausetime = 0, 0
ground.velocity = -2
ground.hittime = 10
velocity = 0
guard.dist = %DIST%
";

fn striker(guard_dist: f32) -> Arc<CharDef> {
    let mut c = mugen_char("p1", &STRIKE.replace("%DIST%", &guard_dist.to_string()));
    let def = Arc::get_mut(&mut c).expect("unique");
    for fr in &mut def.anims.get_mut(&200).unwrap().frames {
        if !fr.clsn1.is_empty() {
            fr.clsn1 = vec![[0.0, -70.0, 120.0, -20.0]];
        }
    }
    c
}

fn shooter(guard_dist: f32) -> Arc<CharDef> {
    let mut c = mugen_char("p1", &SHOOTER.replace("%DIST%", &guard_dist.to_string()));
    let def = Arc::get_mut(&mut c).expect("unique");
    for fr in &mut def.anims.get_mut(&1000).unwrap().frames {
        fr.clsn1 = vec![[0.0, -70.0, 120.0, 20.0]];
    }
    c
}

fn hold_back(m: &mut Match, ticks: i32) {
    let f = &mut m.fighters[1];
    f.state_no = 130;
    f.state_type = 'S';
    f.move_type = 'I';
    f.ctrl = true;
    f.hit_over_time = 0;
    f.hit_pause = 0;
    f.hit_shake = 0;
    f.asserted_commands.push(("holdback".to_string(), ticks));
}

fn hit_event(m: &Match) -> Option<Event> {
    m.events
        .iter()
        .rev()
        .find(|e| matches!(e, Event::Hit { .. }))
        .cloned()
}

#[test]
fn strike_past_guard_dist_ignores_guard_and_deals_full_damage() {
    let mut m = duel(striker(20.0), mugen_char("p2", ""));
    face_off(&mut m, 60.0);
    hold_back(&mut m, 120);
    let before = m.fighters[1].life;
    enter(&mut m, 0, 200);
    for _ in 0..12 {
        m.tick(&[0, 0]);
        if m.fighters[1].move_type == 'H' {
            break;
        }
    }
    let d = &m.fighters[1];
    assert!(
        !d.ghv.guarded,
        "a strike past guard.dist must not be blocked"
    );
    assert!(
        (before - d.life - 80.0).abs() <= 1.0,
        "expected full damage, got {}",
        before - d.life
    );
    assert!(
        matches!(hit_event(&m), Some(Event::Hit { guarded: false, .. })),
        "unguarded hit event expected"
    );
}

#[test]
fn strike_inside_guard_dist_still_blocks() {
    let mut m = duel(striker(100.0), mugen_char("p2", ""));
    face_off(&mut m, 60.0);
    hold_back(&mut m, 120);
    let before = m.fighters[1].life;
    enter(&mut m, 0, 200);
    for _ in 0..12 {
        m.tick(&[0, 0]);
        if m.fighters[1].move_type == 'H' {
            break;
        }
    }
    let d = &m.fighters[1];
    assert!(
        d.ghv.guarded,
        "a strike inside guard.dist must still be blocked"
    );
    assert!(
        (before - d.life - 10.0).abs() <= 1.0,
        "expected guard damage, got {}",
        before - d.life
    );
    assert!(
        matches!(hit_event(&m), Some(Event::Hit { guarded: true, .. })),
        "guarded hit event expected"
    );
}

#[test]
fn projectile_past_guard_dist_ignores_guard_and_deals_full_damage() {
    let mut m = duel(shooter(20.0), mugen_char("p2", ""));
    face_off(&mut m, 60.0);
    hold_back(&mut m, 120);
    let before = m.fighters[1].life;
    enter(&mut m, 0, 1000);
    for _ in 0..8 {
        m.tick(&[0, 0]);
        if m.fighters[1].move_type == 'H' {
            break;
        }
    }
    let d = &m.fighters[1];
    assert!(
        !d.ghv.guarded,
        "a projectile past guard.dist must not be blocked"
    );
    assert!(
        (before - d.life - 60.0).abs() <= 1.0,
        "expected full projectile damage, got {}",
        before - d.life
    );
    assert!(
        matches!(hit_event(&m), Some(Event::Hit { guarded: false, .. })),
        "unguarded projectile event expected"
    );
}

#[test]
fn projectile_inside_guard_dist_still_blocks() {
    let mut m = duel(shooter(100.0), mugen_char("p2", ""));
    face_off(&mut m, 60.0);
    hold_back(&mut m, 120);
    let before = m.fighters[1].life;
    enter(&mut m, 0, 1000);
    for _ in 0..8 {
        m.tick(&[0, 0]);
        if m.fighters[1].move_type == 'H' {
            break;
        }
    }
    let d = &m.fighters[1];
    assert!(
        d.ghv.guarded,
        "a projectile inside guard.dist must still be blocked"
    );
    assert!(
        (before - d.life - 8.0).abs() <= 1.0,
        "expected projectile guard damage, got {}",
        before - d.life
    );
    assert!(
        matches!(hit_event(&m), Some(Event::Hit { guarded: true, .. })),
        "guarded projectile event expected"
    );
}

#[test]
fn default_guard_dist_hitdef_blocks_a_manual_struct_hit() {
    let mut m = duel(mugen_char("p1", ""), mugen_char("p2", ""));
    face_off(&mut m, 60.0);
    hold_back(&mut m, 120);
    let mut hd = HitDefData::default();
    hd.guardflag = "MA".into();
    hd.guard_damage = 10.0;
    m.apply_hit(0, 1, &hd, (0.0, 0.0), None);
    assert!(
        m.fighters[1].ghv.guarded,
        "a manually built HitDef without guard distancing keeps blocking"
    );
}
