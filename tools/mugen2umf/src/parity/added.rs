use super::sim::{self, Outcome};
use crate::routes::Route;
use serde::Serialize;
use std::fmt::Write as _;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

#[derive(Serialize)]
pub struct AddedMove {
    pub route: Route,
    pub outcome: Outcome,
    pub reached: bool,
}

fn when_of(d: &CharDef, state: i32) -> &'static str {
    match d
        .states
        .get(&state)
        .and_then(|s| s.param("type"))
        .map(|p| p.raw.trim().to_ascii_uppercase())
    {
        Some(t) if t == "A" => "air",
        Some(t) if t == "C" => "crouch",
        _ => "stand",
    }
}

fn lead_of(full: &CharDef, index: usize) -> sim::Lead {
    let m = &full.movelist[index];
    let form = if m.forms == u32::MAX {
        0
    } else {
        m.forms.trailing_zeros().min(full.forms.len() as u32) as u8
    };
    let earlier_blows = full.movelist[..index]
        .iter()
        .filter(|other| other.input == m.input && other.forms == m.forms)
        .count();
    sim::Lead {
        form,
        earlier_blows,
    }
}

pub fn added(base: &CharDef, full: &Arc<CharDef>) -> Vec<AddedMove> {
    full.movelist
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            m.state != full.charge_state
                && !base
                    .commands
                    .iter()
                    .any(|c| c.name.eq_ignore_ascii_case(&m.command))
        })
        .map(|(index, m)| {
            let route = Route {
                command: m.command.clone(),
                input: m.input.clone(),
                state: m.state,
                when: when_of(full, m.state),
                cost: m.cost as i32,
            };
            let outcome =
                sim::run_after(full, &route, lead_of(full, index), sim::LONG_TICKS).outcome;
            AddedMove {
                reached: outcome.states.contains(&m.state),
                route,
                outcome,
            }
        })
        .collect()
}

pub fn markdown(moves: &[AddedMove], md: &mut String) {
    if moves.is_empty() {
        return;
    }
    let _ = write!(md, "\n## Added by UMF\n\nMoves that exist only in the bundle (native `moves`, `scripts`, `mugenRoutes`), played from their real input on the bundle for {} ticks. Moves of a transformation start transformed; the later blows of a chain repeat the input.\n\n| command | input | when | state | reached | states visited | damage | sounds |\n|---|---|---|---|---|---|---|---|\n", sim::LONG_TICKS);
    for m in moves {
        let _ = writeln!(
            md,
            "| {} | `{}` | {} | {} | {} | {:?} | {:.0} | {} |",
            m.route.command,
            m.route.input.replace('|', "\\|"),
            m.route.when,
            m.route.state,
            if m.reached { "yes" } else { "no" },
            m.outcome.states,
            m.outcome.damage,
            m.outcome.sounds
        );
    }
}
