use crate::support;
use crate::support::fighters::roster;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::commands::CommandDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;
use ume_native::{NativeChar, NativeMove};

const TICKS_PER_DIRECTION: std::ops::RangeInclusive<usize> = 1..=5;
const BUTTON_TICKS: usize = 3;
const GAP: f32 = 110.0;

fn rolled(command: &CommandDef, ticks: usize) -> Vec<u32> {
    let last = command.steps.len() - 1;
    let mut frames = Vec::new();
    for (index, step) in command.steps.iter().enumerate() {
        let before = index.checked_sub(1).map_or(0, |i| command.steps[i].dir);
        let (bits, hold) = if index == last && step.dir == 0 {
            (before | step.btns, BUTTON_TICKS)
        } else {
            (step.dir | step.btns, ticks)
        };
        if index > 0 && before == step.dir {
            frames.push(0);
        }
        frames.extend(std::iter::repeat_n(bits, hold));
    }
    frames
}

fn from_neutral(nc: &NativeChar, name: &str) -> bool {
    let forms = nc
        .abilities
        .iter()
        .flat_map(|a| &a.forms)
        .flat_map(|f| &f.moves);
    let grounded = |m: &NativeMove| m.when.as_deref().is_none_or(|when| when == "stand");
    nc.moves.iter().chain(forms).any(|m| {
        m.name == name
            && m.kind != "movement"
            && m.requires.is_none()
            && m.rekka.is_none()
            && grounded(m)
    })
}

fn comes_out(base: &Match, state: i32, form: usize, frames: &[u32]) -> Result<(), Vec<i32>> {
    let mut m = base.clone();
    m.fighters[0].form = form as u8;
    m.fighters[0].power = 3000.0;
    face_off(&mut m, GAP);
    let mut seen = Vec::new();
    for bits in frames.iter().copied().chain([0; 6]) {
        m.tick(&[bits, 0]);
        let now = m.fighters[0].state_no;
        if now == state {
            return Ok(());
        }
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    Err(seen)
}

fn arena(def: &Arc<CharDef>) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def.clone(), 1, 0, 2);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

#[test]
#[ignore = "nightly: full-roster sweep"]
fn no_dash_or_ability_steals_a_motion_rolled_without_letting_the_stick_go() {
    let mut stolen = Vec::new();
    for (nc, def) in roster() {
        let base = arena(&def);
        for info in def
            .movelist
            .iter()
            .filter(|info| from_neutral(&nc, &info.name))
        {
            let Some(command) = def.commands.iter().find(|c| c.name == info.command) else {
                continue;
            };
            if command.steps.len() < 3 || command.steps.iter().any(|step| step.charge > 0) {
                continue;
            }
            for form in (0..=def.forms.len()).filter(|form| info.forms & (1 << form) != 0) {
                for ticks in TICKS_PER_DIRECTION {
                    if let Err(seen) = comes_out(&base, info.state, form, &rolled(command, ticks)) {
                        stolen.push(format!("{} form {form} {} ({}) at {ticks} ticks per direction went through {seen:?}", nc.id, info.name, info.input));
                    }
                }
            }
        }
    }
    assert!(
        stolen.is_empty(),
        "motions that did not come out:\n{}",
        stolen.join("\n")
    );
}
