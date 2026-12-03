//! Allocation traffic on the benchmark thread within a UI callback.
//! Reallocations count their requested new size, including in-place growth.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    ops::AddAssign,
};

#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub calls: usize,
    pub bytes: usize,
}

impl AddAssign for Counts {
    fn add_assign(&mut self, rhs: Self) {
        self.calls += rhs.calls;
        self.bytes += rhs.bytes;
    }
}

thread_local! {
    static COUNTS: Cell<Option<Counts>> = const { Cell::new(None) };
}

pub fn count(draw: impl FnOnce()) -> Counts {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            COUNTS.set(None);
        }
    }

    assert!(COUNTS.get().is_none());
    COUNTS.set(Some(Counts::default()));
    let _reset = Reset;
    draw();
    COUNTS.get().unwrap()
}

struct CountingAllocator;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn record(pointer: *mut u8, bytes: usize) -> *mut u8 {
    if !pointer.is_null()
        && let Some(mut counts) = COUNTS.get()
    {
        counts.calls += 1;
        counts.bytes += bytes;
        COUNTS.set(Some(counts));
    }
    pointer
}

// SAFETY: All operations forward the original arguments and pointers to System.
// The thread-local counter uses a const-initialized Cell and does not allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: This forwards the caller's GlobalAlloc contract unchanged.
        record(unsafe { System.alloc(layout) }, layout.size())
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: This forwards the caller's GlobalAlloc contract unchanged.
        record(unsafe { System.alloc_zeroed(layout) }, layout.size())
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: This forwards the caller's GlobalAlloc contract unchanged.
        record(unsafe { System.realloc(pointer, layout, size) }, size)
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: This forwards the caller's GlobalAlloc contract unchanged.
        unsafe { System.dealloc(pointer, layout) };
    }
}
