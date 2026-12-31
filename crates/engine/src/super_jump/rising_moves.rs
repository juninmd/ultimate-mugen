use crate::chardef::CharDef;
use crate::commands::CommandDef;
use crate::input::k;

fn rises_into_a_button(command: &CommandDef) -> bool {
    let [.., low, high, button] = command.steps.as_slice() else {
        return false;
    };
    low.dir & k::D != 0 && high.dir & k::U != 0 && high.btns == 0 && button.btns != 0
}

pub(super) fn owned_by(def: &CharDef) -> bool {
    def.commands.iter().any(rises_into_a_button)
}
