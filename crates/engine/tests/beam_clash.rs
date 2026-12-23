use crate::support::*;
use ume_engine::input::k;
use ume_engine::matchs::{Event, Match, BEAM_CLASH_TICKS, BEAM_WIN};

fn beam(hits: i32, priority: i32) -> String {
    format!(
        "[Statedef 900]\ntype = S\nmovetype = A\nphysics = S\nanim = 0\nctrl = 0\n\n[State 900, beam]\ntype = Projectile\ntrigger1 = Time = 0\nprojid = 77\nprojanim = 1000\nprojhits = {hits}\nprojpriority = {priority}\nvelocity = 6, 0\noffset = 20, -30\nattr = S, SP\ndamage = 40\n"
    )
}

fn fire(hits: (i32, i32), priority: (i32, i32)) -> Match {
    let mut m = duel(
        mugen_char("a", &beam(hits.0, priority.0)),
        mugen_char("b", &beam(hits.1, priority.1)),
    );
    face_off(&mut m, 200.0);
    enter(&mut m, 0, 900);
    enter(&mut m, 1, 900);
    m
}

fn run_until_clash(m: &mut Match) {
    for _ in 0..60 {
        m.tick(&[0, 0]);
        if m.beam_clash.is_some() {
            return;
        }
    }
    panic!("two equal beams fired at each other never clashed");
}

fn mash(m: &mut Match, p1: bool, p2: bool, n: usize) {
    for t in 0..n {
        let press = if t % 2 == 0 { k::A } else { 0 };
        m.tick(&[if p1 { press } else { 0 }, if p2 { press } else { 0 }]);
        if m.beam_clash.is_none() {
            return;
        }
    }
}

#[test]
fn equal_multi_hit_beams_lock_into_a_clash_instead_of_cancelling() {
    let mut m = fire((6, 6), (2, 2));
    run_until_clash(&mut m);
    assert_eq!(
        m.projectiles.len(),
        2,
        "both beams stay on screen while they push"
    );
    assert!(m.projectiles.iter().all(|p| p.vel.x == 0.0 && !p.dying));
    assert!(m.events.iter().any(|e| matches!(e, Event::Clash { .. })));
    let before: Vec<f32> = m.projectiles.iter().map(|p| p.pos.x).collect();
    m.tick(&[0, 0]);
    let after: Vec<f32> = m.projectiles.iter().map(|p| p.pos.x).collect();
    assert_eq!(
        before, after,
        "with nobody mashing the beams hold their ground"
    );
}

#[test]
fn mashing_harder_wins_and_the_winning_beam_continues_stronger() {
    let mut m = fire((6, 6), (2, 2));
    run_until_clash(&mut m);
    mash(&mut m, true, false, 200);
    assert!(
        m.beam_clash.is_none(),
        "a one-sided mash must end the clash before the timer"
    );
    let alive: Vec<_> = m
        .projectiles
        .iter()
        .filter(|p| !p.dying && !p.remove)
        .collect();
    assert_eq!(alive.len(), 1);
    let winner = alive[0];
    assert_eq!(winner.owner, m.fighters[0].id);
    assert_eq!(winner.priority, 3);
    assert_eq!(winner.hits, 8);
    assert!(winner.vel.x != 0.0, "the winning beam resumes its flight");
    assert!(
        m.fighters[1]
            .proj_contacts
            .iter()
            .any(|c| c.0 == 'x' && c.1 == 77),
        "the losing beam counts as cancelled"
    );
}

#[test]
fn even_mashing_times_out_and_both_beams_cancel() {
    let mut m = fire((6, 6), (2, 2));
    run_until_clash(&mut m);
    mash(&mut m, true, true, BEAM_CLASH_TICKS as usize + 5);
    assert!(m.beam_clash.is_none());
    assert!(m.projectiles.iter().all(|p| p.dying || p.remove));
}

#[test]
fn meter_never_leaves_its_range_and_pushes_the_contact_point() {
    let mut m = fire((6, 6), (2, 2));
    run_until_clash(&mut m);
    let start = m.beam_clash.unwrap().x;
    mash(&mut m, false, true, 9);
    let c = m.beam_clash.expect("still clashing after a few presses");
    assert!(c.meter < 0 && c.meter > -BEAM_WIN);
    assert!(
        c.x < start,
        "the contact point moves towards the side that is losing"
    );
}

#[test]
fn single_hit_or_unequal_projectiles_keep_the_classic_rules() {
    for (hits, priority) in [((1, 1), (2, 2)), ((3, 3), (2, 2)), ((6, 6), (1, 2))] {
        let mut m = fire(hits, priority);
        ticks(&mut m, 60);
        assert!(
            m.beam_clash.is_none(),
            "{hits:?} {priority:?} must not start a clash"
        );
    }
}

#[test]
fn a_new_round_clears_a_clash_in_progress() {
    let mut m = fire((6, 6), (2, 2));
    run_until_clash(&mut m);
    m.start_round();
    assert!(m.beam_clash.is_none());
}

#[test]
fn the_cpu_mashes_during_a_clash() {
    use ume_engine::ai::Ai;
    use ume_engine::input::InputSource;
    let mut m = fire((6, 6), (2, 2));
    run_until_clash(&mut m);
    let mut ai = Ai::new(8, 1);
    let mut presses = 0;
    let mut held = 0u32;
    for _ in 0..60 {
        let bits = ai.poll(&m, 1);
        presses += (bits & !held & k::A).count_ones();
        held = bits;
        m.tick(&[0, bits]);
        if m.beam_clash.is_none() {
            break;
        }
    }
    assert!(
        presses >= 5,
        "a hard CPU presses at least five times a second, pressed {presses}"
    );
}

fn native_super(id: &str, name: &str) -> (std::sync::Arc<ume_engine::chardef::CharDef>, i32) {
    let def = crate::support::fighters::compiled(id);
    let state = def
        .movelist
        .iter()
        .find(|mv| mv.name == name)
        .map(|mv| mv.state)
        .expect("super in the movelist");
    (def, state)
}

fn native_beam_duel() -> Match {
    let (a, sa) = native_super("akio", "Nova Cannon");
    let (b, sb) = native_super("akio", "Nova Cannon");
    let mut m = duel(a, b);
    face_off(&mut m, 170.0);
    for (i, st) in [(0, sa), (1, sb)] {
        m.fighters[i].power = m.fighters[i].power_max;
        enter(&mut m, i, st);
    }
    m
}

#[test]
fn two_native_beam_supers_clash() {
    let mut m = native_beam_duel();
    for _ in 0..120 {
        m.tick(&[0, 0]);
        if m.beam_clash.is_some() {
            return;
        }
    }
    panic!("two Nova Cannons fired at each other never clashed");
}

#[test]
#[ignore = "writes evidence frames; run with UME_EVIDENCE_DIR=<dir> -- --ignored"]
fn beam_clash_evidence_frames() {
    let Ok(out) = std::env::var("UME_EVIDENCE_DIR") else {
        return;
    };
    let dir = std::path::Path::new(&out);
    std::fs::create_dir_all(dir).unwrap();
    let mut m = native_beam_duel();
    let mut frames = vec![];
    let mut stage = 0;
    for t in 0..400 {
        let p1 = if m.beam_clash.is_some() && t % 2 == 0 {
            k::A
        } else {
            0
        };
        m.tick(&[p1, 0]);
        let clash = m.beam_clash;
        let shot = match stage {
            0 if clash.is_some() => Some("1-clash-start"),
            1 if clash.is_some_and(|c| c.meter >= 48) => Some("2-pushing"),
            2 if clash.is_none() => Some("3-winner-breaks-through"),
            _ => None,
        };
        if let Some(name) = shot {
            let px = ume_engine::snapshot::frame(&m, false);
            px.save_png(dir.join(format!("{name}.png"))).unwrap();
            frames.push(px);
            stage += 1;
        }
    }
    assert_eq!(
        stage, 3,
        "the evidence run must reach start, push and break-through"
    );
    ume_engine::snapshot::sheet(&frames, 3)
        .save_png(dir.join("sheet.png"))
        .unwrap();
}
