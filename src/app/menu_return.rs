use std::sync::atomic::{AtomicUsize, Ordering};

static LAST: AtomicUsize = AtomicUsize::new(0);

pub fn remember(slot: usize) {
    LAST.store(slot, Ordering::Relaxed);
}

pub fn slot() -> usize {
    LAST.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_follows_the_last_remembered_entry() {
        remember(12);
        assert_eq!(slot(), 12);
        remember(0);
        assert_eq!(slot(), 0);
    }
}
