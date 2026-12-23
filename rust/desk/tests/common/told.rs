//! Who asks for memory, while a thread says to tell.
use std::alloc::{GlobalAlloc, Layout, System};
use std::backtrace::Backtrace;
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// The computer's memory, each time it is asked for told: who asked, while a frame runs.
struct Told;
/// Bytes there are in all now.
pub static HELD: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    pub static ON: Cell<bool> = const { Cell::new(false) };
    pub static ASKED: Cell<usize> = const { Cell::new(0) };
    pub static OURS: Cell<usize> = const { Cell::new(0) };
}

/// Ours, if a function of ours is the first after the standard library's own. (`Times::sent` gives wgpu what it is to call once the times are there, which it
/// takes in a box: its own way, and the profiler's alone. `Coming::ask` does the same for a table read back: by how the compiler folds wgpu's call into
/// ours, that box is told as ours or as its own. A thing of wgpu's let go, a tile's buffer, asks as it is dropped: wgpu's too.)
fn ours(trace: &str) -> bool {
    let calls = trace.lines().filter_map(|l| l.trim().split_once(": ").map(|(_, f)| f));
    let first = calls
        .skip_while(|f| !f.contains("Told"))
        .find(|f| {
            let name = f.trim_start_matches('<');
            // (The standard library's own, made for one of wgpu's things, is wgpu's: a buffer of its let go asks as it is dropped.)
            let of_wgpu = (name.starts_with("alloc::") || name.starts_with("core::")) && (name.contains("wgpu") || name.contains("naga"));
            of_wgpu || ["draw::", "base::", "desk::", "packet::", "world::", "sim::", "forms::", "wgpu", "naga"].iter().any(|c| name.starts_with(c))
        });
    first.is_some_and(|f| !["wgpu", "naga", "Times>::sent", "Coming>::ask"].iter().any(|n| f.contains(n)))
}

// SAFETY: the system's own, counted.
unsafe impl GlobalAlloc for Told {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ON.replace(false) {
            ASKED.set(ASKED.get() + 1);
            let trace = Backtrace::force_capture().to_string();
            if ours(&trace) {
                OURS.set(OURS.get() + 1);
                println!("{trace}");
            }
            ON.set(true);
        }
        HELD.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static MEMORY: Told = Told;
