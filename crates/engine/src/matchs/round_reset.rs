use super::*;

impl Match {
    pub(super) fn reset_fighter_for_round(&mut self, i: usize, pos: V2, facing: f32, first: bool) {
        {
            let f = &mut self.fighters[i];
            f.destroyed = false;
            f.pos = pos;
            f.vel = V2::default();
            f.ground_level = 0.0;
            f.facing = facing;
            f.life = f.life_max;
            f.alive = true;
            f.revert_form();
            f.reset_passive_for_round();
            f.reset_potential();
            f.wheel = Default::default();
            if first { f.power = 0.0; }
            f.hit_pause = 0;
            f.hit_shake = 0;
            f.targets.clear();
            f.bind = None;
            f.hitdef_active = false;
            f.ctrl = false;
            f.pos_freeze = false;
            f.asserts = 0;
            f.st_def = f.def.clone();
            f.anim_def = f.def.clone();
            f.state_giver = None;
            f.ghv = GetHitVars::default();
            f.sysvars = [0; 5];
            f.sysfvars = [0.0; 5];
            let int_persist = ["data.intpersistindex", "intpersistindex"].iter().find_map(|k| f.def.constants.get(*k).copied()).unwrap_or(60.0).clamp(0.0, 60.0) as usize;
            for v in &mut f.vars[..int_persist] { *v = 0; }
            let float_persist = ["data.floatpersistindex", "floatpersistindex"].iter().find_map(|k| f.def.constants.get(*k).copied()).unwrap_or(40.0).clamp(0.0, 40.0) as usize;
            for v in &mut f.fvars[..float_persist] { *v = 0.0; }
            f.sprite_remap.clear();
            f.sprite_transform = None;
            f.after_image = None;
            f.palfx = None;
            f.trans = None;
            f.remap.clear();
            f.angle = 0.0;
            f.angle_draw = false;
            f.draw_scale = [1.0, 1.0];
            f.unhittable = 0;
            f.hit_overridden_at = 0;
            f.no_ctrl_ticks = 0;
            f.air_jumps = 0;
            f.air_dashes = 0;
            f.juggle_ledger.clear();
            f.clsn_mods.clear();
            f.not_hit_by = [None, None];
            f.hit_by = [None, None];
            f.hit_overrides = Default::default();
            f.hitdef = None;
            f.spr_priority = 0;
            f.last_hit_by = None;
        }
        crate::ikemen::life::reset_for_round(self, i);
        let d = self.fighters[i].def.clone();
        self.change_state(i, 5900, d);
        let f = &mut self.fighters[i];
        f.pos = pos;
        f.vel = V2::default();
        f.ground_level = 0.0;
        f.facing = facing;
        f.ctrl = false;
        f.change_anim_own(0, 1);
    }
}
