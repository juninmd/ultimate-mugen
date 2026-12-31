use super::Match;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct BoutTally {
    pub perfect_guards: [u32; 2],
    pub specials: [u32; 2],
    pub supers: [u32; 2],
}

impl BoutTally {
    pub fn perfect_guard(&mut self, side: usize) {
        self.perfect_guards[side.min(1)] += 1;
    }
}

impl Match {
    pub(super) fn tally_move_start(&mut self, i: usize, state_no: i32) {
        let f = &self.fighters[i];
        if f.is_helper || f.root != f.id || f.prev_state_no == state_no {
            return;
        }
        let side = f.side.min(1);
        let cost = f
            .def
            .movelist
            .iter()
            .find(|mv| mv.state == state_no)
            .map_or(0.0, |mv| mv.cost);
        if cost >= 500.0 || (3000..4000).contains(&state_no) {
            self.tally.supers[side] += 1;
        } else if (1000..3000).contains(&state_no) {
            self.tally.specials[side] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chardef::{CharDef, MoveInfo, StateDef};
    use crate::common::{common_def, flat_stage};
    use crate::rush::PERFECT_FLASH;
    use std::sync::Arc;

    fn arena() -> (Match, Arc<CharDef>) {
        let mut def = CharDef::empty("tally");
        def.states.insert(
            1500,
            StateDef {
                id: 1500,
                ..StateDef::default()
            },
        );
        def.states.insert(
            3200,
            StateDef {
                id: 3200,
                ..StateDef::default()
            },
        );
        def.movelist.push(MoveInfo {
            name: "Special".into(),
            input: "qcf x".into(),
            command: "special".into(),
            cost: 0.0,
            drain: false,
            forms: u32::MAX,
            state: 1500,
            description: String::new(),
        });
        def.movelist.push(MoveInfo {
            name: "Super".into(),
            input: "qcf y".into(),
            command: "super".into(),
            cost: 1000.0,
            drain: false,
            forms: u32::MAX,
            state: 3200,
            description: String::new(),
        });
        let def = Arc::new(def);
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(def.clone(), 0, 0, 1);
        m.add_player(def.clone(), 1, 0, 2);
        (m, def)
    }

    #[test]
    fn move_starts_are_tallied_by_side_and_kind() {
        let (mut m, def) = arena();
        m.change_state(0, 1500, def.clone());
        m.change_state(0, 3200, def.clone());
        m.change_state(1, 3200, def.clone());
        m.change_state(1, 1500, def.clone());
        assert_eq!(m.tally.specials, [1, 1]);
        assert_eq!(m.tally.supers, [1, 1]);
        m.change_state(0, 1500, def);
        assert_eq!(
            m.tally.specials,
            [2, 1],
            "returning to a move counts a new use"
        );
    }

    #[test]
    fn perfect_guard_reward_count_is_recorded_for_the_defender() {
        let (mut m, _) = arena();
        m.fighters[1].rush.perfect = PERFECT_FLASH;
        super::super::guard::apply_perfect_guard_reward(&mut m, 1);
        assert_eq!(m.tally.perfect_guards, [0, 1]);
        assert!(matches!(
            m.events.last(),
            Some(crate::matchs::Event::PerfectGuard { side: 1, .. })
        ));
    }
}
