use crate::support;
use support::*;
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::Event;

fn strike_and_hurt_char(name: &str, native: bool) -> std::sync::Arc<ume_engine::chardef::CharDef> {
    let mut c = mugen_char(name, "");
    let def = std::sync::Arc::get_mut(&mut c).expect("unique");
    if native {
        def.source = ume_engine::chardef::Source::Native;
    }
    if let Some(anim) = def.anims.get_mut(&0) {
        for fr in &mut anim.frames {
            fr.clsn1 = vec![[-10.0, -70.0, 55.0, -20.0]];
            fr.clsn2 = vec![[-18.0, -80.0, 18.0, 0.0]];
        }
    }
    c
}

#[test]
fn perfect_guard_heals_awards_meter_and_emits_event() {
    let mut m = duel(
        strike_and_hurt_char("p1", true),
        strike_and_hurt_char("p2", true),
    );
    m.fighters[0].pos.x = -20.0;
    m.fighters[1].pos.x = 20.0;

    let mut hd = HitDefData::default();
    hd.attr_state = "S".to_string();
    hd.attr_kind = vec!["NA".to_string()];
    hd.hitflag = "MAF".to_string();
    hd.guardflag = "MA".to_string();
    hd.damage = 80.0;
    hd.guard_damage = 15.0;
    hd.guard_hit_time = 12;
    hd.guard_vel = -6.0;

    m.fighters[0].move_type = 'A';
    m.fighters[0].hitdef_active = true;
    m.fighters[0].hitdef = Some(hd);

    m.fighters[1].life = 800.0;
    m.fighters[1].power = 100.0;
    m.fighters[1].state_no = 130;
    m.fighters[1]
        .asserted_commands
        .push(("holdback".to_string(), 2));

    m.tick(&[0, ume_engine::input::k::R]);

    let mut saw_pg = false;
    for ev in &m.events {
        if let Event::PerfectGuard { healed, meter, .. } = ev {
            assert!(*healed >= 14.0, "expected >= 14 HP healed, got {healed}");
            assert!(*meter >= 119.0, "expected >= 119 meter reward, got {meter}");
            saw_pg = true;
        }
    }
    assert!(saw_pg, "Just-Defend block must emit Event::PerfectGuard");
    assert!(
        m.fighters[1].life >= 814.0,
        "Perfect Guard must heal defender (life={})",
        m.fighters[1].life
    );
    assert!(
        m.fighters[1].power >= 219.0,
        "Perfect Guard must grant meter reward (power={})",
        m.fighters[1].power
    );
}

fn block_hit_def() -> HitDefData {
    let mut hd = HitDefData::default();
    hd.attr_state = "S".to_string();
    hd.attr_kind = vec!["NA".to_string()];
    hd.hitflag = "MAF".to_string();
    hd.guardflag = "MA".to_string();
    hd.damage = 80.0;
    hd.guard_damage = 15.0;
    hd.guard_hit_time = 12;
    hd.guard_vel = -6.0;
    hd
}

fn guard_match() -> ume_engine::matchs::Match {
    let mut m = duel(
        strike_and_hurt_char("p1", true),
        strike_and_hurt_char("p2", true),
    );
    m.fighters[0].pos.x = -20.0;
    m.fighters[1].pos.x = 20.0;
    m.fighters[1].life = 800.0;
    m.fighters[1].power = 100.0;
    m.fighters[1].state_no = 130;
    m.fighters[1]
        .asserted_commands
        .push(("holdback".to_string(), 200));
    m
}

fn ready_to_guard(m: &mut ume_engine::matchs::Match) {
    let f = &mut m.fighters[1];
    f.state_no = 130;
    f.state_type = 'S';
    f.move_type = 'I';
    f.ctrl = true;
    f.hit_over_time = 0;
    f.hit_pause = 0;
    f.hit_shake = 0;
}

fn perfect_events(m: &ume_engine::matchs::Match) -> usize {
    m.events
        .iter()
        .filter(|ev| matches!(ev, Event::PerfectGuard { .. }))
        .count()
}

fn step_tick(m: &mut ume_engine::matchs::Match) {
    m.tick(&[0, ume_engine::input::k::R]);
}

#[test]
fn holding_guard_through_a_blockstring_only_just_defends_once() {
    let mut m = guard_match();
    step_tick(&mut m);
    let hd = block_hit_def();
    m.apply_hit(0, 1, &hd, (0.0, 0.0), None);
    assert_eq!(
        perfect_events(&m),
        1,
        "the timed first block is a Just Defend"
    );
    let healed_life = m.fighters[1].life;
    let rewarded_power = m.fighters[1].power;
    assert!(healed_life >= 814.0 && rewarded_power >= 219.0);

    m.events.clear();
    for _ in 0..3 {
        step_tick(&mut m);
    }
    ready_to_guard(&mut m);
    m.apply_hit(0, 1, &hd, (0.0, 0.0), None);
    assert_eq!(
        perfect_events(&m),
        0,
        "holding guard must not re-arm Just Defend without releasing"
    );
    assert!(
        m.fighters[1].life <= healed_life - 14.0,
        "the blocked follow-up must take chip damage (life {} -> {})",
        healed_life,
        m.fighters[1].life
    );
    assert!(
        m.fighters[1].power <= rewarded_power + 0.01,
        "the follow-up block must not pay the Just Defend meter reward"
    );
}

#[test]
fn releasing_guard_rearms_just_defend_after_the_lockout() {
    let mut m = guard_match();
    step_tick(&mut m);
    let hd = block_hit_def();
    m.apply_hit(0, 1, &hd, (0.0, 0.0), None);
    assert_eq!(perfect_events(&m), 1);
    m.events.clear();
    m.fighters[1].asserted_commands.clear();
    for _ in 0..14 {
        step_tick(&mut m);
    }
    m.fighters[1]
        .asserted_commands
        .push(("holdback".to_string(), 20));
    step_tick(&mut m);
    ready_to_guard(&mut m);
    m.apply_hit(0, 1, &hd, (0.0, 0.0), None);
    assert_eq!(
        perfect_events(&m),
        1,
        "a fresh timed guard after the lockout is a Just Defend again"
    );
}
