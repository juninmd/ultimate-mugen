use crate::chardef::{CharDef, MoveInfo};
use crate::move_ai::is_ai_only;
use crate::move_class::{category, MoveCategory};
use std::cmp::Ordering;

#[derive(Clone, Debug, Default)]
pub struct MoveSections<'a> {
    pub physical: Vec<&'a MoveInfo>,
    pub energy: Vec<&'a MoveInfo>,
    pub ai: Vec<&'a MoveInfo>,
}

impl<'a> MoveSections<'a> {
    pub fn playable_len(&self) -> usize {
        self.physical.len() + self.energy.len()
    }

    pub fn is_empty(&self) -> bool {
        self.playable_len() == 0 && self.ai.is_empty()
    }
}

fn compare(a: &MoveInfo, b: &MoveInfo) -> Ordering {
    let cost = a.cost.partial_cmp(&b.cost).unwrap_or(Ordering::Equal);
    cost.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        .then_with(|| a.state.cmp(&b.state))
        .then_with(|| a.command.cmp(&b.command))
}

fn sort(items: &mut Vec<&MoveInfo>) {
    items.sort_by(|a, b| compare(a, b));
}

pub fn organize<'a>(def: &CharDef, moves: &'a [MoveInfo]) -> MoveSections<'a> {
    let mut out = MoveSections::default();
    for mv in moves {
        if is_ai_only(def, mv) {
            out.ai.push(mv);
        } else if category(def, mv) == MoveCategory::Energy {
            out.energy.push(mv);
        } else {
            out.physical.push(mv);
        }
    }
    sort(&mut out.physical);
    sort(&mut out.energy);
    sort(&mut out.ai);
    out
}

#[cfg(test)]
#[path = "move_order_tests.rs"]
mod tests;
