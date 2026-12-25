use std::alloc::{GlobalAlloc, Layout, System};

#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    fn ume_out_of_memory(bytes: f64);
}

struct Reporting;

#[global_allocator]
static HEAP: Reporting = Reporting;

fn report(block: *mut u8, size: usize) -> *mut u8 {
    if block.is_null() {
        ume_out_of_memory(size as f64);
    }
    block
}

unsafe impl GlobalAlloc for Reporting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        report(System.alloc(layout), layout.size())
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        report(System.alloc_zeroed(layout), layout.size())
    }
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        System.dealloc(block, layout)
    }
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        report(System.realloc(block, layout, size), size)
    }
}
