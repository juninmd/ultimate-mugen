use ume_engine::matchs::Match;

pub fn refill(m: &mut Match) {
    if !m.training {
        return;
    }
    for f in m.fighters.iter_mut().filter(|f| !f.is_helper) {
        f.life = f.life_max;
        f.power = f.power_max;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::common::{common_def, flat_stage};

    #[test]
    fn refills_life_and_meter_only_in_training() {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(common_def(), 0, 0, 1);
        m.add_player(common_def(), 1, 0, 2);
        m.round_state = 2;
        for f in &mut m.fighters {
            f.life = 1.0;
            f.power = 0.0;
        }
        refill(&mut m);
        assert!(m.fighters.iter().all(|f| f.life == 1.0 && f.power == 0.0));
        m.training = true;
        refill(&mut m);
        for f in m.roots() {
            assert_eq!(f.life, f.life_max);
            assert_eq!(f.power, f.power_max);
        }
    }
}
