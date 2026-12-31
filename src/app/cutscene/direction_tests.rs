use super::super::plates;
use super::*;

fn every_shot(check: impl Fn(u8, usize, &Shot)) {
    for boss in crate::boss::FINAL_BOSSES {
        for (kind, pages) in [
            (0, 4),
            (1, 6),
            (2, 5),
            (3, 6),
            (4, 6),
            (5, 6),
            (7, 3),
            (11, 4),
            (12, 4),
            (13, 5),
            (14, 4),
            (15, 3),
            (16, 5),
            (18, 3),
            (19, 5),
            (20, 3),
            (21, 7),
            (22, 7),
            (23, 3),
        ] {
            for page in 0..pages {
                for (who, turn) in [(0, 0), (1, 0), (2, 0), (2, 1), (3, 0)] {
                    for ally in [false, true] {
                        check(
                            kind,
                            page,
                            &direct(
                                &Beat {
                                    kind,
                                    page,
                                    pages,
                                    who,
                                    turn,
                                    ally,
                                    form: 1,
                                },
                                plates::set(boss),
                            ),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_camera_never_shows_past_the_edge_of_a_plate_and_always_moves() {
    every_shot(|kind, page, shot| {
        assert!(
            shot.view.iter().all(|v| (1.0..=2.2).contains(&v.zoom)),
            "scene {kind} page {page}"
        );
        let [a, b] = shot.view;
        assert!(
            (a.zoom, a.x, a.y) != (b.zoom, b.x, b.y),
            "scene {kind} page {page} is a still frame"
        );
    });
}

#[test]
fn the_ally_only_acts_when_one_was_picked() {
    every_shot(|_, _, shot| {
        assert!(shot.cast.iter().filter(|a| a.role == Role::Ally).count() <= 1)
    });
    let beat = |ally| Beat {
        kind: 1,
        page: 5,
        pages: 6,
        who: 2,
        turn: 2,
        ally,
        form: 1,
    };
    let seen = |ally| {
        direct(&beat(ally), plates::set("oboro"))
            .cast
            .iter()
            .any(|a| a.role == Role::Ally)
    };
    assert!(!seen(false) && seen(true));
}

#[test]
fn each_boss_is_drawn_in_the_form_his_line_announces() {
    let forms = |boss| {
        [
            (1, 1),
            (3, 0),
            (3, 3),
            (4, 3),
            (4, 4),
            (5, 0),
            (5, 5),
            (21, 2),
            (21, 3),
        ]
        .map(|(kind, page)| boss_form(boss, kind, page))
    };
    assert_eq!(forms("oboro"), [1, 1, 2, 2, 3, 4, 1, 3, 4]);
    assert_eq!(forms("garan"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
    assert_eq!(forms("valdric"), [1, 1, 2, 2, 3, 4, 1, 3, 4]);
    assert_eq!(
        [0, 1, 2, 6].map(|page| boss_form("valdric", 22, page)),
        [2, 2, 3, 3]
    );
    assert_eq!(forms("marlow"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
    assert_eq!(forms("suzume"), [1, 1, 2, 2, 3, 4, 1, 3, 4]);
    assert_eq!(forms("sylene"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
    assert_eq!(forms("shion"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
    assert_eq!(forms("kaname"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
    assert_eq!(forms("byakuren"), [1, 1, 2, 2, 3, 3, 1, 2, 3]);
}
