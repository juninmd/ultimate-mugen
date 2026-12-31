use js_sys::Uint8Array;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;
use ume_formats::vfs::{Blob, ByteStore};

thread_local! {
    static BUFFERS: RefCell<HashMap<u32, Uint8Array>> = RefCell::new(HashMap::new());
    static NEXT: Cell<u32> = const { Cell::new(0) };
}

struct Buffer {
    id: u32,
    len: u32,
}

impl ByteStore for Buffer {
    fn len(&self) -> u64 {
        self.len.into()
    }

    fn read(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        let end = at
            .checked_add(len as u64)
            .filter(|end| *end <= self.len.into())?;
        BUFFERS.with(|buffers| {
            buffers
                .borrow()
                .get(&self.id)
                .map(|bytes| bytes.subarray(at as u32, end as u32).to_vec())
        })
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        let _ = BUFFERS.try_with(|buffers| buffers.borrow_mut().remove(&self.id));
    }
}

pub fn park(bytes: Uint8Array) -> Blob {
    let id = NEXT.with(|next| next.replace(next.get() + 1));
    let len = bytes.length();
    BUFFERS.with(|buffers| buffers.borrow_mut().insert(id, bytes));
    Blob::new(Arc::new(Buffer { id, len }))
}
