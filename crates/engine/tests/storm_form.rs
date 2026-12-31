use std::sync::{Arc, OnceLock};
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::input::k;
use ume_engine::loader::load_mugen_char;
use ume_engine::matchs::{
    Event, Match, OrdealEvent, PerilKind, Rite, ARENA_HALF_WIDTH, ARENA_MAP_SCALE, STORM_HITS,
};
use ume_formats::vfs::{add_zip, find_char_defs, Vfs};

pub(crate) const HERO: usize = 0;
pub(crate) const VILLAIN: usize = 1;

pub(crate) fn kfm() -> Arc<CharDef> {
    static KFM: OnceLock<Arc<CharDef>> = OnceLock::new();
    KFM.get_or_init(|| {
        let mut files = Vfs::new();
        add_zip(
            &mut files,
            include_bytes!("../../../assets/mugen/elecbyte.zip"),
            "",
        )
        .unwrap();
        let def = find_char_defs(&files).into_iter().next().unwrap();
        Arc::new(load_mugen_char(&files, &def, 1, false).unwrap())
    })
    .clone()
}

pub(crate) fn duel() -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(kfm(), 0, 0, 1);
    m.add_player(kfm(), 1, 0, 2);
    m
}

pub(crate) fn storm_match() -> Match {
    ordeal_match(Rite::Tempest)
}

pub(crate) fn ordeal_match(rite: Rite) -> Match {
    let mut m = duel();
    m.final_boss = true;
    m.start_round();
    assert!(m.enable_ordeal(rite));
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

pub(crate) fn run(m: &mut Match, ticks: i32) -> Vec<OrdealEvent> {
    let mut seen = vec![];
    for _ in 0..ticks {
        m.tick(&[0, 0]);
        seen.extend(storm_events(m));
    }
    seen
}

pub(crate) fn storm_events(m: &mut Match) -> Vec<OrdealEvent> {
    m.events
        .drain(..)
        .filter_map(|e| {
            if let Event::Ordeal(e) = e {
                Some(e)
            } else {
                None
            }
        })
        .collect()
}

pub(crate) fn strike(m: &mut Match, attr: &str, shot: bool) -> f32 {
    let hit = HitDefData {
        damage: 100.0,
        hitflag: "MAFD".into(),
        attr_state: "S".into(),
        attr_kind: vec![attr.into()],
        ground_hit_time: 12,
        p1stateno: -1,
        p2stateno: -1,
        kill: true,
        ..Default::default()
    };
    let before = m.fighters[VILLAIN].life;
    m.apply_hit(HERO, VILLAIN, &hit, (0.0, -50.0), shot.then_some((1, 1.0)));
    before - m.fighters[VILLAIN].life
}

fn gap(m: &Match) -> f32 {
    (m.fighters[HERO].pos.x - m.fighters[VILLAIN].pos.x).abs()
}

#[test]
fn only_plain_strikes_and_throws_hurt_the_storm_form() {
    for (attr, shot) in [
        ("SA", false),
        ("ST", false),
        ("HA", false),
        ("HP", false),
        ("SP", true),
        ("NP", true),
        ("NA", true),
    ] {
        let mut m = storm_match();
        assert_eq!(
            strike(&mut m, attr, shot),
            0.0,
            "{attr}, projectile: {shot}"
        );
        assert_ne!(
            m.fighters[VILLAIN].move_type, 'H',
            "{attr} must not even stagger"
        );
        assert_eq!(m.ordeal.as_ref().unwrap().taken, 0);
        assert!(storm_events(&mut m)
            .iter()
            .any(|e| matches!(e, OrdealEvent::Immune { .. })));
    }
    for attr in ["NA", "NT"] {
        let mut m = storm_match();
        assert!(strike(&mut m, attr, false) > 0.0, "{attr}");
        assert_eq!(m.fighters[VILLAIN].move_type, 'H');
        assert_eq!(m.ordeal.as_ref().unwrap().taken, 1);
    }
}

#[test]
fn a_skill_cannot_drain_the_life_behind_the_immunity_and_the_form_does_not_heal() {
    let mut m = storm_match();
    let full = m.fighters[VILLAIN].life;
    m.fighters[VILLAIN].life -= 300.0;
    run(&mut m, 1);
    assert_eq!(m.fighters[VILLAIN].life, full);
    strike(&mut m, "NA", false);
    run(&mut m, 60);
    let hurt = m.fighters[VILLAIN].life;
    m.fighters[VILLAIN].life = full;
    run(&mut m, 1);
    assert_eq!(m.fighters[VILLAIN].life, hurt);
}

#[test]
fn a_weak_strike_still_takes_a_fifth_of_a_life_bar() {
    let mut m = storm_match();
    m.fighters[VILLAIN].life_max = 50_000.0;
    m.fighters[VILLAIN].life = 50_000.0;
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    strike(&mut m, "NA", false);
    run(&mut m, 1);
    assert_eq!(m.fighters[VILLAIN].life, 48_000.0);
}

#[test]
fn the_fifth_strike_ends_the_opening_with_a_globe_that_throws_everyone_away() {
    let mut m = storm_match();
    m.fighters[HERO].pos.x = m.fighters[VILLAIN].pos.x - 40.0;
    for _ in 0..STORM_HITS {
        assert!(strike(&mut m, "NA", false) > 0.0);
    }
    assert_eq!(
        strike(&mut m, "NA", false),
        0.0,
        "a sixth strike never lands"
    );
    let events = run(&mut m, 14);
    assert!(events
        .iter()
        .any(|e| matches!(e, OrdealEvent::Globe { .. })));
    let villain = &m.fighters[VILLAIN];
    assert!(villain.ctrl && villain.move_type != 'H' && villain.unhittable > 0);
    assert_eq!(
        m.ordeal.as_ref().unwrap().taken,
        0,
        "the next opening starts from zero"
    );
    assert_eq!(m.fighters[HERO].move_type, 'H');
    run(&mut m, 40);
    assert!(gap(&m) > 200.0, "the hero is only {} px away", gap(&m));
}

#[test]
fn four_strikes_do_not_wake_the_globe() {
    let mut m = storm_match();
    for _ in 1..STORM_HITS {
        strike(&mut m, "NA", false);
    }
    assert!(!run(&mut m, 60)
        .iter()
        .any(|e| matches!(e, OrdealEvent::Globe { .. })));
}

#[test]
fn a_new_round_forgets_the_strikes_of_the_last_one() {
    let mut m = storm_match();
    strike(&mut m, "NA", false);
    m.start_round();
    assert_eq!(m.ordeal.as_ref().unwrap().taken, 0);
    m.tick(&[0, 0]);
    assert_eq!(m.fighters[VILLAIN].life, m.fighters[VILLAIN].life_max);
}

fn meet(kind: PerilKind, act: impl Fn(&Match) -> u32) -> bool {
    let mut m = storm_match();
    let mut struck = false;
    for _ in 0..3000 {
        let mine = m
            .ordeal
            .as_ref()
            .unwrap()
            .live_perils()
            .any(|p| p.kind == kind);
        if !mine {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
        }
        let bits = if mine { act(&m) } else { 0 };
        m.tick(&[bits, 0]);
        for e in storm_events(&mut m) {
            struck |= matches!(e, OrdealEvent::Struck { kind: hit, .. } if hit == kind);
            if matches!(e, OrdealEvent::Warned { kind: next, .. } if next != kind) && struck {
                return true;
            }
        }
    }
    struck
}

fn incoming(m: &Match, reach: f32) -> bool {
    let x = m.fighters[HERO].pos.x;
    m.ordeal
        .as_ref()
        .unwrap()
        .live_perils()
        .any(|p| p.loose() && (0.0..reach).contains(&p.ahead_of(x)))
}

#[test]
fn each_peril_strikes_whoever_stands_still_and_spares_the_right_move() {
    for kind in [PerilKind::Ray, PerilKind::Blade, PerilKind::Bolt] {
        assert!(
            meet(kind, |_| 0),
            "{kind:?} must strike a fighter who stands still"
        );
    }
    assert!(
        !meet(PerilKind::Ray, |m| if incoming(m, 95.0) { k::U } else { 0 }),
        "jumping clears the ray"
    );
    assert!(
        !meet(PerilKind::Blade, |_| k::D),
        "ducking clears the blade"
    );
    assert!(!meet(PerilKind::Bolt, |_| k::L), "running clears the bolts");
}

#[test]
fn the_wrong_move_does_not_save_the_fighter() {
    assert!(meet(PerilKind::Ray, |_| k::D), "ducking under the ray");
    assert!(
        meet(PerilKind::Blade, |m| if incoming(m, 95.0) {
            k::U
        } else {
            0
        }),
        "jumping into the blade"
    );
}

#[test]
fn perils_hurt_but_never_finish_the_hero_and_leave_the_villain_alone() {
    let mut m = storm_match();
    let full = m.fighters[VILLAIN].life;
    let events = run(&mut m, 12_000);
    assert!(
        events
            .iter()
            .filter(|e| matches!(e, OrdealEvent::Struck { .. }))
            .count()
            > 12
    );
    assert!(m.fighters[HERO].alive && m.fighters[HERO].life >= 1.0);
    assert_eq!(m.fighters[VILLAIN].life, full);
}

#[test]
fn the_map_is_as_wide_as_the_power_arena_and_nobody_falls_off() {
    let mut m = storm_match();
    assert_eq!(m.arena_half, ARENA_HALF_WIDTH * ARENA_MAP_SCALE as f32);
    assert!(m.arena_layout().platforms.is_empty() && m.elixir.is_none());
    for (i, x) in [(HERO, -9000.0), (VILLAIN, 9000.0)] {
        m.fighters[i].pos.x = x;
        run(&mut m, 5);
        assert!(m.fighters[i].pos.x.abs() < m.arena_half && m.fighters[i].alive);
    }
}

#[test]
fn the_same_inputs_bring_the_same_storm() {
    let play = || {
        let mut m = storm_match();
        let mut trace = vec![];
        for tick in 0..2400u32 {
            m.tick(&[if tick % 90 < 30 { k::R } else { 0 }, 0]);
            trace.extend(storm_events(&mut m));
        }
        (m.checksum(), trace)
    };
    assert_eq!(play(), play());
}
