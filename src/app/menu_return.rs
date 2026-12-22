use std::sync::atomic::{AtomicUsize, Ordering};

static LAST: AtomicUsize = AtomicUsize::new(0);

pub fn remember(slot: usize) {
    LAST.store(slot, Ordering::Relaxed);
}

pub fn slot() -> usize {
    LAST.load(Ordering::Relaxed)
}
