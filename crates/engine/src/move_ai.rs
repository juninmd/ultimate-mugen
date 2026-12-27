use crate::chardef::{CharDef, Controller, MoveInfo, StateDef};
use crate::expr::Node;
use crate::move_states::{command_controllers, names_command};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tri {
    Yes,
    No,
    Maybe,
}

fn negate(t: Tri) -> Tri {
    match t {
        Tri::Yes => Tri::No,
        Tri::No => Tri::Yes,
        Tri::Maybe => Tri::Maybe,
    }
}

fn and(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::No, _) | (_, Tri::No) => Tri::No,
        (Tri::Yes, Tri::Yes) => Tri::Yes,
        _ => Tri::Maybe,
    }
}

fn or(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::Yes, _) | (_, Tri::Yes) => Tri::Yes,
        (Tri::No, Tri::No) => Tri::No,
        _ => Tri::Maybe,
    }
}

fn number(n: &Node) -> Option<f64> {
    match n {
        Node::Num(v, _) => Some(*v),
        Node::Un("-", a) => number(a).map(|v| -v),
        _ => None,
    }
}

fn var_index(n: &Node) -> Option<i32> {
    match n {
        Node::Num(v, _) if v.fract() == 0.0 => Some(*v as i32),
        _ => None,
    }
}

fn is_ai_clock(n: &Node) -> bool {
    match n {
        Node::Trig { name, args, .. } if name == "ailevel" => true,
        Node::Trig { name, args, .. } if name == "var" || name == "sysvar" => {
            args.first().and_then(var_index) == Some(59)
        }
        Node::Redir { e, .. } => is_ai_clock(e),
        _ => false,
    }
}

fn clock_inner(n: &Node) -> Option<&Node> {
    match n {
        Node::Redir { e, .. } => clock_inner(e),
        _ => Some(n),
    }
}

fn compare(op: &str, a: f64, b: f64) -> bool {
    match op {
        "=" => a == b,
        "!=" => a != b,
        "<" => a < b,
        "<=" => a <= b,
        ">" => a > b,
        ">=" => a >= b,
        _ => false,
    }
}

fn eval_human(n: &Node) -> Tri {
    match n {
        Node::Num(v, _) => {
            if *v != 0.0 {
                Tri::Yes
            } else {
                Tri::No
            }
        }
        Node::Un("!", a) => negate(eval_human(a)),
        Node::Un(_, _) => Tri::Maybe,
        Node::Bin("&&", a, b) => and(eval_human(a), eval_human(b)),
        Node::Bin("||", a, b) => or(eval_human(a), eval_human(b)),
        Node::Bin(op @ ("=" | "!=" | "<" | "<=" | ">" | ">="), a, b) => {
            let a_clock = is_ai_clock(clock_inner(a).unwrap_or(a));
            let b_clock = is_ai_clock(clock_inner(b).unwrap_or(b));
            match (a_clock, b_clock, number(a), number(b)) {
                (true, false, _, Some(v)) => {
                    if compare(op, 0.0, v) {
                        Tri::Yes
                    } else {
                        Tri::No
                    }
                }
                (false, true, Some(v), _) => {
                    if compare(op, v, 0.0) {
                        Tri::Yes
                    } else {
                        Tri::No
                    }
                }
                (true, true, _, _) => {
                    if compare(op, 0.0, 0.0) {
                        Tri::Yes
                    } else {
                        Tri::No
                    }
                }
                (false, false, Some(x), Some(y)) => {
                    if compare(op, x, y) {
                        Tri::Yes
                    } else {
                        Tri::No
                    }
                }
                _ => Tri::Maybe,
            }
        }
        Node::Bin(_, _, _) => Tri::Maybe,
        Node::Trig { name, args, .. } if name == "ailevel" => Tri::No,
        Node::Trig { name, args, .. } if name == "var" || name == "sysvar" => {
            if args.first().and_then(var_index) == Some(59) {
                Tri::No
            } else {
                Tri::Maybe
            }
        }
        Node::Redir { e, .. } => eval_human(e),
        _ => Tri::Maybe,
    }
}

fn mentions_ai(n: &Node) -> bool {
    match n {
        Node::Un(_, a) => mentions_ai(a),
        Node::Bin(_, a, b) => mentions_ai(a) || mentions_ai(b),
        Node::Redir { e, .. } => mentions_ai(e),
        Node::Trig { name, args, .. } => {
            name == "ailevel"
                || ((name == "var" || name == "sysvar")
                    && args.first().and_then(var_index) == Some(59))
                || args.iter().any(mentions_ai)
        }
        _ => false,
    }
}

fn all_human(exprs: &[crate::expr::Expr]) -> bool {
    exprs.iter().all(|e| eval_human(&e.node) != Tri::No)
}

fn controller_human_possible(c: &Controller) -> bool {
    if !all_human(&c.trigger_all) {
        return false;
    }
    if c.triggers.is_empty() {
        return true;
    }
    c.triggers
        .iter()
        .any(|group| group.iter().any(|e| eval_human(&e.node) != Tri::No))
}

fn controller_mentions_ai(c: &Controller) -> bool {
    c.trigger_all
        .iter()
        .chain(c.triggers.iter().flatten())
        .any(|e| mentions_ai(&e.node))
}

pub fn looks_ai_name(text: &str) -> bool {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .any(|t| {
            t == "ai"
                || t == "cpu"
                || t == "ia"
                || (t.starts_with("ai") && t[2..].chars().all(|c| c.is_ascii_digit()))
                || (t.starts_with("cpu") && t[3..].chars().all(|c| c.is_ascii_digit()))
        })
}

pub(crate) fn command_referenced(states: &HashMap<i32, StateDef>, command: &str) -> bool {
    states
        .values()
        .filter(|sd| sd.id < 0)
        .any(|sd| sd.controllers.iter().any(|c| names_command(c, command)))
}

pub fn is_ai_only(def: &CharDef, mv: &MoveInfo) -> bool {
    let named = looks_ai_name(&mv.name) || looks_ai_name(&mv.command);
    let refs = command_controllers(def, &mv.command);
    if refs.is_empty() {
        return named;
    }
    if refs
        .iter()
        .any(|(state, c)| *state < 0 && controller_human_possible(c))
    {
        return false;
    }
    if refs.iter().any(|(_, c)| controller_mentions_ai(c)) {
        return true;
    }
    true
}

#[cfg(test)]
#[path = "move_ai_tests.rs"]
mod tests;
