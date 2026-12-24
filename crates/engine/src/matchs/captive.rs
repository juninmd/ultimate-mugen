use super::{CharDef, Match};
use std::sync::Arc;

const FALL_STATE: i32 = 5050;
const NO_EXIT_LIMIT: i32 = 45;
const LOST_EXIT_LIMIT: i32 = 160;
const DRIFT_LIMIT: i32 = 90;
const CAPTOR_LAG: i32 = 30;

fn standard_get_hit_state(no: i32) -> i32 {
    match no {
        5071 => 5070,
        5080 | 5081 => 5110,
        5200 | 5201 | 5210 => 5040,
        _ => FALL_STATE,
    }
}

fn leaves_by_itself(def: &CharDef, state: i32) -> bool {
    def.states.get(&state).is_some_and(|s| {
        s.controllers
            .iter()
            .any(|c| matches!(c.kind.as_str(), "selfstate" | "changestate"))
    })
}

impl Match {
    pub(super) fn existing_state(
        &self,
        i: usize,
        no: i32,
        owner: Arc<CharDef>,
    ) -> (i32, Arc<CharDef>) {
        let f = &self.fighters[i];
        let captive = !Arc::ptr_eq(&f.st_def, &f.def) && !Arc::ptr_eq(&f.st_def, &self.common);
        if captive
            && !f.is_helper
            && !owner.states.contains_key(&no)
            && !self.common.states.contains_key(&no)
        {
            return (standard_get_hit_state(no), f.def.clone());
        }
        let overridden =
            no >= 0 && Arc::ptr_eq(&owner, &self.common) && f.def.states.contains_key(&no);
        (no, if overridden { f.def.clone() } else { owner })
    }

    pub(super) fn free_captives(&mut self) {
        for i in 0..self.fighters.len() {
            let Some(giver) = self.fighters[i].state_giver else {
                continue;
            };
            if Arc::ptr_eq(&self.fighters[i].st_def, &self.fighters[i].def) {
                continue;
            }
            if self.idx(giver).is_some() && !self.forgotten_in_the_air(i, giver) {
                continue;
            }
            let d = self.fighters[i].def.clone();
            self.fighters[i].state_giver = None;
            self.change_state(i, FALL_STATE, d);
            let f = &mut self.fighters[i];
            f.state_type = 'A';
            f.move_type = 'H';
            f.physics = 'A';
        }
    }

    fn forgotten_in_the_air(&mut self, i: usize, giver: u32) -> bool {
        let captor_idle = self.captor_idle(giver);
        let captor_moved_on = self.captor_moved_on(giver, self.fighters[i].state_time);
        let fighting = self.round_state == 2 && self.pause.is_none();
        let f = &mut self.fighters[i];
        let never_falls = f.pos.y < f.ground_level - 1.0 && f.vel.y <= 0.0;
        if f.state_time <= 1 || !never_falls || f.bind.is_some() {
            f.ikemen.forgotten_ticks = 0;
            return false;
        }
        let has_exit = leaves_by_itself(&f.st_def, f.state_no);
        let drifting_up = has_exit && f.vel.y < 0.0;
        if !(captor_idle || drifting_up && captor_moved_on)
            || !f.alive
            || f.is_helper
            || !f.round_free(fighting, false)
        {
            return false;
        }
        f.ikemen.forgotten_ticks += 1;
        f.ikemen.forgotten_ticks
            > if !has_exit {
                NO_EXIT_LIMIT
            } else if drifting_up {
                DRIFT_LIMIT
            } else {
                LOST_EXIT_LIMIT
            }
    }

    fn captor_moved_on(&self, giver: u32, held_for: i32) -> bool {
        let root = self
            .idx(giver)
            .and_then(|k| self.idx(self.fighters[k].root));
        root.is_none_or(|r| self.fighters[r].state_time + CAPTOR_LAG < held_for)
    }

    fn captor_idle(&self, giver: u32) -> bool {
        let Some(g) = self.idx(giver).map(|k| &self.fighters[k]) else {
            return true;
        };
        let Some(root) = self.idx(g.root).map(|k| &self.fighters[k]) else {
            return true;
        };
        g.move_type != 'A' && root.move_type != 'A' && (root.ctrl || root.move_type == 'H')
    }
}
