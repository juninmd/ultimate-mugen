use super::super::throw::OVERLAY_BLOCK;
use std::ops::{Range, RangeInclusive};
use ume_engine::chardef::{AnimFrame, Animation, CharDef, Controller, StateDef};
use ume_engine::expr::{Expr, Node};

const FIRST_MOVE_STATE: i32 = 200;
const TREMBLE_TICKS: i32 = 3;
const TREMBLE_SHARE: f32 = 0.012;
const HEIGHT: RangeInclusive<f32> = 0.65..=1.1;
const BRACED_HEIGHT: f32 = 0.9;
const FEET_SLACK: f32 = 0.08;
const WIDE: f32 = 1.0;
const WIDE_WEIGHT: f32 = 0.5;

fn whole(node: &Node) -> Option<i32> {
    match node {
        Node::Num(value, _) => Some(*value as i32),
        _ => None,
    }
}

fn drawing_at(anim: &Animation, tick: i32) -> Option<usize> {
    let mut end = 0i32;
    anim.frames.iter().position(|frame| {
        end = if frame.time < 0 {
            i32::MAX
        } else {
            end.saturating_add(frame.time)
        };
        end > tick
    })
}

fn moment(trigger: &Expr, anim: &Animation) -> Option<usize> {
    let element = |node: &Node| whole(node).map(|number| (number - 1).max(0) as usize);
    match &trigger.node {
        Node::Bin("=", left, right) => match &**left {
            Node::Trig { name, .. } if name == "time" => drawing_at(anim, whole(right)?),
            Node::Trig { name, .. } if name == "animelem" => element(right),
            _ => None,
        },
        Node::Special { name, a, .. } if name == "animelem" => element(a),
        _ => None,
    }
}

fn flash(controller: &Controller, anim: &Animation) -> Option<usize> {
    controller
        .triggers
        .iter()
        .flatten()
        .chain(&controller.trigger_all)
        .find_map(|trigger| moment(trigger, anim))
}

fn grounded(state: &StateDef) -> bool {
    !state
        .param("type")
        .is_some_and(|kind| kind.raw.trim().eq_ignore_ascii_case("a"))
}

fn flashes(d: &CharDef, states: Range<i32>) -> Vec<&AnimFrame> {
    let mut states: Vec<&StateDef> = d
        .states
        .values()
        .filter(|state| states.contains(&state.id) && grounded(state))
        .collect();
    states.sort_by_key(|state| state.id);
    let mut found = vec![];
    for state in states {
        let Some(anim) = state
            .param("anim")
            .and_then(|p| p.raw.trim().parse::<i32>().ok())
            .and_then(|no| d.anims.get(&no))
        else {
            continue;
        };
        let pauses = state
            .controllers
            .iter()
            .filter(|c| c.kind.eq_ignore_ascii_case("superpause"));
        found.extend(pauses.filter_map(|c| anim.frames.get(flash(c, anim)?)));
    }
    found
}

fn braced(d: &CharDef, frame: &AnimFrame) -> Option<f32> {
    let idle_frame = d.anims.get(&0)?.frames.first()?;
    let idle = d.sprites.get(&(idle_frame.group, idle_frame.index))?;
    let body = d.sprites.get(&(frame.group, frame.index))?;
    let tall = body.height / idle.height.max(1.0);
    let feet = (body.height - body.axis_y + frame.y) - (idle.height - idle.axis_y + idle_frame.y);
    if !frame.clsn1.is_empty() || !HEIGHT.contains(&tall) || feet.abs() > idle.height * FEET_SLACK {
        return None;
    }
    let (behind, ahead) = (body.axis_x - frame.x, body.width - body.axis_x + frame.x);
    let balance = behind.min(ahead).max(0.0) / behind.max(ahead).max(1.0);
    let spread = body.width / body.height.max(1.0);
    Some(balance - (spread - WIDE).abs() * WIDE_WEIGHT - (tall - BRACED_HEIGHT).abs())
}

fn trembling(frame: &AnimFrame, step: f32) -> Animation {
    let still = AnimFrame {
        time: TREMBLE_TICKS,
        clsn1: vec![],
        ..frame.clone()
    };
    let pushed = AnimFrame {
        x: still.x + step,
        ..still.clone()
    };
    let mut anim = Animation {
        id: 0,
        frames: vec![still, pushed],
        loop_start: 0,
        total_time: 0,
    };
    anim.compute_total();
    anim
}

fn best(d: &CharDef, states: Range<i32>) -> Option<&AnimFrame> {
    let scored = flashes(d, states)
        .into_iter()
        .filter_map(|frame| Some((braced(d, frame)?, frame)));
    scored
        .reduce(|kept, next| if next.0 > kept.0 { next } else { kept })
        .map(|(_, frame)| frame)
}

pub(super) fn add_charge_pose(d: &mut CharDef, no: i32) -> bool {
    let pose =
        best(d, FIRST_MOVE_STATE..OVERLAY_BLOCK).or_else(|| best(d, OVERLAY_BLOCK..i32::MAX));
    let Some(frame) = pose else { return false };
    let tall = d
        .sprites
        .get(&(frame.group, frame.index))
        .map_or(0.0, |sprite| sprite.height);
    let mut anim = trembling(frame, (tall * TREMBLE_SHARE).max(1.0));
    anim.id = no;
    d.anims.insert(no, anim);
    true
}

#[cfg(test)]
mod tests;
