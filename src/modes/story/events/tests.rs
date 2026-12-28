use super::*;
use crate::story::objects_textures::is_bundled;
use crate::story::STAGES;
use ume_engine::ai::Ai;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::stage_objects::{Course, Danger};
use ume_native::{compile_native, NativeChar};

struct Street {
    m: Match,
    pilots: Vec<Pilot>,
    events: StreetEvents,
    sounds: Vec<&'static str>,
}

fn fighter() -> Arc<CharDef> {
    let nc: NativeChar =
        serde_json::from_str(include_str!("../../../../assets/chars/kaito.json")).unwrap();
    Arc::new(compile_native(&nc, 1, false))
}

fn street(roads: [Option<Kind>; 2], gated: bool, boss: bool) -> Street {
    let def = fighter();
    let mut m = Match::new(common_def(), None, flat_stage());
    for side in [0, 1, 1] {
        m.add_player(def.clone(), side, 0, 1);
    }
    m.lanes.active = true;
    m.lanes.near = 20.0;
    m.team_simul = true;
    m.round_state = 2;
    m.fighters[1].life_max = 100.0;
    m.fighters[2].life_max = 100.0;
    let pilots = vec![
        Pilot::Human(0),
        Pilot::Cpu(Ai::new(1, 1)),
        Pilot::Cpu(Ai::new(1, 2)),
    ];
    let guest = Some(Guest {
        def,
        name: "Guest".into(),
    });
    let setup = Setup {
        seed: 3,
        stage: 0,
        wave: 1,
        roads,
        boss,
        arena: "brazil",
        level: 2,
        guest,
        gated,
    };
    Street {
        m,
        pilots,
        events: StreetEvents::new(setup),
        sounds: Vec::new(),
    }
}

impl Street {
    fn run(&mut self, ticks: i32) {
        for _ in 0..ticks {
            let seen = self.m.objects.events.clone();
            seen.iter().for_each(|e| self.events.saw(e));
            self.events
                .step(&mut self.m, &mut self.pilots, &mut self.sounds);
        }
    }

    fn side(&self, side: usize) -> usize {
        self.m.roots().filter(|f| f.side == side && f.alive).count()
    }
}

#[test]
fn every_arena_has_its_own_things_with_art_and_a_harm_the_hero_survives() {
    let cat = catalog::bundled();
    let mut used = Vec::new();
    for stage in &STAGES {
        let (rolling, falling) = (
            cat.rolling(stage.arena).unwrap(),
            cat.falling(stage.arena).unwrap(),
        );
        assert!(cat.arenas.contains_key(stage.arena), "{}", stage.arena);
        used.extend([rolling, falling]);
        assert!(cat.thing(rolling).unwrap().speed > 3.0);
    }
    assert!((1..used.len()).all(|i| !used[..i].contains(&used[i])));
    for thing in cat.things.values() {
        assert!(is_bundled(&thing.sprite), "{}", thing.sprite);
        assert!((0.0..0.2).contains(&thing.harm));
        assert!(thing.harm > 0.0 || thing.gentle || thing.launch == [0.0, 0.0]);
    }
}

#[test]
fn the_half_of_the_street_where_the_hero_leaves_chooses_the_road() {
    for (lane, chosen) in [(-20.0, Kind::Traffic), (18.0, Kind::Drums)] {
        let mut s = street([Some(Kind::Traffic), Some(Kind::Drums)], true, false);
        s.m.lanes.gate = true;
        s.m.fighters[0].lane = lane;
        s.run(3);
        assert!(s.events.waits_at_the_fork() && s.events.now.is_none());
        s.m.lanes.gate = false;
        s.run(2);
        assert_eq!(s.events.now, Some(chosen));
    }
}

#[test]
fn traffic_aims_at_the_hero_and_leaves_room_to_step_aside() {
    let mut s = street([Some(Kind::Traffic), None], false, false);
    s.m.fighters[0].lane = 20.0;
    s.run(80);
    let danger =
        s.m.objects
            .dangers
            .first()
            .expect("a car is coming")
            .clone();
    assert!(matches!(danger.course, Course::Rolls { .. }) && danger.warn > 0);
    assert!((danger.lane - 20.0).abs() < 10.0);
    assert!(
        danger.lane - danger.depth > s.m.lanes.far + 14.0,
        "the far side stays safe"
    );
}

#[test]
fn an_ambush_and_backup_bring_more_foes_once() {
    for (kind, ticks) in [(Kind::Ambush, 90), (Kind::Reinforce, 430)] {
        let mut s = street([Some(kind), None], false, false);
        s.run(ticks);
        assert_eq!(s.side(1), 4, "{kind:?}");
        assert_eq!(s.pilots.len(), s.m.root_indices().len());
        s.run(900);
        assert_eq!(s.side(1), 4);
    }
}

#[test]
fn the_freed_captive_fights_for_the_hero_only_in_that_wave() {
    let mut s = street([Some(Kind::Captive), None], false, false);
    s.run(5);
    assert_eq!(s.side(0), 1);
    let cage = s.m.objects.breakables.len() - 1;
    s.m.objects.events.push(ObjectEvent::Broken { index: cage });
    s.run(3);
    assert_eq!(s.side(0), 2);
    s.pilots.swap(0, 3);
    s.events.dismiss(&mut s.m, &mut s.pilots);
    assert_eq!(s.side(0), 1);
    assert!(matches!(s.pilots[0], Pilot::Human(0)));
}

#[test]
fn the_fight_is_lost_when_the_hero_falls_even_with_an_ally_standing() {
    let mut s = street([Some(Kind::Captive), None], false, false);
    s.run(5);
    let cage = s.m.objects.breakables.len() - 1;
    s.m.objects.events.push(ObjectEvent::Broken { index: cage });
    s.run(3);
    s.m.fighters[0].life = 0.0;
    s.run(1);
    assert!(s
        .m
        .fighters
        .iter()
        .filter(|f| f.side == 0)
        .all(|f| f.life <= 0.0));
}

#[test]
fn a_beaten_rival_runs_and_leaves_food() {
    let mut s = street([Some(Kind::Rival), None], false, false);
    s.run(120);
    assert_eq!(s.side(1), 3);
    let rival = s.m.fighters.last_mut().unwrap();
    rival.life = rival.life_max * 0.4;
    s.run(2);
    assert_eq!(s.side(1), 2);
    assert_eq!(s.m.objects.pickups.len(), 1);
}

#[test]
fn the_arena_answers_when_the_boss_is_half_beaten() {
    let mut s = street([None, None], true, true);
    s.m.fighters[1].life = 80.0;
    s.m.fighters[2].life = 80.0;
    s.run(300);
    assert!(s.m.objects.dangers.is_empty());
    s.m.fighters[1].life = 40.0;
    s.run(90);
    assert!(!s.m.objects.dangers.is_empty());
}

#[test]
fn everything_stops_when_the_wave_is_over() {
    let mut s = street([Some(Kind::Bomb), None], false, false);
    s.run(4);
    s.m.objects.dark = 0.9;
    s.m.objects
        .threaten(Danger::new(0, Course::Falls, 0.0, 0.0, 30));
    s.m.round_state = 3;
    s.run(80);
    assert!(s.m.objects.dangers.is_empty() && s.m.objects.dark < 0.02);
    assert!(s
        .m
        .objects
        .breakables
        .iter()
        .all(|b| b.fuse == 0 && b.blast_radius == 0.0));
}
