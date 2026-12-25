use super::*;
use crate::registry::{LoadJob, Src};
use ume_native::NativeChar;

const BOSS_LIFE: (f64, f64) = (1800.0, 2000.0);
const BOSS_ATTACK: (f64, f64) = (115.0, 125.0);

fn raise(def: &mut CharDef, stat: &str, (enough, raised): (f64, f64)) {
    if def.c(stat, 0.0) < enough {
        def.constants.insert(stat.into(), raised);
    }
}

fn boss_def(fighter: &NativeChar, pal: i32) -> CharDef {
    let mut def = ume_native::compile_native(fighter, pal, true);
    raise(&mut def, "data.life", BOSS_LIFE);
    raise(&mut def, "data.attack", BOSS_ATTACK);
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
        if cfg!(target_arch = "wasm32") {
            return Some(None);
        }
        let job = std::thread::Builder::new().name("boss-load".into()).spawn(move || Ok(boss_def(&boss, pal)));
        Some(job.ok())
    }

    pub(super) fn finish_fighter(&self, plan: &[(usize, usize, usize)], st: usize, job: LoadJob) -> Result<Arc<CharDef>, String> {
        let pal = self.pal_for(plan, st);
        let Some(boss) = self.final_boss(plan[st]) else {
            return self.reg.chars[plan[st].2].finish_load(pal, job);
        };
        match job {
            Some(job) => job.join().unwrap_or_else(|_| Err("loader thread panicked".into())).map(Arc::new),
            None => Ok(Arc::new(boss_def(&boss, pal))),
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
    }
}
