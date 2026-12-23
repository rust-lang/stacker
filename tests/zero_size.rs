//! Zero and tiny `grow` requests on the allocator-backed stack (wasm32, Hermit, Motor OS).
//!
//! A zero-sized request used to reach `std::alloc::alloc` with a zero-sized layout, which
//! `GlobalAlloc::alloc` does not allow, and a tiny one got a 16-byte stack that the callback
//! frames overflowed into the heap.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountZeroSized;

static ZERO_SIZED_ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountZeroSized {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() == 0 {
            ZERO_SIZED_ALLOCS.fetch_add(1, Ordering::Relaxed);
            // Keep going without passing the invalid layout on.
            return System.alloc(Layout::from_size_align_unchecked(1, layout.align()));
        }
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let size = layout.size().max(1);
        System.dealloc(ptr, Layout::from_size_align_unchecked(size, layout.align()))
    }
}

#[global_allocator]
static ALLOC: CountZeroSized = CountZeroSized;

#[test]
fn grow_zero_does_not_allocate_zero_bytes() {
    let mut ran = false;
    stacker::grow(0, || ran = true);
    assert!(ran);
    assert_eq!(ZERO_SIZED_ALLOCS.load(Ordering::Relaxed), 0);
}

#[test]
fn grow_tiny_gets_a_usable_stack() {
    let mut calls = 0;
    for size in 1..=32 {
        stacker::grow(size, || calls += 1);
    }
    assert_eq!(calls, 32);
    assert_eq!(ZERO_SIZED_ALLOCS.load(Ordering::Relaxed), 0);
}
