use super::super::actors::{speaks_as, veil};
use super::super::fate_offers::{offers, Road};
use super::super::{direction, plates};
use super::*;
use crate::i18n::{set, LANGS};

fn names(order: usize, friends: bool) -> Names<'static> {
    Names {
        hero: "Hero",
        boss: "Villain",
        rival: "Rival",
        shade: "Shade",
        order,
        friends,
        taunt: None,
        reply: None,
    }
}

fn every_scene(check: impl Fn(u8, &Names, &[Page])) {
    for order in 0..6 {
        for friends in [true, false] {
            let names = names(order, friends);
            (VERDICT..=DETHRONED).for_each(|kind| check(kind, &names, &script(kind, &names)));
        }
    }
}

#[test]
fn every_choice_and_its_consequence_is_told_in_every_language() {
    let road = |who, hard| Road {
        who,
        name: "Rival".into(),
        strength: 80,
        hard,
    };
    for (lang, _) in LANGS {
        set(lang);
        every_scene(|kind, names, pages| {
            assert!(!pages.is_empty() && pages.len() <= 4);
            assert!(!is_choice(kind) || pages.len() == 1);
            assert!(
                pages
                    .iter()
                    .all(|page| !page.text.trim().is_empty() && !page.text.contains(['{', '}'])),
                "{kind}"
            );
            let shown = [chapter(kind, names), card(kind, names)];
            assert!(shown
                .iter()
                .all(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('{')));
        });
        for kind in VERDICT..=THRONE {
            let options = offers(kind, &names(0, true), &[road(1, false), road(2, true)]);
            assert!((2..=3).contains(&options.len()), "{kind}");
            assert!(
                options
                    .iter()
                    .all(|option| !option.title.is_empty() && !option.effect.contains('{')),
                "{kind}"
            );
            assert!(
                (1..options.len()).all(|i| options[i].pick != options[0].pick
                    && options[i].title != options[0].title
                    || kind == FORK)
            );
        }
    }
}

#[test]
fn three_verdicts_in_one_climb_never_repeat_a_plea_or_an_oath() {
    for hero in ["A", "B", "Hero"] {
        let said = |kind: u8, page: usize| {
            let lines: std::collections::BTreeSet<String> = (0..3)
                .map(|order| {
                    script(
                        kind,
                        &Names {
                            hero,
                            ..names(order, true)
                        },
                    )[page]
                        .text
                        .clone()
                })
                .collect();
            lines.len()
        };
        assert_eq!((said(VERDICT, 0), said(SPARED, 1)), (3, 3), "{hero}");
    }
}

#[test]
fn whoever_speaks_is_in_the_picture_and_only_a_hidden_speaker_wears_the_veil() {
    every_scene(|kind, _, pages| {
        for (page, said) in pages.iter().enumerate().filter(|(_, said)| said.who != 0) {
            let beat = direction::Beat {
                kind,
                page,
                pages: pages.len(),
                who: said.who,
                turn: 0,
                ally: false,
                form: 1,
            };
            let shot = direction::direct(&beat, plates::set("oboro"));
            let speaker: Vec<_> = shot
                .cast
                .iter()
                .filter(|actor| speaks_as(actor.role) == said.who)
                .collect();
            assert!(!speaker.is_empty(), "scene {kind} page {page}");
            assert_eq!(
                veil(&shot, said.who).a > 0.7,
                speaker.iter().any(|actor| actor.shadow),
                "scene {kind} page {page}"
            );
        }
    });
}

#[test]
fn a_shadow_of_the_same_hero_speaks_as_a_memory() {
    let own = script(
        USURPER,
        &Names {
            shade: "Hero",
            ..names(0, true)
        },
    );
    let other = script(USURPER, &names(0, true));
    assert_ne!(own[1].text, other[1].text);
    assert_ne!(own[2].text, other[2].text);
}
