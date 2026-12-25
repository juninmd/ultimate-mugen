use super::*;
use crate::form_wheel::{Choice, Reach};

impl Match {
    pub(super) fn grant_wheel_wish(&mut self, i: usize) -> bool {
        let f = &self.fighters[i];
        let Some((choice, _)) = f.wheel.wish else { return false };
        let option = (0..f.wheel_slots()).filter_map(|slot| f.wheel_option(slot)).find(|option| option.choice == choice);
        let Some(option) = option.filter(|option| option.reach == Reach::Ready) else {
            self.fighters[i].wheel.wish = None;
            return false;
        };
        let granted = match choice {
            Choice::Form(form) if form < f.form => self.calm_down_to(i, form),
            Choice::Form(form) => self.awaken_into(i, form, option.cost),
            Choice::Potential | Choice::Fury => self.try_potential(i),
        };
        if granted {
            self.fighters[i].wheel.wish = None;
        }
        granted
    }

    fn calm_down_to(&mut self, i: usize, form: u8) -> bool {
        let f = &mut self.fighters[i];
        if !f.ctrl || f.state_type == 'A' {
            return false;
        }
        let worn = f.def.clone();
        f.revert_form();
        if form > 0 {
            self.wear_form(i, form);
        }
        let own = self.fighters[i].def.clone();
        if !Arc::ptr_eq(&worn, &own) {
            self.change_state(i, 0, own);
            self.fighters[i].ctrl = true;
        }
        true
    }
}
