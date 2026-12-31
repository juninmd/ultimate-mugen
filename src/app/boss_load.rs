use super::*;
use crate::boss::ascents::{missing_forms, trial_form};
use crate::boss::BossProfile;
use crate::registry::{LoadJob, Src};
use ume_engine::matchs::Rite;
use ume_native::extra_forms::{add_forms, own_forms};
use ume_native::NativeChar;

const BOSS_LIFE: (f64, f64) = (1800.0, 2000.0);
const BOSS_ATTACK: (f64, f64) = (115.0, 125.0);
const SPEED_KEYS: [&str; 4] = [
    "velocity.walk.fwd.x",
    "velocity.walk.back.x",
    "velocity.run.fwd.x",
    "velocity.run.back.x",
];

struct FinalBoss {
    fighter: Arc<NativeChar>,
    last_phase: bool,
    rite: Option<Rite>,
}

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
    let meter = passives
        .meter_regen
        .unwrap_or(0.0)
        .max(profile.tuning.meter_regen);
    let life = passives
        .life_regen
        .unwrap_or(0.0)
        .max(profile.tuning.life_regen);
    passives.meter_regen = Some(meter);
    passives.life_regen = Some(life);
}

fn with_every_form(fighter: &NativeChar) -> NativeChar {
    let mut full = fighter.clone();
    add_forms(&mut full, &missing_forms(&fighter.id, own_forms(fighter)));
    full
}

fn raise_the_trial(fighter: &mut NativeChar, rite: Rite) {
    let (form, element) = trial_form(rite);
    add_forms(fighter, &[form]);
    let forms = fighter
        .abilities
        .as_mut()
        .map(|abilities| &mut abilities.forms);
    if let Some(look) = forms
        .and_then(|forms| forms.last_mut())
        .and_then(|form| form.awakening.as_mut())
    {
        look.element = Some(element.into());
    }
}

fn boss_def(boss: &FinalBoss, pal: i32) -> CharDef {
    let mut tuned = with_every_form(&boss.fighter);
    if let Some(rite) = boss.rite {
        raise_the_trial(&mut tuned, rite);
    }
    if !boss.last_phase {
        return ume_native::compile_native(&tuned, pal, true);
    }
    let profile = crate::boss::profile(&tuned.id);
    tuned.boss = true;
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
    fn final_boss(&self, (side, _, r): (usize, usize, usize)) -> Option<FinalBoss> {
        let run = self
            .arcade
            .as_ref()
            .filter(|_| self.mode == Mode::Arcade && side == 1)?;
        if self.arcade_boss_phase() == 0 || run.ladder.get(run.index) != Some(&r) {
            return None;
        }
        match &self.reg.chars[r].src {
            Src::Native(fighter) => {
                let rite = self.boss_rite();
                let last_phase =
                    rite.is_some() || run.index + 1 + self.rite_rungs(r) >= run.ladder.len();
                Some(FinalBoss {
                    fighter: fighter.clone(),
                    last_phase,
                    rite,
                })
            }
            Src::Mugen { .. } => None,
        }
    }

    pub(super) fn spawn_boss(&self, slot: (usize, usize, usize), pal: i32) -> Option<LoadJob> {
        let boss = self.final_boss(slot)?;
        if cfg!(target_arch = "wasm32") {
            return Some(None);
        }
        let job = std::thread::Builder::new()
            .name("boss-load".into())
            .spawn(move || Ok(boss_def(&boss, pal)));
        Some(job.ok())
    }

    pub(super) fn finish_fighter(
        &self,
        plan: &[(usize, usize, usize)],
        st: usize,
        job: LoadJob,
    ) -> Result<Arc<CharDef>, String> {
        let pal = self.pal_for(plan, st);
        let Some(boss) = self.final_boss(plan[st]) else {
            return self.reg.chars[plan[st].2].finish_load(pal, job);
        };
        let def = match job {
            Some(job) => job
                .join()
                .unwrap_or_else(|_| Err("loader thread panicked".into())),
            None => Ok(boss_def(&boss, pal)),
        };
        if boss.last_phase {
            def
        } else {
            self.reg.chars[plan[st].2].tuned(def)
        }
        .map(Arc::new)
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
        assert_eq!(
            (def.c("data.life", 0.0), def.c("data.attack", 0.0)),
            (2000.0, 140.0)
        );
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

    #[cfg(fighters)]
    fn shipped(id: &str) -> FinalBoss {
        let path = format!("{}/assets/chars/{id}.json", env!("CARGO_MANIFEST_DIR"));
        FinalBoss {
            fighter: Arc::new(
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap(),
            ),
            last_phase: false,
            rite: None,
        }
    }

    #[cfg(fighters)]
    #[test]
    fn every_final_boss_gets_four_forms_with_their_own_look_and_keeps_its_stats() {
        use crate::boss::ascents::BOSS_FORMS;
        for id in crate::boss::FINAL_BOSSES {
            let boss = shipped(id);
            let own = own_forms(&boss.fighter);
            let plain = ume_native::compile_native(&boss.fighter, 0, false);
            let def = ume_native::compile_native(&with_every_form(&boss.fighter), 0, false);
            assert!(def.forms.len() >= BOSS_FORMS, "{id}: {}", def.forms.len());
            assert!(
                plain
                    .forms
                    .iter()
                    .zip(&def.forms)
                    .all(|(a, b)| a.name == b.name && a.attack == b.attack),
                "{id} keeps its own forms"
            );
            assert!(
                def.forms[own..]
                    .iter()
                    .all(|form| form.look.is_some() && !form.name.is_empty()),
                "{id}"
            );
            assert_eq!(plain.c("data.life", 0.0), def.c("data.life", 0.0), "{id}");
            assert_eq!(
                plain.movelist.len(),
                def.movelist.len(),
                "{id} keeps its move list"
            );
        }
    }

    #[cfg(fighters)]
    #[test]
    fn a_trial_is_one_more_form_and_only_the_last_rung_brings_it() {
        use ume_engine::awakening::Aura;
        for (id, rite, aura) in [
            ("oboro", Rite::Tempest, Aura::Wind),
            ("garan", Rite::Caldera, Aura::Fire),
            ("marlow", Rite::Deck, Aura::Water),
            ("valdric", Rite::Throne, Aura::Light),
            ("valdric", Rite::Court, Aura::Fire),
            ("sylene", Rite::Whiteout, Aura::Ice),
            ("shion", Rite::Moonless, Aura::Shadow),
            ("suzume", Rite::Mirage, Aura::Water),
            ("kaname", Rite::Toll, Aura::Earth),
            ("byakuren", Rite::Bloom, Aura::Wind),
        ] {
            let calm = boss_def(
                &FinalBoss {
                    last_phase: true,
                    ..shipped(id)
                },
                0,
            );
            let trial = boss_def(
                &FinalBoss {
                    last_phase: true,
                    rite: Some(rite),
                    ..shipped(id)
                },
                0,
            );
            assert_eq!(trial.forms.len(), calm.forms.len() + 1, "{id}");
            let last = trial.forms.last().unwrap();
            assert_eq!(last.look.map(|look| look.aura), Some(aura), "{id}");
            assert!(calm.forms.iter().all(|form| form.name != last.name), "{id}");
            assert_eq!(calm.c("data.life", 0.0), trial.c("data.life", 0.0), "{id}");
        }
    }
}
