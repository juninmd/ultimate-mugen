use ume_engine::chardef::{CharDef, Controller};
use ume_engine::expr::{Expr, Node};
use ume_engine::taunt::is_taunt;

fn asks(node: &Node, buttons: &[String]) -> bool {
    match node {
        Node::CmpStr {
            name,
            neg: false,
            values,
        } => {
            name == "command"
                && values.iter().any(|value| {
                    buttons
                        .iter()
                        .any(|button| button.eq_ignore_ascii_case(value))
                })
        }
        Node::Bin(_, a, b) => asks(a, buttons) || asks(b, buttons),
        Node::Un(_, a) => asks(a, buttons),
        _ => false,
    }
}

fn keep_other_triggers(route: &mut Controller, buttons: &[String]) -> bool {
    let pressed = |group: &[Expr]| group.iter().any(|trigger| asks(&trigger.node, buttons));
    if pressed(&route.trigger_all) {
        return false;
    }
    route.triggers.retain(|group| !pressed(group));
    !route.triggers.is_empty()
}

pub(super) fn free_from_taunts(buttons: &[String], d: &mut CharDef) {
    if let Some(routes) = d.states.get_mut(&-1) {
        routes
            .controllers
            .retain_mut(|route| !is_taunt(route) || keep_other_triggers(route, buttons));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::cns::parse_states;

    fn routes(cns: &str) -> usize {
        let mut d = CharDef::empty("teaser");
        parse_states(&format!("[Statedef -1]\n{cns}"), &mut d.states, true);
        free_from_taunts(&["start".into()], &mut d);
        d.states[&-1]
            .controllers
            .iter()
            .map(|route| route.triggers.len())
            .sum()
    }

    #[test]
    fn the_charge_button_no_longer_taunts() {
        assert_eq!(routes("[State -1, Taunt]\ntype = ChangeState\nvalue = 195\ntriggerall = command = \"start\"\ntrigger1 = ctrl\n"), 0);
    }

    #[test]
    fn a_taunt_on_another_command_stays() {
        assert_eq!(routes("[State -1, Taunt]\ntype = ChangeState\nvalue = 195\ntrigger1 = command = \"start\"\ntrigger2 = command = \"abc\"\n"), 1);
    }

    #[test]
    fn a_move_of_the_charge_button_that_is_no_taunt_stays() {
        assert_eq!(routes("[State -1, Dodge]\ntype = ChangeState\nvalue = 710\ntrigger1 = command = \"start\"\n"), 1);
    }
}
