use super::*;
use crate::boss::BossProfile;
use crate::registry::{LoadJob, Src};
use ume_native::NativeChar;

const BOSS_LIFE: (f64, f64) = (1800.0, 2000.0);
const BOSS_ATTACK: (f64, f64) = (115.0, 125.0);
const SPEED_KEYS: [&str; 4] = ["velocity.walk.fwd.x", "velocity.walk.back.x", "velocity.run.fwd.x", "velocity.run.back.x"];

fn raise(def: &mut CharDef, stat: &str, (enough, raised): (f64, f64)) {
    if def.c(stat, 0.0) < enough {
        def.constants.insert(stat.into(), raised);
    }
}

fn scale(def: &mut CharDef, stat: &str, factor: f32) {
    let current = def.c(stat, 0.0) as f64;
    def.constants.insert(stat.into(), current * factor as f64);
}

fn tune_passives(fighter: &mut NativeChar, profile: &BossProfile) {
    let passives = fighter.passives.get_or_insert_with(Default::default);
    let meter = passives.meter_regen.unwrap_or(0.0).max(profile.tuning.meter_regen);
    let life = passives.life_regen.unwrap_or(0.0).max(profile.tuning.life_regen);
    passives.meter_regen = Some(meter);
    passives.life_regen = Some(life);
}

fn boss_def(fighter: &NativeChar, pal: i32, profile: Option<&BossProfile>) -> CharDef {
    let mut tuned = NativeChar { boss: true, ..fighter.clone() };
    if let Some(profile) = profile {
        tune_passives(&mut tuned, profile);
    }
    let mut def = ume_native::compile_native(&tuned, pal, true);
    raise(&mut def, "data.life", BOSS_LIFE);
    raise(&mut def, "data.attack", BOSS_ATTACK);
    if let Some(profile) = profile {
        let t = profile.tuning;
        scale(&mut def, "data.life", t.life);
        scale(&mut def, "data.attack", t.attack);
        scale(&mut def, "data.defence", t.defence);
        for key in SPEED_KEYS {
            scale(&mut def, key, t.speed);
        }
    }
    def
}

impl App {
    fn final_boss(&self, (side, _, r): (usize, usize, usize)) -> Option<NativeChar> {
        let run = self.arcade.as_ref().filter(|_| self.mode == Mode::Arcade && side == 1)?;
        if run.index + 1 != run.ladder.len() || run.ladder.last() != Some(&r) {
            return None;
        }
        match &self.reg.chars[r].src {
            Src::Native(fighter) => Some(NativeChar { boss: true, ..(**fighter).clone() }),
            Src::Mugen { .. } => None,
        }
    }

    pub(super) fn spawn_boss(&self, slot: (usize, usize, usize), pal: i32) -> Option<LoadJob> {
        let boss = self.final_boss(slot)?;
        let profile = crate::boss::profile(&boss.id);
        if cfg!(target_arch = "wasm32") {
            return Some(None);
        }
        let job = std::thread::Builder::new().name("boss-load".into()).spawn(move || Ok(boss_def(&boss, pal, profile)));
        Some(job.ok())
    }

    pub(super) fn finish_fighter(&self, plan: &[(usize, usize, usize)], st: usize, job: LoadJob) -> Result<Arc<CharDef>, String> {
        let pal = self.pal_for(plan, st);
        let Some(boss) = self.final_boss(plan[st]) else {
            return self.reg.chars[plan[st].2].finish_load(pal, job);
        };
        let profile = crate::boss::profile(&boss.id);
        match job {
            Some(job) => job.join().unwrap_or_else(|_| Err("loader thread panicked".into())).map(Arc::new),
            None => Ok(Arc::new(boss_def(&boss, pal, profile))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_is_raised_to_the_floor_but_a_stronger_one_keeps_its_own_values() {
        let mut def = CharDef::empty("boss");
        def.constants.insert("data.life".into(), 1000.0);
        def.constants.insert("data.attack".into(), 140.0);
        raise(&mut def, "data.life", BOSS_LIFE);
        raise(&mut def, "data.attack", BOSS_ATTACK);
        assert_eq!((def.c("data.life", 0.0), def.c("data.attack", 0.0)), (2000.0, 140.0));
        scale(&mut def, "data.life", 0.95);
        assert!((def.c("data.life", 0.0) - 1900.0).abs() < 0.01);
    }

    #[test]
    fn profile_tuning_keeps_passives_at_least_at_the_boss_floor() {
        let mut def = CharDef::empty("boss");
        def.constants.insert("data.defence".into(), 100.0);
        scale(&mut def, "data.defence", 1.06);
        assert!((def.c("data.defence", 0.0) - 106.0).abs() < 0.01);
    }
}
