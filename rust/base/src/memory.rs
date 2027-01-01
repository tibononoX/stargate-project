//! The page's memory, among its threads (docs/systems/the-page.md, "Memory"). The standard library's has one lock for all of them, and who waits for it
//! spins, as the page's own thread may never sleep: with five Workers at it, what asks for many small pieces took 25 times the desktop's time, the computer
//! kept busy for nothing (the jumper's solid 30 s in place of 1.2, 2026-12-23). So each thread keeps the small pieces it let go, by size, for its next;
//! what one lets go and another asks for goes over a bunch at a time. Never waited for: a thread that finds the others' busy cuts new ones. The large ones
//! are the library's still, but copied and cleared outside its lock.
#![allow(unsafe_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, UnsafeCell};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Acquire, Ordering::Relaxed, Ordering::Release};

/// The largest piece kept so, bytes; how many sizes there are up to it: four to each doubling over 64, sixteen apart under.
const LARGEST: usize = 32 * 1024;
const SIZES: usize = 40;
/// How much a thread cuts its new pieces from at a time, bytes.
const CUT: usize = 1 << 20;

/// A piece let go: the next of its bunch; the next bunch, while its bunch is among all threads' (the first piece's alone).
struct Piece {
    next: *mut Piece,
    bunch: *mut Piece,
}
/// Some pieces of a size, and how many (near enough, after a bunch another thread gave).
#[derive(Clone, Copy)]
struct Bunch(*mut Piece, usize);
const NONE: Bunch = Bunch(null_mut(), 0);

/// A thread's own: for each size the bunch in use and one full or none; what is left of what it cuts from.
struct Own {
    sizes: [Cell<[Bunch; 2]>; SIZES],
    left: Cell<(*mut u8, usize)>,
}
/// All threads': the full bunches of a size that some had too many of.
struct Shared {
    busy: AtomicBool,
    first: UnsafeCell<*mut Piece>,
}
/// SAFETY: `first` is read and written only by who has set `busy` (`Shared::with`).
unsafe impl Sync for Shared {}

thread_local! {
    static OWN: Own = const { Own { sizes: [const { Cell::new([NONE; 2]) }; SIZES], left: Cell::new((null_mut(), 0)) } };
}
static SHARED: [Shared; SIZES] = [const { Shared { busy: AtomicBool::new(false), first: UnsafeCell::new(null_mut()) } }; SIZES];

/// Which size holds so many bytes (1 to `LARGEST`), and how large that size is.
const fn size_of(bytes: usize) -> (usize, usize) {
    if bytes <= 64 {
        let k = if bytes == 0 { 0 } else { (bytes - 1) / 16 };
        return (k, (k + 1) * 16);
    }
    let doubling = (usize::BITS - 1 - (bytes - 1).leading_zeros()) as usize;
    let quarter = ((bytes - 1) >> (doubling - 2)) & 3;
    (4 + (doubling - 6) * 4 + quarter, (5 + quarter) << (doubling - 2))
}
/// How many pieces of a size go over at a time.
const fn many(size: usize) -> usize {
    let n = 32 * 1024 / size;
    if n < 2 {
        2
    } else if n > 128 {
        128
    } else {
        n
    }
}

impl Shared {
    /// Done with them if no other thread is at it now; else not at all.
    fn with<T>(&self, f: impl FnOnce(&mut *mut Piece) -> T) -> Option<T> {
        if self.busy.swap(true, Acquire) {
            return None;
        }
        // SAFETY: `busy` was not set and is now, by this thread alone: no other is here till it is cleared.
        let r = f(unsafe { &mut *self.first.get() });
        self.busy.store(false, Release);
        Some(r)
    }
}

impl Own {
    /// Whether this is a thread's own by now. A Worker's stack and its thread's own things are asked for before it has any: this would then be read near
    /// the memory's first byte, the same for each of them, and two would be given the same piece.
    fn there(&self) -> bool {
        !cfg!(target_arch = "wasm32") || std::ptr::from_ref(self).addr() >= 1 << 20
    }
    /// A piece of a size: one let go here, else a bunch of all threads', else cut anew.
    fn take(&self, k: usize, size: usize) -> *mut u8 {
        if !self.there() {
            // SAFETY: a size is never 0. (All of the size, not what was asked: once let go it is a piece as any other.)
            return unsafe { System.alloc(Layout::from_size_align_unchecked(size, 16)) };
        }
        let [mut now, mut full] = self.sizes[k].get();
        if now.0.is_null() {
            (now, full) = (full, NONE);
        }
        if now.0.is_null() {
            let got = SHARED[k].with(|first| {
                let p = *first;
                if !p.is_null() {
                    // SAFETY: a bunch's first piece, let go by all: its `bunch` was written as it was put there (`put`).
                    *first = unsafe { (*p).bunch };
                }
                p
            });
            now = Bunch(got.unwrap_or(null_mut()), many(size));
        }
        if now.0.is_null() {
            self.sizes[k].set([NONE, full]);
            return self.cut(size);
        }
        // SAFETY: a piece let go, in this thread's hands alone: its `next` was written as it was let go.
        let next = unsafe { (*now.0).next };
        self.sizes[k].set([Bunch(next, now.1.saturating_sub(1)), full]);
        now.0.cast()
    }
    /// A piece let go: this thread's next of its size; a bunch too many goes to all, if none is at them now.
    fn put(&self, p: *mut u8, k: usize, size: usize) {
        if !self.there() {
            return;
        }
        let [mut now, mut full] = self.sizes[k].get();
        if now.1 >= many(size) && (full.0.is_null() || SHARED[k].with(|first| give(first, full.0)).is_some()) {
            (full, now) = (now, NONE);
        }
        let piece = p.cast::<Piece>();
        // SAFETY: `p` was given by `take` for this size: at least 16 bytes, on 16, and whoever had it is done with it.
        unsafe { piece.write(Piece { next: now.0, bunch: null_mut() }) };
        self.sizes[k].set([Bunch(piece, now.1 + 1), full]);
    }
    fn cut(&self, size: usize) -> *mut u8 {
        let (mut at, mut left) = self.left.get();
        if left < size {
            // SAFETY: the layout's size is not 0. (What was left, less than one piece, is left for good: 3 % of it at the most.)
            at = unsafe { large(Layout::from_size_align_unchecked(CUT, 16)) };
            if at.is_null() {
                return at;
            }
            left = CUT;
        }
        // SAFETY: `size` is at most `left`: still within what was cut from, or at its end.
        self.left.set((unsafe { at.add(size) }, left - size));
        at
    }
}
fn give(first: &mut *mut Piece, bunch: *mut Piece) {
    // SAFETY: a bunch of pieces let go, in the giving thread's hands alone till `first` tells of it.
    unsafe { (*bunch).bunch = *first };
    *first = bunch;
}

/// The page's own way to its memory.
pub struct Memory;
const fn small(l: &Layout) -> bool {
    l.size() <= LARGEST && l.align() <= 16
}
// SAFETY: a small piece is of a size that holds it, on 16 bytes, in one thread's hands from `take` till `put`; the others are the library's own.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if small(&l) {
            let (k, size) = size_of(l.size());
            return OWN.with(|o| o.take(k, size));
        }
        unsafe { large(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if small(&l) {
            let (k, size) = size_of(l.size());
            return OWN.with(|o| o.put(p, k, size));
        }
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { self.alloc(l) };
        if !p.is_null() {
            unsafe { p.write_bytes(0, l.size()) };
        }
        p
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, bytes: usize) -> *mut u8 {
        let new = unsafe { Layout::from_size_align_unchecked(bytes, l.align()) };
        if small(&l) && small(&new) && size_of(l.size()).0 == size_of(bytes).0 {
            return p;
        }
        let to = unsafe { self.alloc(new) };
        if !to.is_null() {
            unsafe {
                to.copy_from_nonoverlapping(p, l.size().min(bytes));
                self.dealloc(p, l);
            }
        }
        to
    }
}

/// How much more a page's memory is given each time it has to grow, bytes; how large it was after the last (the most a number holds: being given).
const STEP: usize = 128 << 20;
static GIVEN: AtomicUsize = AtomicUsize::new(0);
/// How large a page's memory is; elsewhere it is the computer's own business.
fn whole() -> usize {
    #[cfg(target_arch = "wasm32")]
    return core::arch::wasm32::memory_size(0) << 16;
    #[cfg(not(target_arch = "wasm32"))]
    0
}
/// A large piece, the library's own. If the page's memory grew for it, more is had with it: a world takes over 2 GB, some 20,000 times 64 KB past the
/// first (`room`), some 3 ms each at that size, every thread that asks for a large piece waiting.
///
/// # Safety
/// As `GlobalAlloc::alloc`: the layout's size is not 0.
unsafe fn large(l: Layout) -> *mut u8 {
    let p = unsafe { System.alloc(l) };
    let (was, now) = (GIVEN.load(Relaxed), whole());
    // (By one thread alone; near the most a page may have there is none to be had, and it goes on as it can. As large as it is then, not as it should
    // be: what was had before may have held the step, and it would grow as much again 64 KB at a time.)
    if now > was && GIVEN.compare_exchange(was, usize::MAX, Relaxed, Relaxed).is_ok() {
        room(STEP);
        GIVEN.store(whole(), Relaxed);
    }
    p
}

/// So many bytes had at once before anything is asked for: a page's memory grows 64 KB at a time else, a third of a millisecond each, all threads waiting.
pub fn room(bytes: usize) {
    if let Ok(l) = Layout::from_size_align(bytes, 16) {
        // SAFETY: the layout's size is not 0 where it is called; let go as it was had, and not used between. (What is let go stays the page's.)
        unsafe {
            let p = System.alloc(l);
            if !p.is_null() {
                System.dealloc(p, l);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn each_size_holds_what_is_asked_and_little_more() {
        let mut before = (0, 16);
        for bytes in 1..=LARGEST {
            let (k, size) = size_of(bytes);
            assert!(size >= bytes && size % 16 == 0 && k < SIZES, "{bytes}: {k}, {size}");
            assert!(bytes <= 64 || size < bytes + bytes.div_ceil(4) + 16, "{bytes}: {size}");
            assert!((k, size) == before || (k == before.0 + 1 && size > before.1), "{bytes}: {k}, {size}");
            before = (k, size);
        }
        assert_eq!(size_of(LARGEST), (SIZES - 1, LARGEST));
    }

    /// Pieces of every size had, filled, made larger, handed to another thread and let go there: each still holds what was written in it.
    #[test]
    fn no_piece_is_ever_in_two_hands() {
        let threads = 6;
        let (to, from): (Vec<_>, Vec<_>) = (0..threads).map(|_| channel::<(usize, Layout, u8)>()).unzip();
        std::thread::scope(|s| {
            for (me, from) in from.into_iter().enumerate() {
                let next = to[(me + 1) % threads].clone();
                s.spawn(move || {
                    let mut seed = 77 + me as u64;
                    let mut any = |n: u64| {
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                        (seed >> 33) % n
                    };
                    let check = |p: *mut u8, l: Layout, mark: u8| {
                        // SAFETY: `l.size()` bytes had and written by the test.
                        assert!(unsafe { std::slice::from_raw_parts(p, l.size()) }.iter().all(|b| *b == mark), "another wrote in it");
                    };
                    let mut mine: Vec<(usize, Layout, u8)> = Vec::new();
                    for turn in 0..40_000_u64 {
                        let most = if any(20) == 0 { 60_000 } else { 700 };
                        let bytes = 1 + any(most) as usize;
                        let l = Layout::from_size_align(bytes, 1 << any(5)).expect("a layout");
                        let mark = (turn as u8) ^ ((me as u8) << 5);
                        // SAFETY: each piece is written within its size, let go once, by its own layout.
                        unsafe {
                            let mut p = if turn % 3 == 0 { Memory.alloc_zeroed(l) } else { Memory.alloc(l) };
                            assert!((p as usize).is_multiple_of(l.align()));
                            if turn % 3 == 0 {
                                check(p, l, 0);
                            }
                            p.write_bytes(mark, l.size());
                            let mut l = l;
                            if turn % 5 == 0 {
                                let more = 1 + any(2 * bytes as u64) as usize;
                                p = Memory.realloc(p, l, more);
                                check(p, Layout::from_size_align(bytes.min(more), 1).expect("a layout"), mark);
                                l = Layout::from_size_align(more, l.align()).expect("a layout");
                                p.write_bytes(mark, more);
                            }
                            mine.push((p as usize, l, mark));
                        }
                        if mine.len() > 300 {
                            for _ in 0..200 {
                                let gone = mine.swap_remove(any(mine.len() as u64) as usize);
                                if any(3) == 0 {
                                    let _ = next.send(gone);
                                } else {
                                    check(gone.0 as *mut u8, gone.1, gone.2);
                                    unsafe { Memory.dealloc(gone.0 as *mut u8, gone.1) };
                                }
                            }
                        }
                        for (p, l, mark) in from.try_iter() {
                            check(p as *mut u8, l, mark);
                            unsafe { Memory.dealloc(p as *mut u8, l) };
                        }
                    }
                    drop(next);
                    for (p, l, mark) in mine {
                        check(p as *mut u8, l, mark);
                        unsafe { Memory.dealloc(p as *mut u8, l) };
                    }
                });
            }
            drop(to);
        });
    }

    #[test]
    fn room_is_had_and_let_go() {
        room(64 << 20);
        room(usize::MAX / 4);
    }

    /// What one thread lets go another has: a thread that only asks and one that only lets go do not take more and more.
    #[test]
    fn what_one_lets_go_another_has() {
        let l = Layout::from_size_align(3_000, 8).expect("a layout");
        let mut met = std::collections::HashSet::new();
        for _ in 0..200 {
            // SAFETY: each let go once, by its own layout, on another thread.
            let all: Vec<usize> = (0..64).map(|_| unsafe { Memory.alloc(l) } as usize).collect();
            met.extend(all.iter().copied());
            std::thread::spawn(move || all.into_iter().for_each(|p| unsafe { Memory.dealloc(p as *mut u8, l) })).join().expect("it lets go");
        }
        assert!(met.len() < 200 * 64 / 2, "{} pieces for 64 at a time", met.len());
    }
}
