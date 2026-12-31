pub(super) struct Stall {
    since: f64,
    done: usize,
    limit: f64,
}

impl Stall {
    pub(super) fn new(now: f64, limit: f64) -> Self {
        Self {
            since: now,
            done: 0,
            limit,
        }
    }

    pub(super) fn gave_up(&mut self, now: f64, done: usize) -> bool {
        if done != self.done {
            self.done = done;
            self.since = now;
        }
        now - self.since >= self.limit
    }
}

#[cfg(test)]
mod tests {
    use super::Stall;

    #[test]
    fn a_slow_start_that_keeps_moving_waits_for_every_pack() {
        let mut stall = Stall::new(0.0, 20.0);
        assert!((1..=277).all(|done| !stall.gave_up(done as f64 * 15.0, done)));
    }

    #[test]
    fn a_storage_that_never_answers_lets_the_player_in() {
        let mut stall = Stall::new(5.0, 20.0);
        assert!(!stall.gave_up(24.9, 0));
        assert!(stall.gave_up(25.0, 0));
    }

    #[test]
    fn a_pack_that_hangs_halfway_counts_from_the_last_arrival() {
        let mut stall = Stall::new(0.0, 20.0);
        assert!(!stall.gave_up(18.0, 40));
        assert!(!stall.gave_up(37.0, 40));
        assert!(stall.gave_up(38.0, 40));
    }
}
