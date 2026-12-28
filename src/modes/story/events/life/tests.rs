use super::super::catalog;
use super::trouble::TROUBLES;
use super::*;
use crate::story::objects_textures::is_bundled;
use crate::story::STAGES;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::stage_objects::{Course, ObjectEvent};
use ume_native::{compile_native, NativeChar};

struct Block {
    m: Match,
    life: StreetLife,
    sounds: Vec<&'static str>,
}

fn block(arena: &'static str, trouble: Trouble) -> Block {
    let nc: NativeChar =
        serde_json::from_str(include_str!("../../../../../assets/chars/kaito.json")).unwrap();
    let def: Arc<CharDef> = Arc::new(compile_native(&nc, 1, false));
    let mut m = Match::new(common_def(), None, flat_stage());
    for side in [0, 1] {
        m.add_player(def.clone(), side, 0, 1);
    }
    m.lanes.active = true;
    (m.lanes.far, m.lanes.near) = (-26.0, 20.0);
    m.round_state = 2;
    Block {
        m,
        life: StreetLife::new(3, 0, 0, arena, false).only(trouble),
        sounds: Vec::new(),
    }
}

impl Block {
    fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.m.objects.events.clear();
            self.m.tick(&[0, 0]);
            self.life.step(&mut self.m, &mut self.sounds, false);
        }
    }

    fn seen(&self, name: &str) -> usize {
        let kind = catalog().index(name);
        let dangers = self.m.objects.dangers.iter();
        dangers.filter(|d| Some(d.kind) == kind).count()
    }

    fn event(&mut self, event: ObjectEvent) {
        self.m.objects.events.clear();
        self.m.objects.events.push(event);
        self.life.step(&mut self.m, &mut self.sounds, false);
    }
}

#[test]
fn every_arena_has_its_own_troubles_and_all_of_their_cast_has_art() {
    let cat = catalog();
    let mut anywhere = Vec::new();
    for stage in &STAGES {
        let home = &cat.arenas[stage.arena];
        let known: Vec<Trouble> = home
            .life
            .iter()
            .filter_map(|k| Trouble::from_key(k))
            .collect();
        assert_eq!(known.len(), home.life.len(), "{}", stage.arena);
        assert!(known.len() >= 6 && known.iter().any(|t| t.suits_a_boss()));
        assert!(known.contains(&Trouble::Vendor) != home.vendor.is_empty());
        assert!(known.contains(&Trouble::Birds) != home.bird.is_empty());
        anywhere.extend(known);
    }
    assert!(TROUBLES.iter().all(|t| anywhere.contains(t)));
    for trouble in TROUBLES {
        let staged = cat.life.contains_key(trouble.key());
        assert_ne!(staged, trouble.suits_a_boss(), "{}", trouble.key());
    }
    for thing in cat.things.values() {
        assert!(is_bundled(&thing.sprite), "{}", thing.sprite);
        assert!(thing.sound.is_empty() || words::sound(&thing.sound).is_some());
    }
}

#[test]
fn neighbouring_waves_deal_different_troubles_and_a_seed_repeats_itself() {
    let pool = &catalog().arenas["brazil"].life;
    for seed in 0..200 {
        let first = hand(seed, 0, 0, pool);
        assert_eq!(first, hand(seed, 0, 0, pool));
        let second = hand(seed, 0, 1, pool);
        assert!(first[..2].iter().all(|t| !second[..2].contains(t)));
    }
    let openings: std::collections::HashSet<_> =
        (0..200).map(|seed| hand(seed, 0, 0, pool)[0]).collect();
    assert!(openings.len() >= 6);
    assert!(hand(1, 0, 3, &[]).is_empty());
}

#[test]
fn a_boss_only_meets_weather_and_a_busy_road_gets_no_second_convoy() {
    let boss = StreetLife::new(3, 0, 4, "brazil", true);
    assert!(!boss.deck.is_empty() && boss.deck.iter().all(|t| t.suits_a_boss()));
    let mut life = StreetLife::new(3, 0, 0, "brazil", false).only(Trouble::Bikers);
    assert_eq!(life.draw(true), None);
    assert_eq!(life.draw(false), Some(Trouble::Bikers));
}

#[test]
fn the_vendor_stops_serves_and_loses_the_cart_only_after_two_blows() {
    let mut b = block("brazil", Trouble::Vendor);
    let mut served = false;
    for _ in 0..600 {
        b.run(1);
        served |= !b.m.objects.pickups.is_empty();
    }
    assert!(served && b.sounds.contains(&"bell"));
    let mut b = block("brazil", Trouble::Vendor);
    b.run(140);
    let kind = catalog().index("popcorn_cart").unwrap();
    let strike = |downed| ObjectEvent::DangerStruck {
        kind,
        fighter: 0,
        x: 0.0,
        lane: 0.0,
        downed,
    };
    b.event(strike(false));
    assert!(b.m.objects.pickups.is_empty());
    b.event(strike(true));
    assert_eq!(b.m.objects.pickups.len(), 3);
}

#[test]
fn the_patrol_car_follows_the_thief_down_the_same_lane() {
    let mut b = block("brazil", Trouble::Chase);
    b.run(60);
    let lane_of = |name: &str| {
        let kind = catalog().index(name);
        let mut dangers = b.m.objects.dangers.iter();
        dangers
            .find(|d| Some(d.kind) == kind)
            .map(|d| (d.lane, d.warn))
    };
    let (thief, patrol) = (lane_of("thief").unwrap(), lane_of("patrol").unwrap());
    assert_eq!(thief.0, patrol.0);
    assert!(patrol.1 > thief.1);
}

#[test]
fn a_stray_takes_the_food_it_meets_and_a_monkey_gives_it_back() {
    let mut b = block("bamboo", Trouble::Monkey);
    b.run(41);
    let lane = b.m.objects.dangers[0].lane;
    let x = b.m.stage.start_x;
    crate::story::objects::drop_food(&mut b.m, "pizza", x, lane);
    let food = b.m.objects.pickups[0].spec;
    b.m.fighters[0].lane = 20.0;
    b.m.fighters[0].pos.x = x - 200.0;
    b.run(200);
    assert!(b.m.objects.pickups.is_empty() && b.life.pocket == Some(food));
    let kind = catalog().index("monkey").unwrap();
    b.event(ObjectEvent::DangerStruck {
        kind,
        fighter: 0,
        x,
        lane,
        downed: true,
    });
    assert!(b.m.objects.pickups.iter().any(|p| p.spec == food));
}

#[test]
fn droppings_bring_the_hero_luck_and_disgust_the_foe() {
    let mut b = block("brazil", Trouble::Birds);
    b.run(41);
    b.m.fighters[0].power = 0.0;
    let kind = catalog().index("dropping").unwrap();
    let foe_life = b.m.fighters[1].life;
    for side in [0, 1] {
        let fighter = b.m.fighters[side].id;
        b.event(ObjectEvent::DangerHit {
            kind,
            fighter,
            x: 0.0,
            lane: 0.0,
        });
    }
    assert!(b.m.fighters[0].power > 0.0);
    assert!(b.m.fighters[1].life < foe_life && b.m.fighters[1].hit_shake > 0);
}

#[test]
fn rain_leaves_puddles_that_dry_when_the_wave_ends() {
    let mut b = block("brazil", Trouble::Rain);
    b.run(60);
    assert_eq!(b.m.objects.zones.iter().filter(|z| wets(z)).count(), 4);
    b.life.calm(&mut b.m);
    assert!(b.m.objects.zones.is_empty());
}

#[test]
fn heat_dries_energy_and_leaves_a_drink_and_wind_spares_whoever_crouches() {
    let mut b = block("brazil", Trouble::Heat);
    b.m.fighters[0].power = 500.0;
    b.run(200);
    assert!(b.m.fighters[0].power < 500.0);
    assert!(!b.m.objects.pickups.is_empty());
    let mut b = block("dojo", Trouble::Wind);
    b.run(60);
    b.m.fighters[1].state_type = 'C';
    let before: Vec<f32> = b.m.fighters.iter().map(|f| f.pos.x).collect();
    for _ in 0..60 {
        b.life.sky.step(&mut b.m, &mut b.sounds);
    }
    assert!((b.m.fighters[0].pos.x - before[0]).abs() > 5.0);
    assert_eq!(b.m.fighters[1].pos.x, before[1]);
}

#[test]
fn a_quake_is_announced_before_it_shakes() {
    let mut b = block("volcano", Trouble::Quake);
    let life = b.m.fighters[1].life;
    b.run(41 + 100);
    assert!(b
        .life
        .speech
        .lines
        .iter()
        .any(|line| line.text == words::jump()));
    assert_eq!(b.m.fighters[1].life, life);
    b.run(40);
    assert!(b.m.fighters[1].life < life);
}

#[test]
fn the_neighbour_warns_shares_once_and_is_never_a_target() {
    let mut b = block("brazil", Trouble::Bikers);
    b.run(1);
    assert_eq!(b.seen("neighbour"), 1);
    assert_eq!(
        b.life.speech.lines[0].text,
        words::forecast(Trouble::Bikers)
    );
    let friend = b.m.objects.dangers[0].clone();
    assert!(friend.gentle && friend.grit == 0 && friend.lane < b.m.lanes.far);
    assert!(matches!(friend.course, Course::Rolls { .. }) && friend.hold > 1_000_000);
    let hero = &mut b.m.fighters[0];
    (hero.pos.x, hero.pos.y, hero.lane) = (friend.x - 60.0, 0.0, -20.0);
    hero.life = hero.life_max * 0.3;
    let hurt = b.m.fighters[0].life;
    b.run(120);
    assert!(b.m.fighters[0].life > hurt, "the coffee heals");
    let healed = b.m.fighters[0].life_max * 0.3;
    b.m.fighters[0].life = healed;
    b.run(120);
    assert!(b.m.objects.pickups.is_empty(), "he shares once");
}
