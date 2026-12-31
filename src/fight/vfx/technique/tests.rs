use super::*;
use ume_engine::chardef::{FormInfo, MoveInfo, Sprite};
use ume_engine::common::{common_def, flat_stage};

const CAST: i32 = 3000;

fn drawn(id: &str) -> CharDef {
    let mut def = CharDef::empty(id);
    def.sprites.insert(
        (0, 0),
        Sprite {
            image: None,
            width: 40.0,
            height: 90.0,
            axis_x: 20.0,
            axis_y: 90.0,
            scale: 1.0,
        },
    );
    def.anims = ume_formats::air::parse_air("[Begin Action 0]\n0,0,0,0,5\n");
    def
}

fn caster(id: &str) -> CharDef {
    let mut def = drawn(id);
    def.movelist.push(MoveInfo {
        name: "Kamehameha".into(),
        input: String::new(),
        command: String::new(),
        cost: 1000.0,
        drain: false,
        forms: 0,
        state: CAST,
        description: String::new(),
    });
    def.forms.push(FormInfo {
        name: "Super Saiyan".into(),
        cost: 0.0,
        attack: 1.0,
        defense: 1.0,
        target: None,
        target_form: 0,
        look: None,
    });
    def
}

fn bout(hero: CharDef, players: usize) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(Arc::new(hero), 0, 0, 1);
    for i in 1..players {
        m.add_player(Arc::new(drawn("rival")), i % 2, 0, i as i32 + 1);
    }
    m.round_state = 2;
    m
}

fn house(m: &Match) -> Theater {
    let mut theater = Theater {
        open: true,
        ..Default::default()
    };
    theater.tick(m);
    theater
}

fn casts(m: &mut Match, theater: &mut Theater) -> bool {
    m.fighters[0].state_no = CAST;
    theater.tick(m);
    let plays = theater.playing.take().is_some();
    m.fighters[0].state_no = 0;
    theater.tick(m);
    plays
}

#[test]
fn a_technique_plays_its_scene_once_a_round() {
    let mut m = bout(caster("hero"), 2);
    let mut theater = house(&m);
    assert!(casts(&mut m, &mut theater));
    assert!(
        !casts(&mut m, &mut theater),
        "a second cast would stop the fight again"
    );
    theater.clear();
    theater.tick(&m);
    assert!(casts(&mut m, &mut theater), "a new round plays it again");
}

#[test]
fn no_scene_stops_a_crowd_a_closed_theater_or_a_fighter_without_drawings() {
    let mut crowd = bout(caster("hero"), 3);
    let mut theater = house(&crowd);
    assert!(!casts(&mut crowd, &mut theater));

    let mut m = bout(caster("hero"), 2);
    let mut theater = house(&m);
    theater.open = false;
    assert!(!casts(&mut m, &mut theater));

    let mut sculpted = caster("model");
    sculpted.sprites.clear();
    let mut m = bout(sculpted, 2);
    let mut theater = house(&m);
    assert!(!casts(&mut m, &mut theater));
}

#[test]
fn being_hit_into_a_state_with_the_same_number_is_no_cast() {
    let mut m = bout(caster("hero"), 2);
    let mut theater = house(&m);
    m.fighters[0].move_type = 'H';
    assert!(!casts(&mut m, &mut theater));
}

#[test]
fn a_transformation_waits_for_the_new_body_and_keeps_the_old_one() {
    let mut m = bout(caster("hero"), 2);
    let mut theater = house(&m);
    m.fighters[0].form = 1;
    theater.tick(&m);
    assert!(!theater.playing());
    for _ in 0..SETTLING {
        theater.tick(&m);
    }
    assert!(theater
        .playing
        .as_ref()
        .is_some_and(|playing| playing.before.is_some() && playing.name == "SUPER SAIYAN"));
}

#[test]
fn a_scene_ends_alone_and_can_only_be_skipped_after_its_opening() {
    let mut m = bout(caster("hero"), 2);
    let mut theater = house(&m);
    m.fighters[0].state_no = CAST;
    theater.tick(&m);
    let mut sfx = vec![];
    theater.skip();
    assert!(
        theater.playing(),
        "the button that fired the move must not close its scene"
    );
    let mut frames = 0;
    while theater.playing() && frames < 600 {
        theater.update(1.0 / 60.0, &mut sfx);
        frames += 1;
    }
    assert!((90..200).contains(&frames), "{frames} frames");
    assert_eq!(
        sfx.len(),
        stage::cues(Technique::Wave).len(),
        "each cue sounds once"
    );
}
