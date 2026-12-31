use crate::expr::Node;
use crate::fighter::Fighter;

const GET_HIT_STATES: std::ops::Range<i32> = 5000..5100;

impl Node {
    fn reads_height(&self) -> bool {
        match self {
            Node::Trig {
                name, args, comp, ..
            } => name == "pos" && *comp == Some('y') || args.iter().any(Node::reads_height),
            Node::Bin(_, a, b) => a.reads_height() || b.reads_height(),
            Node::Un(_, a) | Node::Redir { e: a, .. } | Node::Assign { v: a, .. } => {
                a.reads_height()
            }
            Node::Interval { a, lo, hi, .. } => {
                a.reads_height() || lo.reads_height() || hi.reads_height()
            }
            Node::Special { a, b, .. } => {
                a.reads_height() || b.as_ref().is_some_and(|b| b.reads_height())
            }
            Node::Num(..) | Node::CmpStr { .. } => false,
        }
    }
}

impl Fighter {
    pub(crate) fn lands_by_script(&self) -> bool {
        self.st_def.rules().script_landing
            && self.st_def.states.get(&self.state_no).is_some_and(|s| {
                s.controllers
                    .iter()
                    .filter(|c| matches!(c.kind.as_str(), "selfstate" | "changestate"))
                    .any(|c| {
                        c.trigger_all
                            .iter()
                            .chain(c.triggers.iter().flatten())
                            .any(|e| e.node.reads_height())
                    })
            })
    }

    pub(crate) fn effective_physics(&self) -> char {
        let falls_anyway = self.physics == 'N' && self.move_type == 'H' && self.state_type == 'A';
        let scripted_victim =
            self.st_def.rules().script_landing && !GET_HIT_STATES.contains(&self.state_no);
        if falls_anyway && !scripted_victim {
            'A'
        } else {
            self.physics
        }
    }
}
