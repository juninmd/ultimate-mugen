use crate::chardef::{CharDef, StateDef};
use crate::expr::Node;
use crate::fighter::Fighter;
use crate::matchs::Match;
use crate::move_states::command_controllers;

const DASH_PACE: f32 = 2.0;
const ROUTES: [(&str, i32); 2] = [("FF", 100), ("BB", 105)];
const BUILT_IN_AIR_DASHES: [i32; 2] = [110, 115];
const SAME_FAMILY: i32 = 10;
const SHORT_OF_RIVAL: f32 = 1.0;

#[derive(Clone, Debug, Default)]
pub struct DashStates(Vec<i32>);

impl DashStates {
    fn of(def: &CharDef) -> Self {
        let mut found: Vec<i32> = Vec::new();
        for (command, usual) in ROUTES {
            let mut entries = Vec::new();
            for (_, controller) in command_controllers(def, command) {
                if controller.kind == "changestate" {
                    if let Some(value) = controller
                        .param("value")
                        .and_then(|value| value.exprs.first())
                    {
                        outcomes(&value.node, &mut entries);
                    }
                }
            }
            entries.retain(|state| {
                def.states.get(state).map_or(*state == usual, only_moves) && !is_basic(*state)
            });
            if entries.is_empty() {
                entries.push(usual);
            }
            found.extend(entries);
        }
        let mut next = 0;
        while next < found.len() {
            let from = found[next];
            next += 1;
            for to in followers(def, from) {
                if !found.contains(&to) {
                    found.push(to);
                }
            }
        }
        found.extend(
            BUILT_IN_AIR_DASHES
                .into_iter()
                .filter(|state| !def.states.contains_key(state)),
        );
        found.sort_unstable();
        found.dedup();
        Self(found)
    }

    pub fn contains(&self, state: i32) -> bool {
        self.0.binary_search(&state).is_ok()
    }

    pub fn list(&self) -> &[i32] {
        &self.0
    }
}

fn is_basic(state: i32) -> bool {
    matches!(state, ..60 | 120..200 | 5000..)
}

fn only_moves(state: &StateDef) -> bool {
    let strikes = || {
        state
            .controllers
            .iter()
            .any(|c| matches!(c.kind.as_str(), "hitdef" | "projectile" | "reversaldef"))
    };
    match state
        .param("movetype")
        .and_then(|kind| kind.raw.chars().next())
    {
        Some('H' | 'h') => false,
        Some('A' | 'a') => !strikes(),
        _ => true,
    }
}

fn outcomes(node: &Node, out: &mut Vec<i32>) {
    match node {
        Node::Num(value, _) => out.push(*value as i32),
        Node::Trig { name, args, .. } if matches!(name.as_str(), "ifelse" | "cond") => {
            args.iter().skip(1).for_each(|arg| outcomes(arg, out));
        }
        _ => {}
    }
}

fn followers(def: &CharDef, from: i32) -> Vec<i32> {
    let mut next = Vec::new();
    for controller in def
        .states
        .get(&from)
        .into_iter()
        .flat_map(|state| &state.controllers)
    {
        if controller.kind == "changestate" {
            if let Some(value) = controller
                .param("value")
                .and_then(|value| value.exprs.first())
            {
                outcomes(&value.node, &mut next);
            }
        }
    }
    next.retain(|to| {
        (to - from).abs() < SAME_FAMILY
            && !is_basic(*to)
            && def.states.get(to).is_some_and(only_moves)
    });
    next
}

impl CharDef {
    pub fn dash_states(&self) -> &DashStates {
        self.dash_states.get_or_init(|| DashStates::of(self))
    }
}

impl Fighter {
    pub fn is_dashing(&self) -> bool {
        !self.is_helper && self.move_type != 'H' && self.def.dash_states().contains(self.state_no)
    }

    fn can_be_pushed(&self) -> bool {
        !self.destroyed && !self.is_helper && self.player_push && self.state_type != 'L'
    }
}

impl Match {
    pub(crate) fn dash_lead(&self, i: usize) -> f32 {
        let runner = &self.fighters[i];
        if runner.vel.x == 0.0 || !runner.is_dashing() {
            return 0.0;
        }
        let step = runner.vel.x * runner.facing * runner.passive_speed();
        let lead = step * (DASH_PACE - 1.0);
        if !runner.can_be_pushed() {
            return lead;
        }
        let (top, bottom) = (
            runner.pos.y - runner.height_top(),
            runner.pos.y + runner.height_bottom(),
        );
        let way = step.signum();
        let reached = (runner.pos.x + step) * way;
        let in_the_way = |(e, rival): (usize, &Fighter)| {
            let level = rival.pos.y - rival.height_top() <= bottom
                && top <= rival.pos.y + rival.height_bottom();
            (rival.faction != runner.faction
                && rival.can_be_pushed()
                && level
                && self.same_lane(i, e))
            .then_some(rival.pos.x * way - reached)
        };
        let room = self
            .fighters
            .iter()
            .enumerate()
            .filter_map(in_the_way)
            .filter(|gap| *gap > 0.0)
            .fold(f32::MAX, f32::min);
        lead.abs().min((room - SHORT_OF_RIVAL).max(0.0)) * way
    }
}

#[cfg(test)]
#[path = "dash_pace_tests.rs"]
mod tests;
