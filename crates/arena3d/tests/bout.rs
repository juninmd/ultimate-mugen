use ume_arena3d::bout::{ENTRANCE, ROUNDS};
use ume_arena3d::*;

const FRAME: f32 = 1.0 / 60.0;

fn run(bout: &mut Bout, seconds: f32) {
    for _ in 0..(seconds / FRAME) as usize {
        bout.advance(FRAME, Intent::default());
    }
}

#[test]
fn a_player_who_never_acts_loses_the_match_in_two_rounds() {
    let mut bout = Bout::versus(Level::Hard, 5);
    for _ in 0..60 * 400 {
        bout.advance(FRAME, Intent::default());
        if bout.champion.is_some() {
            break;
        }
    }
    assert_eq!(bout.champion, Some(1));
    assert_eq!(bout.round, ROUNDS);
    assert_eq!(bout.calls.iter().filter(|c| matches!(c, Call::Round(_))).count(), 2);
}

#[test]
fn nobody_can_be_hurt_before_the_fight_call() {
    let mut bout = Bout::versus(Level::Hard, 5);
    run(&mut bout, ENTRANCE * 2.0 - 0.1);
    assert_eq!(bout.world.ring.phase, Phase::Ready);
    assert!(bout.world.fighters.iter().all(|f| f.hp == 1000.0 && f.state == State::Idle));
    bout.skip_entrance();
    run(&mut bout, 0.1);
    assert_eq!(bout.world.ring.phase, Phase::Fight);
    assert_eq!(bout.calls, [Call::Round(1), Call::Fight]);
}

#[test]
fn a_press_shorter_than_a_tick_still_reaches_the_fight() {
    let mut bout = Bout::versus(Level::Training, 1);
    bout.skip_entrance();
    run(&mut bout, 0.1);
    bout.advance(0.0, Intent { light: true, ..Intent::default() });
    run(&mut bout, 0.1);
    assert_eq!(bout.world.fighters[0].state, State::Attack);
}

#[test]
fn the_exhibition_never_ends_or_crowns_anyone() {
    let mut bout = Bout::exhibition(3);
    run(&mut bout, 400.0);
    assert!(bout.round > 2);
    assert_eq!(bout.champion, None);
}
