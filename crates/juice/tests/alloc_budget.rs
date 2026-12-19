//! Particle allocation budget (ENG-06-09-S02): steady-state particle ticks
//! reuse preallocated buffers and do not touch the heap.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use ecs::World;
use juice::Juice;

struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: delegates every operation to the system allocator unchanged while
// counting calls; used only by this isolated test binary.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::SeqCst);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::SeqCst);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn particle_steady_step_has_zero_heap_allocations() {
    let mut world = World::new();
    let mut juice = Juice::new();
    juice.burst(10.0, 10.0, "spark", 64);
    juice.step(1.0 / 60.0, &mut world);
    let before = ALLOCS.load(Ordering::SeqCst);
    for _ in 0..120 {
        juice.step(1.0 / 60.0, &mut world);
    }
    let after = ALLOCS.load(Ordering::SeqCst);
    assert_eq!(after, before, "steady particle ticks must not allocate");
    assert!(juice.particles.len() <= juice::MAX_PARTICLES);
}
