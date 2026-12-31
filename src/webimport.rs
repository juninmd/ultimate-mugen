//! Browser import queue: JS hands over `.zip` buffers that stay outside wasm memory, the app drains one pack per frame.
use std::collections::{BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Mutex;
use ume_formats::vfs::Blob;

static QUEUE: Mutex<VecDeque<Blob>> = Mutex::new(VecDeque::new());
static IDS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static DONE: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
static CANCELS: AtomicU32 = AtomicU32::new(0);
static WORKING: AtomicBool = AtomicBool::new(false);
static BATCHES: AtomicUsize = AtomicUsize::new(0);
static DISCARD: AtomicBool = AtomicBool::new(false);

/// The JS loader is still reading/digesting files, even before it queues the first pack.
pub fn busy() -> bool {
    BATCHES.load(Ordering::Relaxed) > 0 && !DISCARD.load(Ordering::Relaxed)
}

#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import_begin() {
    if BATCHES.fetch_add(1, Ordering::Relaxed) == 0 {
        DISCARD.store(false, Ordering::Relaxed);
    }
}

#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import_end() {
    let left = BATCHES.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
    if left == Ok(1) {
        DISCARD.store(false, Ordering::Relaxed);
    }
}

#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import(bytes: js_sys::Uint8Array, id: String) -> bool {
    if DISCARD.load(Ordering::Relaxed) {
        return false;
    }
    let (Ok(mut q), Ok(mut ids)) = (QUEUE.lock(), IDS.lock()) else {
        return false;
    };
    q.push_back(ume_market::web_blob::park(bytes));
    ids.push_back(id);
    true
}

/// Bumped on every user cancel, so the JS loader can drop a cancelled batch from IndexedDB.
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import_cancels() -> u32 {
    CANCELS.load(Ordering::Relaxed)
}

/// No pack is queued or being unpacked, so every pack of a finished batch has its outcome.
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import_settled() -> bool {
    !WORKING.load(Ordering::Relaxed) && queued_imports() == 0
}

/// The pack reached the registry before any cancel: it stays installed after a reload.
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import_done(id: String) -> bool {
    DONE.lock().map(|done| done.contains(&id)).unwrap_or(false)
}

pub fn mark_done(id: String) {
    if let Ok(mut done) = DONE.lock() {
        done.insert(id);
    }
}

pub fn set_working(on: bool) {
    WORKING.store(on, Ordering::Relaxed);
}

/// Backpressure for the JS loader: keep at most a couple of packs waiting.
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ume_import_pending() -> usize {
    queued_imports()
}

/// Next pack for the incremental web importer (one per frame, never the whole batch).
pub fn take_import() -> Option<(Blob, String)> {
    let bytes = QUEUE.lock().ok().and_then(|mut q| q.pop_front())?;
    let id = IDS
        .lock()
        .ok()
        .and_then(|mut ids| ids.pop_front())
        .unwrap_or_default();
    Some((bytes, id))
}

pub fn queued_imports() -> usize {
    QUEUE.lock().map(|q| q.len()).unwrap_or(0)
}

/// User cancelled: drop what is queued and ignore the rest of the current JS batches.
pub fn cancel() {
    DISCARD.store(true, Ordering::Relaxed);
    CANCELS.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut q) = QUEUE.lock() {
        q.clear();
    }
    if let Ok(mut ids) = IDS.lock() {
        ids.clear();
    }
}

/// The JS loader stopped answering (blocked storage, lost promise): stop waiting for it.
pub fn abandon() {
    BATCHES.store(0, Ordering::Relaxed);
    DISCARD.store(false, Ordering::Relaxed);
}
