use super::{ArcadeRun, GrudgeRule, Hunt};

#[test]
fn a_rung_added_in_the_middle_of_the_climb_keeps_the_stages_of_the_others() {
    let mut run = ArcadeRun::new(
        vec![1, 2, 9, 9],
        Some(vec![Some(4), None, None, Some(2)]),
        None,
    );
    run.index = 2;
    run.insert_rung(7);
    assert_eq!(run.ladder, [1, 2, 7, 9, 9]);
    assert_eq!(
        (0..5)
            .map(|fight| run.stage_override(fight))
            .collect::<Vec<_>>(),
        [Some(4), None, None, None, Some(2)]
    );
    assert!(!run.routed());
}

#[test]
fn stage_overrides_follow_their_planned_fight() {
    let mut run = ArcadeRun::new(
        vec![1, 2, 3],
        Some(vec![Some(4), None, Some(2)]),
        Some(vec![
            vec!["opening.def".into(), "rival.def".into()],
            vec![],
            vec!["ending.def".into()],
        ]),
    );
    assert_eq!(run.stage_override(0), Some(4));
    run.index = 2;
    assert_eq!(run.stage_override(run.index), Some(2));
    assert_eq!(run.stage_override(3), None);
    assert_eq!(run.take_storyboard(0).as_deref(), Some("opening.def"));
    assert_eq!(run.take_storyboard(0).as_deref(), Some("rival.def"));
    assert_eq!(run.take_storyboard(0), None);
    assert_eq!(run.take_storyboard(2).as_deref(), Some("ending.def"));
}

#[test]
fn a_rival_who_cuts_in_keeps_every_planned_stage_and_scene_with_its_own_fight() {
    let mut run = ArcadeRun::new(
        vec![1, 2, 9],
        Some(vec![Some(4), Some(5), Some(6)]),
        Some(vec![
            vec![],
            vec!["second.def".into()],
            vec![],
            vec!["ending.def".into()],
        ]),
    );
    run.cut_in(1, 7);
    assert_eq!(run.ladder, [1, 7, 2, 9]);
    assert_eq!(
        [0, 1, 2, 3].map(|fight| run.stage_override(fight)),
        [Some(4), None, Some(5), Some(6)]
    );
    assert_eq!(run.take_storyboard(1), None);
    assert_eq!(run.take_storyboard(2).as_deref(), Some("second.def"));
    assert_eq!(run.take_storyboard(4).as_deref(), Some("ending.def"));
}

#[test]
fn a_rival_who_still_had_a_rung_moves_it_instead_of_fighting_twice() {
    let mut run = ArcadeRun::at(vec![1, 2, 3, 7, 9], 0);
    run.cut_in(2, 7);
    assert_eq!(run.ladder, [1, 2, 7, 3, 9]);
    let mut staged = ArcadeRun::new(
        vec![1, 2, 3, 7, 9],
        Some(vec![Some(1), Some(2), Some(3), Some(7), None]),
        None,
    );
    staged.cut_in(1, 7);
    assert_eq!(staged.ladder, [1, 7, 2, 3, 9]);
    assert_eq!(
        [0, 1, 2, 3, 4].map(|fight| staged.stage_override(fight)),
        [Some(1), Some(7), Some(2), Some(3), None]
    );
    let mut routed = ArcadeRun::new(
        vec![1, 2, 7, 9],
        None,
        Some(vec![
            vec![],
            vec![],
            vec!["seven.def".into()],
            vec![],
            vec!["ending.def".into()],
        ]),
    );
    routed.cut_in(1, 7);
    assert_eq!(routed.ladder, [1, 7, 2, 9]);
    assert_eq!(routed.take_storyboard(1).as_deref(), Some("seven.def"));
    assert_eq!(routed.take_storyboard(4).as_deref(), Some("ending.def"));
    assert_eq!(
        ArcadeRun::at(vec![1, 7, 3, 4, 9], 0).meeting_point(7, 3, 4),
        1
    );
    assert_eq!(
        ArcadeRun::at(vec![7, 2, 3, 4, 9], 0).meeting_point(7, 1, 4),
        2
    );
    assert_eq!(
        ArcadeRun::at(vec![1, 2, 7, 4, 9], 2).meeting_point(7, 4, 4),
        4
    );
}

#[test]
fn a_rung_is_hunted_only_once_the_rival_has_cut_in() {
    let rule = GrudgeRule::new(0, 2);
    let mut run = ArcadeRun::at(vec![1, 7, 9, 9], 1).facing(Some(9));
    assert!(!run.hunted() && run.grudge().is_none());
    run.hunt = Some(Hunt {
        foe: 7,
        at: 1,
        rule,
        waiting: true,
    });
    assert!(!run.hunted());
    run.hunt = Some(Hunt {
        foe: 7,
        at: 1,
        rule,
        waiting: false,
    });
    assert!(run.hunted() && run.settled());
    assert_eq!(run.grudge(), Some(rule));
    run.index = 2;
    assert!(!run.hunted() && run.grudge().is_none());
    run.throne = Some(GrudgeRule::new(1, 4));
    assert!(!run.settled(), "the boss still has a phase left");
    assert_eq!(run.grudge(), run.throne);
    run.index = 3;
    assert!(run.settled());
    assert_eq!(
        run.encounter(),
        2,
        "every phase of the boss is the same encounter"
    );
    run.insert_rung(1);
    run.index = 4;
    assert_eq!(
        (run.ladder.clone(), run.encounter()),
        (vec![1, 7, 9, 1, 9], 2),
        "a rung between two phases does not start another encounter"
    );
}
