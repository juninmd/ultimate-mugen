use super::Fighter;

impl Fighter {
    pub(crate) fn age_hit_filters(&mut self) {
        for slot in self.not_hit_by.iter_mut().chain(self.hit_by.iter_mut()) {
            if let Some((_, time)) = slot {
                *time -= 1;
                if *time <= 0 {
                    *slot = None;
                }
            }
        }
    }

    pub(crate) fn awaits_first_tick(&self) -> bool {
        self.is_helper && self.state_pending && self.move_type != 'H'
    }
}
