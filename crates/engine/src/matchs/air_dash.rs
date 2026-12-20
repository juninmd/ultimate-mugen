use super::Match;
use crate::flags::asf;
use std::sync::Arc;

impl Match {
    pub(super) fn check_air_dash(&mut self, i: usize) -> bool {
        let f = &self.fighters[i];
        if f.state_type != 'A'
            || !f.ctrl
            || f.has_assert(asf::NOHARDCODEDKEYS)
            || f.state_no == 110
            || f.state_no == 115
        {
            return false;
        }
        let max_dashes = f.c("movement.airdash.num", 1.0) as i32;
        if f.air_dashes >= max_dashes || f.pos.y >= -15.0 * f.lscl {
            return false;
        }
        let overridden =
            |no: i32| !Arc::ptr_eq(&f.def, &self.common) && f.def.states.contains_key(&no);
        let is_ff = f.cmd.active.contains("FF") && !overridden(110);
        let is_bb = f.cmd.active.contains("BB") && !overridden(115);
        if is_ff {
            self.fighters[i].air_dashes += 1;
            let own = self.fighters[i].def.clone();
            self.change_state(i, 110, own);
            return true;
        }
        if is_bb {
            self.fighters[i].air_dashes += 1;
            let own = self.fighters[i].def.clone();
            self.change_state(i, 115, own);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use crate::common::{common_def, flat_stage};
    use crate::matchs::Match;
    use std::sync::Arc;

    #[test]
    fn air_dash_and_retreat_transitions_and_limits() {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(common_def(), 0, 0, 1);
        m.round_state = 2;

        let f = &mut m.fighters[0];
        f.state_type = 'A';
        f.state_no = 50;
        f.ctrl = true;
        f.pos.y = -60.0;
        f.air_dashes = 0;
        f.cmd.active.insert("FF".into());

        let transitioned = m.check_air_dash(0);
        assert!(transitioned);
        assert_eq!(m.fighters[0].state_no, 110);
        assert_eq!(m.fighters[0].air_dashes, 1);

        let second_dash = m.check_air_dash(0);
        assert!(!second_dash);
        assert_eq!(m.fighters[0].state_no, 110);

        m.fighters[0].air_dashes = 0;
        m.fighters[0].pos.y = -50.0;
        m.fighters[0].state_type = 'A';
        m.fighters[0].state_no = 50;
        m.fighters[0].ctrl = true;
        m.fighters[0].cmd.active.clear();
        m.fighters[0].cmd.active.insert("BB".into());

        let retreat = m.check_air_dash(0);
        assert!(retreat);
        assert_eq!(m.fighters[0].state_no, 115);
        assert_eq!(m.fighters[0].air_dashes, 1);
    }

    #[test]
    fn a_character_that_owns_states_110_and_115_never_gets_the_builtin_air_dash() {
        let mut legacy = crate::chardef::CharDef::empty("legacy");
        let run_up = "[Statedef 110]\ntype = S\nanim = 110\n[Statedef 115]\ntype = S\nanim = 110\n";
        crate::cns::parse_states(run_up, &mut legacy.states, true);
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(Arc::new(legacy), 0, 0, 1);
        m.round_state = 2;
        for dash in ["FF", "BB"] {
            let f = &mut m.fighters[0];
            (f.state_type, f.state_no, f.ctrl, f.pos.y, f.air_dashes) = ('A', 50, true, -60.0, 0);
            f.cmd.active.clear();
            f.cmd.active.insert(dash.into());
            assert!(
                !m.check_air_dash(0),
                "{dash} must not enter the character's own legacy state"
            );
            assert_eq!((m.fighters[0].state_no, m.fighters[0].air_dashes), (50, 0));
        }
    }
}
