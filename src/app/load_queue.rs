use super::*;

#[derive(Default, Clone, PartialEq, Debug)]
pub struct LoadOrder {
    fighters: Vec<(usize, i32)>,
    stage: usize,
}

fn must_restart(queued: &LoadOrder, wanted: &LoadOrder, idle: bool, collected: usize) -> bool {
    idle || collected > 0 || queued != wanted
}

impl App {
    pub(super) fn queue_load(&mut self, plan: &[(usize, usize, usize)]) {
        let fighters = (0..plan.len())
            .map(|k| (plan[k].2, self.pal_for(plan, k)))
            .collect();
        let order = LoadOrder {
            fighters,
            stage: self.sel.2,
        };
        let collected = self.pending.defs.iter().map(Vec::len).sum();
        if !must_restart(
            &self.pending.order,
            &order,
            self.pending.jobs.is_empty(),
            collected,
        ) {
            return;
        }
        let keep: Vec<usize> = plan.iter().map(|p| p.2).collect();
        self.reg.trim_cache(&keep);
        let jobs = order
            .fighters
            .iter()
            .enumerate()
            .map(|(k, key)| {
                if order.fighters[..k].contains(key) {
                    None
                } else {
                    self.reg.chars[key.0].spawn_load(key.1)
                }
            })
            .collect();
        self.pending = Pending {
            stage_job: Some(self.reg.prepare_stage(order.stage)),
            jobs,
            order,
            ..Pending::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(fighters: &[(usize, i32)], stage: usize) -> LoadOrder {
        LoadOrder {
            fighters: fighters.to_vec(),
            stage,
        }
    }

    #[test]
    fn a_fight_never_inherits_the_load_of_an_abandoned_one() {
        let demo = order(&[(3, 1), (4, 1)], 0);
        assert!(
            must_restart(&demo, &order(&[(0, 1), (7, 1)], 0), false, 0),
            "other fighters"
        );
        assert!(
            must_restart(&demo, &order(&[(3, 1), (4, 2)], 0), false, 0),
            "other palette"
        );
        assert!(
            must_restart(&demo, &order(&[(3, 1), (4, 1)], 5), false, 0),
            "other stage"
        );
        assert!(
            must_restart(&demo, &demo, false, 1),
            "same fight, but one fighter was already collected"
        );
    }

    #[test]
    fn a_running_load_is_not_restarted_while_it_waits() {
        let fight = order(&[(3, 1), (4, 1)], 0);
        assert!(!must_restart(&fight, &fight, false, 0));
        assert!(must_restart(&fight, &fight, true, 0));
    }
}
