use super::*;
use crate::chardef::FormInfo;

const LINKED_RANK: u8 = 3;
const OWN_RANK: u8 = 6;

pub(super) fn entered_link(def: &CharDef, entered: u8) -> Option<&FormInfo> {
    def.forms
        .get((entered as usize).checked_sub(1)?)
        .filter(|form| form.target.is_some())
}

impl Fighter {
    pub(crate) fn script_form_as(&self, form: u8) -> u8 {
        entered_link(&self.base_def, form).map_or(form, |link| link.target_form)
    }

    pub fn script_form(&self) -> u8 {
        self.script_form_as(self.form)
    }

    pub(super) fn form_rank(&self) -> u8 {
        self.form
            .min(if entered_link(&self.base_def, self.form).is_some() {
                LINKED_RANK
            } else {
                OWN_RANK
            })
    }

    pub(crate) fn linked_attack(&self) -> f32 {
        entered_link(&self.base_def, self.form).map_or(1.0, |link| link.attack)
    }

    pub(super) fn put_on(&mut self, body: Arc<CharDef>) {
        if Arc::ptr_eq(&self.def, &body) {
            return;
        }
        let strength = self.base_attack() * self.script_attack;
        self.def = body;
        self.attack_mul = if strength == 0.0 {
            self.base_attack() * self.linked_attack()
        } else {
            self.attack_mul * self.base_attack() / strength
        };
        self.script_attack = 1.0;
        self.lscl = self.def.units();
        self.size_overrides.clear();
        self.anim_def = self.def.clone();
    }

    fn forget_scripted_state(&mut self) {
        self.vars = [0; 60];
        self.fvars = [0.0; 40];
        self.sysvars = [0; 5];
        self.sysfvars = [0.0; 5];
        self.remap.clear();
        self.sprite_remap.clear();
        self.sprite_transform = None;
        self.palfx = None;
        self.trans = None;
        self.after_image = None;
        self.asserted_commands.clear();
        self.clsn_mods.clear();
        self.hit_overrides = Default::default();
        self.not_hit_by = [None, None];
        self.hit_by = [None, None];
        self.hitdef = None;
        self.hitdef_active = false;
        self.angle = 0.0;
        self.angle_draw = false;
        self.draw_scale = [1.0, 1.0];
    }
}

impl Match {
    pub(super) fn leave_the_old_body_behind(&mut self, i: usize) {
        let root = self.fighters[i].id;
        self.fighters[i].forget_scripted_state();
        let helpers = self
            .fighters
            .iter()
            .filter(|f| f.is_helper && f.root == root)
            .map(|f| f.id)
            .collect::<Vec<_>>();
        self.explods
            .retain(|explod| explod.owner != root && !helpers.contains(&explod.owner));
        for helper in helpers {
            if let Some(at) = self.idx(helper) {
                self.destroy_helper(at);
            }
        }
    }
}
