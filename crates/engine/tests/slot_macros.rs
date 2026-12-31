use crate::support::fighters::{compiled, roster};
use ume_engine::commands::input_macro;

#[test]
fn every_listed_move_has_a_playable_macro_for_both_facings() {
    let mut broken = vec![];
    for (nc, d) in roster() {
        let id = &nc.id;
        for mv in &d.movelist {
            let Some(cmd) = d.commands.iter().find(|c| c.name == mv.command) else {
                broken.push(format!("{id}: {} has no command {}", mv.name, mv.command));
                continue;
            };
            for facing in [1.0, -1.0] {
                if input_macro(cmd, facing).is_empty() {
                    broken.push(format!("{id}: {} ({}) facing {facing}", mv.name, mv.input));
                }
            }
        }
    }
    assert!(
        broken.is_empty(),
        "{} unplayable shortcuts:\n{}",
        broken.len(),
        broken.join("\n")
    );
}

#[test]
fn a_shortcut_macro_triggers_the_move() {
    use ume_engine::common::{common_def, flat_stage};
    use ume_engine::matchs::Match;
    let d = compiled("kaito");
    let dummy = d.clone();
    let mut fired = 0;
    let free: Vec<_> = d
        .movelist
        .iter()
        .filter(|m| m.cost == 0.0 && !m.drain)
        .collect();
    assert!(!free.is_empty());
    for mv in free {
        let cmd = d.commands.iter().find(|c| c.name == mv.command).unwrap();
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(d.clone(), 0, 0, 1);
        m.add_player(dummy.clone(), 1, 0, 1);
        m.start_round();
        for _ in 0..130 {
            m.tick(&[0, 0]);
        }
        let facing = m.fighters[0].facing;
        let mut changed = false;
        for b in input_macro(cmd, facing) {
            m.tick(&[b, 0]);
            changed |= m.fighters[0].state_no != 0;
        }
        for _ in 0..4 {
            m.tick(&[0, 0]);
            changed |= m.fighters[0].state_no != 0;
        }
        fired += changed as usize;
    }
    assert!(fired > 0);
}
