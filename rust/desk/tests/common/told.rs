//! Who asks for memory, while a thread says to tell.
use std::alloc::{GlobalAlloc, Layout, System};
use std::backtrace::Backtrace;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// The computer's memory, each time it is asked for told: who asked, while a frame runs.
struct Told;
/// Bytes there are in all now.
pub static HELD: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    pub static ON: Cell<bool> = const { Cell::new(false) };
    pub static ASKED: Cell<usize> = const { Cell::new(0) };
    static OURS: Cell<usize> = const { Cell::new(0) };
    /// Whether each way here met so far is ours: its names are looked for once (some 7 ms), told once if it is.
    static WAYS: RefCell<BTreeMap<u64, bool>> = const { RefCell::new(BTreeMap::new()) };
    static HUSH: Cell<bool> = const { Cell::new(false) };
}

/// Nothing of ours has asked since the last time. Who asks is told by the functions' names: with none known all would pass, as it did from 2026-12-24 to
/// 2026-12-31 (the programs were started away from their .pdb: `tools/steady.cjs`), so one that asks is tried first.
pub fn none_of_ours(what: &str) {
    let ours = OURS.replace(0);
    HUSH.set(true);
    ON.set(true);
    std::hint::black_box(base::sums::precise(std::hint::black_box(1.23), 2));
    ON.set(false);
    HUSH.set(false);
    ASKED.set(0);
    assert!(OURS.replace(0) > 0, "no function's name is known here: who asks for memory cannot be told");
    assert_eq!(ours, 0, "{what} asks for memory");
}

/// The way here by its calls' places; none where it cannot be had: then its names are looked for each time.
#[cfg(windows)]
fn way() -> Option<u64> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(skip: u32, many: u32, to: *mut *mut core::ffi::c_void, sum: *mut u32) -> u16;
    }
    let mut calls = [core::ptr::null_mut(); 48];
    // SAFETY: as many places as it is told there are.
    let n = unsafe { RtlCaptureStackBackTrace(0, calls.len() as u32, calls.as_mut_ptr(), core::ptr::null_mut()) };
    (n > 0).then(|| calls[..usize::from(n)].iter().fold(0xcbf2_9ce4_8422_2325, |h, c| (h ^ *c as u64).wrapping_mul(0x0100_0000_01b3)))
}
#[cfg(not(windows))]
fn way() -> Option<u64> {
    None
}

/// Ours, if a function of ours is the first after the standard library's own. (`Times::sent` and `Suns::timed` give wgpu what it is to call once the times are there, which it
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
    first.is_some_and(|f| !["wgpu", "naga", "Times>::sent", "Suns>::timed", "Coming>::ask"].iter().any(|n| f.contains(n)))
}

// SAFETY: the system's own, counted.
unsafe impl GlobalAlloc for Told {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ON.replace(false) {
            ASKED.set(ASKED.get() + 1);
            let way = way();
            let known = way.and_then(|w| WAYS.with_borrow(|all| all.get(&w).copied()));
            let of_ours = known.unwrap_or_else(|| {
                let trace = Backtrace::force_capture().to_string();
                let of_ours = ours(&trace);
                if of_ours && !HUSH.get() {
                    println!("{trace}");
                }
                way.map(|w| WAYS.with_borrow_mut(|all| all.insert(w, of_ours)));
                of_ours
            });
            OURS.set(OURS.get() + usize::from(of_ours));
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
