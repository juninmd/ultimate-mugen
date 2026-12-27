use crate::chardef::{CharDef, Controller, Param, StateDef};
use crate::expr::Node;

pub(crate) const GENERIC_ANIMS: &[i32] = &[
    0, 5, 6, 10, 11, 12, 20, 21, 40, 41, 42, 43, 44, 47, 50, 51, 52, 100, 101, 102, 103, 105, 106,
    120, 121, 122, 130, 131, 132, 140, 141, 142, 150, 151, 152, 170, 180, 190, 191, 192, 193, 194,
    195, 999, 9999,
];

pub(crate) fn is_generic_anim(id: i32) -> bool {
    GENERIC_ANIMS.contains(&id)
}

fn command_leaf(n: &Node, command: &str) -> bool {
    match n {
        Node::CmpStr {
            name,
            neg: false,
            values,
        } => {
            name.eq_ignore_ascii_case("command")
                && values.iter().any(|v| v.eq_ignore_ascii_case(command))
        }
        Node::Bin(_, a, b) => command_leaf(a, command) || command_leaf(b, command),
        Node::Un(_, a) => command_leaf(a, command),
        _ => false,
    }
}

pub(crate) fn names_command(c: &Controller, command: &str) -> bool {
    c.trigger_all
        .iter()
        .chain(c.triggers.iter().flatten())
        .any(|e| command_leaf(&e.node, command))
}

fn any_command_leaf(n: &Node) -> bool {
    match n {
        Node::CmpStr { name, .. } => name.eq_ignore_ascii_case("command"),
        Node::Bin(_, a, b) => any_command_leaf(a) || any_command_leaf(b),
        Node::Un(_, a) => any_command_leaf(a),
        Node::Redir { e, .. } => any_command_leaf(e),
        _ => false,
    }
}

pub(crate) fn mentions_any_command(c: &Controller) -> bool {
    c.trigger_all
        .iter()
        .chain(c.triggers.iter().flatten())
        .any(|e| any_command_leaf(&e.node))
}

pub(crate) fn command_controllers<'a>(
    def: &'a CharDef,
    command: &str,
) -> Vec<(i32, &'a Controller)> {
    let mut ids: Vec<i32> = def.states.keys().copied().filter(|id| *id < 0).collect();
    ids.sort_by_key(|id| (id != &-1, *id));
    let mut out = Vec::new();
    for id in ids {
        if let Some(sd) = def.states.get(&id) {
            for c in &sd.controllers {
                if names_command(c, command) {
                    out.push((id, c));
                }
            }
        }
    }
    out
}

pub(crate) fn anim_value(n: &Node) -> Option<i32> {
    match n {
        Node::Num(v, _) if v.fract() == 0.0 && *v >= 0.0 && *v <= i32::MAX as f64 => {
            Some(*v as i32)
        }
        Node::Un("-", a) => anim_value(a).map(|v| -v),
        Node::Bin("+" | "-", a, b) => anim_value(a).or_else(|| anim_value(b)),
        Node::Trig { name, args, .. } if name == "ifelse" => args
            .get(1)
            .and_then(anim_value)
            .or_else(|| args.get(2).and_then(anim_value)),
        _ => None,
    }
}

pub(crate) fn param_id(p: &Param) -> Option<i32> {
    p.exprs.first().and_then(|e| anim_value(&e.node))
}

pub(crate) fn state_header_anim(sd: &StateDef) -> Option<i32> {
    sd.param("anim").and_then(param_id)
}

pub(crate) fn change_anims(sd: &StateDef) -> Vec<i32> {
    sd.controllers
        .iter()
        .filter(|c| c.kind == "changeanim" || c.kind == "changeanim2")
        .filter_map(|c| c.param("value").and_then(param_id))
        .filter(|id| *id >= 0)
        .collect()
}

pub(crate) fn state_helpers(sd: &StateDef) -> Vec<(Option<i32>, Option<String>)> {
    sd.controllers
        .iter()
        .filter(|c| c.kind == "helper")
        .map(|c| {
            let state = c.param("stateno").and_then(param_id);
            let name = c
                .raw("name")
                .map(|raw| raw.trim().trim_matches('"').to_string());
            (state, name)
        })
        .collect()
}

pub(crate) fn state_projectile_anims(sd: &StateDef) -> Vec<i32> {
    sd.controllers
        .iter()
        .filter(|c| c.kind == "projectile")
        .filter_map(|c| c.param("projanim").and_then(param_id))
        .filter(|id| *id >= 0)
        .collect()
}

pub(crate) fn state_change_targets(sd: &StateDef) -> Vec<i32> {
    sd.controllers
        .iter()
        .filter(|c| c.kind == "changestate" && !mentions_any_command(c))
        .filter_map(|c| c.param("value").and_then(param_id))
        .filter(|id| *id >= 0)
        .collect()
}

pub(crate) fn command_states(def: &CharDef, command: &str) -> Vec<i32> {
    let mut out = Vec::new();
    for (_, c) in command_controllers(def, command) {
        if c.kind == "changestate" {
            if let Some(id) = c.param("value").and_then(param_id).filter(|id| *id >= 0) {
                if !out.contains(&id) {
                    out.push(id);
                }
            }
        }
    }
    out
}

pub(crate) fn move_roots(def: &CharDef, mv: &crate::chardef::MoveInfo) -> Vec<i32> {
    if mv.state >= 0 {
        vec![mv.state]
    } else {
        command_states(def, &mv.command)
    }
}

pub(crate) fn hit_attr(controller: &Controller) -> Option<String> {
    controller
        .raw("attr")
        .map(|s| s.trim().to_ascii_uppercase())
}

pub(crate) fn projectile_attr(attr: &str) -> bool {
    match attr.split(',').nth(1) {
        Some(second) => second.trim().bytes().any(|b| b == b'P'),
        None => attr.trim().bytes().any(|b| b == b'P'),
    }
}

pub(crate) fn state_uses_projectile(sd: &StateDef) -> bool {
    sd.controllers.iter().any(|c| {
        c.kind == "projectile"
            || (c.kind == "hitdef" && hit_attr(c).is_some_and(|a| projectile_attr(&a)))
    })
}
