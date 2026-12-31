use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

const BUDGET: usize = if cfg!(target_arch = "wasm32") {
    64 << 20
} else {
    256 << 20
};
pub(super) const MAX_FILE: usize = 4 << 20;

pub(super) type Slot = Arc<Mutex<Option<Arc<Vec<u8>>>>>;

struct Ledger {
    kept: VecDeque<(Weak<Mutex<Option<Arc<Vec<u8>>>>>, usize)>,
    bytes: usize,
}

static LEDGER: Mutex<Ledger> = Mutex::new(Ledger {
    kept: VecDeque::new(),
    bytes: 0,
});

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(super) fn hit(slot: &Slot) -> Option<Arc<Vec<u8>>> {
    lock(slot).clone()
}

pub(super) fn keep(slot: &Slot, data: &Arc<Vec<u8>>) {
    if data.len() > MAX_FILE || lock(slot).replace(data.clone()).is_some() {
        return;
    }
    lock(&LEDGER).admit(slot, data.len(), BUDGET);
}

pub(super) fn hold(slot: &Slot, data: Option<Arc<Vec<u8>>>) {
    *lock(slot) = data;
}

impl Ledger {
    fn admit(&mut self, slot: &Slot, size: usize, budget: usize) {
        self.kept.push_back((Arc::downgrade(slot), size));
        self.bytes += size;
        while self.bytes > budget {
            let Some((oldest, freed)) = self.kept.pop_front() else {
                return;
            };
            self.bytes -= freed;
            if let Some(slot) = oldest.upgrade() {
                *lock(&slot) = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_files_leave_memory_once_the_budget_is_spent() {
        let mut ledger = Ledger {
            kept: VecDeque::new(),
            bytes: 0,
        };
        let slots: Vec<Slot> = (0..5)
            .map(|_| Arc::new(Mutex::new(Some(Arc::new(vec![0; 10])))))
            .collect();
        slots.iter().for_each(|slot| ledger.admit(slot, 10, 30));
        let held: Vec<bool> = slots.iter().map(|slot| hit(slot).is_some()).collect();
        assert_eq!(held, [false, false, true, true, true]);
        assert_eq!(ledger.bytes, 30);
    }
}
