use crate::chardef::{CharDef, Controller};
use crate::fighter::Fighter;
use crate::input::k;
use crate::matchs::Match;

pub const ENGINE_STATE_TAUNT: i32 = 19906;
const TAUNT_STATE: i32 = 195;
pub const TAUNT_STATES: std::ops::RangeInclusive<i32> = 194..=199;
const POSES: [i32; 4] = [195, 181, 180, 190];
const LABEL: &[u8] = b"taunt";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TauntButton {
    held: bool,
    asked: bool,
}

fn target(route: &Controller) -> Option<i32> {
    route.param("value")?.raw.trim().parse().ok()
}

pub fn is_taunt(route: &Controller) -> bool {
    let named = || {
        route
            .label
            .as_bytes()
            .windows(LABEL.len())
            .any(|part| part.eq_ignore_ascii_case(LABEL))
    };
    route.kind.eq_ignore_ascii_case("changestate")
        && (target(route).is_some_and(|state| TAUNT_STATES.contains(&state)) || named())
}

pub fn own_taunt(def: &CharDef) -> Option<i32> {
    let routes = def
        .states
        .get(&-1)
        .map_or(&[][..], |state| &state.controllers);
    routes
        .iter()
        .filter(|route| is_taunt(route))
        .filter_map(target)
        .find(|state| def.states.contains_key(state))
}

impl Fighter {
    pub(crate) fn sense_taunt(&mut self, bits: u32) -> u32 {
        let held = bits & k::TAUNT != 0;
        self.taunt = TauntButton {
            held,
            asked: held && !self.taunt.held,
        };
        bits & !k::TAUNT
    }

    pub fn taunts_in(&self, state: i32) -> bool {
        [TAUNT_STATE, ENGINE_STATE_TAUNT].contains(&state) || self.def.taunt_state == Some(state)
    }

    fn may_taunt(&self) -> bool {
        self.taunt.asked
            && self.alive
            && self.ctrl
            && self.state_type == 'S'
            && self.move_type == 'I'
            && self.hit_pause == 0
    }
}

impl Match {
    pub(crate) fn taunt_step(&mut self) {
        if self.round_state != 2 || self.pause.is_some() {
            return;
        }
        for i in 0..self.fighters.len() {
            if self.fighters[i].is_helper || !self.fighters[i].may_taunt() {
                continue;
            }
            let def = self.fighters[i].def.clone();
            if let Some(state) = def.taunt_state.or_else(|| own_taunt(&def)) {
                self.change_state(i, state, def);
            } else if let Some(pose) = POSES.into_iter().find(|no| def.anims.contains_key(no)) {
                self.change_engine_state(i, ENGINE_STATE_TAUNT);
                self.fighters[i].change_anim_own(pose, 1);
            }
        }
    }
}
