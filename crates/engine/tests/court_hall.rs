use crate::court_form::{court, crowd_in, fell, hall, standing, tick, GUARDS, HEAVY};
use crate::storm_form::{kfm, HERO};
use ume_engine::ai::Ai;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::InputSource;
use ume_engine::matchs::{
    Match, OrdealEvent, Rite, CHANDELIER_FALL, CHANDELIER_REST, CHANDELIER_STEP,
};

#[test]
fn a_struck_rope_drops_the_chandelier_on_the_guards_alone() {
    let mut m = hall();
    let guards = crowd_in(&mut m);
    let x = court(&m).chandeliers()[1].x;
    m.fighters[HERO].pos.x = x;
    m.fighters[HERO].move_type = 'A';
    for (n, &i) in guards.iter().enumerate() {
        m.fighters[i].pos.x = if n == 0 {
            x + CHANDELIER_STEP
        } else {
            x + 30.0 * n as f32
        };
    }
    let life = m.fighters[HERO].life;
    let mut events = tick(&mut m);
    m.fighters[HERO].move_type = 'I';
    for _ in 0..CHANDELIER_FALL {
        for (n, &i) in guards.iter().enumerate() {
            m.fighters[i].pos.x = if n == 0 {
                x + CHANDELIER_STEP
            } else {
                x + 30.0 * n as f32
            };
        }
        events.extend(tick(&mut m));
    }
    assert!(
        events.contains(&OrdealEvent::Loosened { x })
            && events.contains(&OrdealEvent::Crashed { x })
    );
    assert!(m.fighters[guards[0]].alive);
    assert!(guards[1..].iter().all(|&i| !m.fighters[i].alive));
    assert!(m.fighters[HERO].life >= life && m.fighters[HERO].move_type != 'H');
    let hung = court(&m).chandeliers()[1];
    assert!(
        hung.falling == 0 && hung.rest > CHANDELIER_REST - 5,
        "{hung:?}"
    );
}

#[test]
fn a_decree_from_the_throne_hurts_both_sides_and_throws_only_the_guards() {
    let mut m = hall();
    let guards = crowd_in(&mut m);
    let mut events = vec![];
    for _ in 0..1200 {
        for &i in &guards {
            m.fighters[i].pos.x = m.fighters[HERO].pos.x + 12.0;
            m.fighters[i].life = m.fighters[i].life_max;
        }
        events = tick(&mut m);
        assert_ne!(
            m.fighters[HERO].move_type, 'H',
            "nothing here stuns the player"
        );
        if events
            .iter()
            .any(|e| matches!(e, OrdealEvent::Struck { .. }))
        {
            break;
        }
    }
    assert!(events.iter().any(
        |e| matches!(e, OrdealEvent::Struck { fighter, .. } if *fighter == m.fighters[HERO].id)
    ));
    assert!(guards.iter().any(|&i| m.fighters[i].move_type == 'H'));
}

#[test]
fn only_two_guards_attack_at_a_time_and_the_heavy_one_closes_a_late_wave() {
    let mut m = hall();
    let mut cpus: Vec<Ai> = (0..GUARDS + 2)
        .map(|seed| Ai::new(4, seed as u32 + 1))
        .collect();
    let mut heavy = false;
    let mut most = 0;
    for _ in 0..2400 {
        let mut bits = [0; GUARDS + 2];
        for (i, cpu) in cpus.iter_mut().enumerate().skip(1) {
            bits[i] = cpu.poll(&m, i);
        }
        m.tick(&bits);
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        assert_ne!(m.fighters[HERO].move_type, 'H');
        most = most.max(
            standing(&m)
                .iter()
                .filter(|&&i| !court(&m).waits(m.fighters[i].id))
                .count(),
        );
        heavy |= court(&m).fields(m.fighters[HEAVY].id);
        if m.game_time % 90 == 0 {
            if let Some(&i) = standing(&m).first() {
                fell(&mut m, i);
            }
        }
        if m.round_state != 2 {
            break;
        }
    }
    assert_eq!(most, 2);
    assert!(heavy);
}

#[test]
fn a_cpu_ally_fights_the_horde_to_the_end() {
    let mut m = hall();
    let mut cpus: Vec<Ai> = (0..GUARDS + 2)
        .map(|seed| Ai::new(5, seed as u32 + 3))
        .collect();
    let mut ticks = 0;
    while m.round_state == 2 && ticks < 12_000 {
        let mut bits = [0; GUARDS + 2];
        for (i, cpu) in cpus.iter_mut().enumerate() {
            bits[i] = cpu.poll(&m, i);
        }
        m.tick(&bits);
        ticks += 1;
    }
    println!(
        "{ticks} ticks, {} guards left, hero {}",
        court(&m).left(),
        m.fighters[HERO].life
    );
    assert!(court(&m).fallen >= 5, "only {} fell", court(&m).fallen);
}

#[test]
fn without_guards_the_audience_never_starts() {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(kfm(), 0, 0, 1);
    m.add_player(kfm(), 1, 0, 2);
    m.start_round();
    assert!(!m.enable_ordeal(Rite::Court));
    assert!(m.ordeal.is_none() && !m.power_arena);
}
