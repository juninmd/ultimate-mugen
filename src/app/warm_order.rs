use std::collections::HashSet;
use std::sync::Arc;
use ume_engine::chardef::CharDef;

type Key = (i32, i32);

const PORTRAITS: [Key; 2] = [(9000, 0), (9000, 1)];

fn urgency(anim: i32) -> u8 {
    match anim {
        0..=159 => 0,
        200..=699 => 1,
        5000..=5210 => 2,
        1000..=2999 => 3,
        _ => 4,
    }
}

pub(super) fn keys_by_use(def: &CharDef) -> Vec<Key> {
    let mut anims: Vec<_> = def.anims.iter().collect();
    anims.sort_unstable_by_key(|(no, _)| (urgency(**no), **no));
    let mut seen = HashSet::new();
    PORTRAITS
        .into_iter()
        .chain(
            anims
                .into_iter()
                .flat_map(|(_, anim)| anim.frames.iter().map(|f| (f.group, f.index))),
        )
        .filter(|key| {
            def.sprites.get(key).is_some_and(|sprite| {
                !sprite
                    .image
                    .as_ref()
                    .is_some_and(|image| image.is_pending())
            })
        })
        .filter(|key| seen.insert(*key))
        .collect()
}

pub struct WarmJob {
    pub def: Arc<CharDef>,
    pub keys: Vec<Key>,
    pub at: usize,
}

#[derive(Default)]
pub struct Warm {
    pub jobs: Vec<WarmJob>,
    turn: usize,
}

impl Warm {
    pub fn new(fighters: Vec<Arc<CharDef>>) -> Self {
        let jobs = fighters
            .into_iter()
            .map(|def| WarmJob {
                keys: keys_by_use(&def),
                def,
                at: 0,
            })
            .collect();
        Warm { jobs, turn: 0 }
    }

    pub fn next_turn(&mut self) -> Option<&mut WarmJob> {
        let count = self.jobs.len();
        let pick = (0..count)
            .map(|k| (self.turn + k) % count)
            .find(|&k| self.jobs[k].at < self.jobs[k].keys.len())?;
        self.turn = pick + 1;
        self.jobs.get_mut(pick)
    }

    pub fn progress(&self) -> f32 {
        let (done, total) = self.jobs.iter().fold((0, 0), |(done, total), job| {
            (done + job.at, total + job.keys.len())
        });
        if total == 0 {
            1.0
        } else {
            (done as f32 / total as f32).clamp(0.0, 1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::chardef::Sprite;
    use ume_formats::air::parse_air;

    fn fighter(id: &str, air: &str) -> Arc<CharDef> {
        let mut def = CharDef::empty(id);
        def.anims = parse_air(air);
        for key in [(0, 0), (200, 0), (3000, 0), (5000, 0), (7777, 0), (9000, 1)] {
            def.sprites.insert(
                key,
                Sprite {
                    image: None,
                    width: 1.0,
                    height: 1.0,
                    axis_x: 0.0,
                    axis_y: 0.0,
                    scale: 1.0,
                },
            );
        }
        Arc::new(def)
    }

    const AIR: &str = "[Begin Action 3000]\n3000,0, 0,0, 1\n[Begin Action 5000]\n5000,0, 0,0, 1\n[Begin Action 200]\n0,0, 0,0, 1\n200,0, 0,0, 1\n[Begin Action 0]\n0,0, 0,0, 1\n55,5, 0,0, 1\n";

    #[test]
    fn the_stance_and_the_normals_are_ready_before_the_supers_and_undrawn_art_is_left_out() {
        let keys = keys_by_use(&fighter("one", AIR));
        assert_eq!(keys, [(9000, 1), (0, 0), (200, 0), (5000, 0), (3000, 0)]);
    }

    #[test]
    fn fighters_take_turns_until_each_one_is_done() {
        let mut warm = Warm::new(vec![fighter("one", AIR), fighter("two", AIR)]);
        let mut order = vec![];
        while let Some(job) = warm.next_turn() {
            job.at += if job.def.id == "one" { 3 } else { 2 };
            order.push(job.def.id.clone());
        }
        assert_eq!(order, ["one", "two", "one", "two", "two"]);
        assert_eq!(warm.progress(), 1.0);
    }
}
