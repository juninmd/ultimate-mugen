use super::Match;
use crate::fighter::Fighter;

const NEUTRAL_LIMIT: i32 = 20;
const LYING_LIMIT: i32 = 20;

fn knocked_out_of_its_script(f: &Fighter) -> bool {
    let own_script = f.helper_player || f.key_ctrl;
    if !f.is_helper || own_script || f.ghv.team_side == 0 {
        return false;
    }
    match f.state_no {
        0 => f.state_time > NEUTRAL_LIMIT,
        5110 => f.state_time > LYING_LIMIT,
        5150 => true,
        _ => false,
    }
}

impl Match {
    pub(super) fn dismiss_lost_helpers(&mut self) {
        for i in (0..self.fighters.len()).rev() {
            if knocked_out_of_its_script(&self.fighters[i]) {
                self.destroy_helper(i);
            }
        }
    }
}
