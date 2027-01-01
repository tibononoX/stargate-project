//! A frame that waits for a job's thread is not left waiting (docs/systems/jobs.md). The pool's threads go after all else on the computer; one of them kept
//! off the processor by another program while it holds what the frame's thread wants (Windows' own lock on the computer's memory, the driver's, one of ours)
//! keeps the picture still till Windows lets it run, seconds later. So while a frame is late, they go before the rest, and after the rest again as it ends.
#![allow(unsafe_code)]
use crate::jobs::Pool;

/// The watch on the frame's thread: it goes on as long as this is kept.
pub struct Late {
    #[cfg(windows)]
    kept: Option<(std::sync::Arc<on_windows::Watch>, std::thread::JoinHandle<()>)>,
}
/// A frame being made: over as it is let go of.
pub struct Frame<'a> {
    late: &'a Late,
}

/// This thread makes the frames, from now on: it goes a step before the rest of the computer, or a frame waits a tenth of a second for its turn wherever
/// other programs have all of the processor. (One thread, that sleeps between frames: the others lose nothing they would see.)
pub fn frames_here() {
    #[cfg(windows)]
    crate::jobs::goes(None, crate::jobs::ABOVE_NORMAL);
}

impl Late {
    /// None where the pool has no threads of its own, or its threads go beside all else.
    pub fn of(pool: &Pool) -> Late {
        #[cfg(not(windows))]
        let _ = pool;
        Late {
            #[cfg(windows)]
            kept: on_windows::watched(pool.after_others()),
        }
    }
    /// A frame begun, by the one thread that makes them.
    pub fn frame(&self) -> Frame<'_> {
        #[cfg(windows)]
        if let Some((w, _)) = &self.kept {
            w.begun();
        }
        Frame { late: self }
    }
    fn ended(&self) {
        #[cfg(windows)]
        if let Some((w, _)) = &self.kept {
            w.ended();
        }
    }
}
impl Drop for Frame<'_> {
    fn drop(&mut self) {
        self.late.ended();
    }
}
impl Drop for Late {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some((w, thread)) = self.kept.take() {
            w.closes();
            thread.join().ok();
        }
    }
}

#[cfg(windows)]
mod on_windows {
    use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    use core::time::Duration;
    use std::os::windows::io::{AsRawHandle, OwnedHandle};
    use std::sync::Arc;
    use std::thread::JoinHandle;
    use std::time::Instant;

    use crate::jobs::{ABOVE_NORMAL, BELOW_NORMAL, goes};

    /// How long a frame takes before it is late, ms: over two at 60 a second, far under what is seen as a stop.
    const LATE: u64 = 40;
    /// How often it is looked at.
    const LOOKED: Duration = Duration::from_millis(10);

    pub struct Watch {
        from: Instant,
        /// When the frame began, ms since `from` and one more; 0 between frames.
        begun: AtomicU64,
        closing: AtomicBool,
    }
    impl Watch {
        fn now(&self) -> u64 {
            self.from.elapsed().as_millis() as u64 + 1
        }
        pub fn begun(&self) {
            self.begun.store(self.now(), Relaxed);
        }
        pub fn ended(&self) {
            self.begun.store(0, Relaxed);
        }
        pub fn closes(&self) {
            self.closing.store(true, Relaxed);
        }
        fn is_late(&self) -> bool {
            let begun = self.begun.load(Relaxed);
            begun > 0 && self.now().saturating_sub(begun) >= LATE
        }
    }

    pub fn watched(threads: Vec<OwnedHandle>) -> Option<(Arc<Watch>, JoinHandle<()>)> {
        if threads.is_empty() {
            return None;
        }
        let w = Arc::new(Watch { from: Instant::now(), begun: AtomicU64::new(0), closing: AtomicBool::new(false) });
        let its = w.clone();
        Some((w, std::thread::Builder::new().name("late frames".into()).spawn(move || watches(&its, &threads)).ok()?))
    }
    fn watches(w: &Watch, threads: &[OwnedHandle]) {
        // (Before all else itself, or it would wait for the processor with those it is there for.)
        goes(None, ABOVE_NORMAL);
        let mut before = false;
        while !w.closing.load(Relaxed) {
            std::thread::sleep(LOOKED);
            if w.is_late() != before {
                before = !before;
                threads.iter().for_each(|t| goes(Some(t.as_raw_handle()), if before { ABOVE_NORMAL } else { BELOW_NORMAL }));
            }
        }
        if before {
            threads.iter().for_each(|t| goes(Some(t.as_raw_handle()), BELOW_NORMAL));
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::jobs::{ABOVE_NORMAL, BELOW_NORMAL, Need, State};

    /// How its one thread goes, asked of it.
    fn goes(pool: &Pool) -> i32 {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> std::os::windows::io::RawHandle;
            fn GetThreadPriority(thread: std::os::windows::io::RawHandle) -> i32;
        }
        // SAFETY: the thread's own handle.
        let mut asked = pool.ask(Need::ThisFrame, |_| unsafe { GetThreadPriority(GetCurrentThread()) });
        loop {
            match asked.take() {
                State::Waiting => std::thread::yield_now(),
                State::Done(p) => return p,
                State::Failed => panic!("it was asked"),
            }
        }
    }
    fn till(pool: &Pool, wanted: i32) -> bool {
        (0..500).any(|_| {
            std::thread::sleep(core::time::Duration::from_millis(10));
            goes(pool) == wanted
        })
    }

    #[test]
    fn its_threads_go_first_while_a_frame_is_late_and_last_again_after() {
        let pool = Pool::new(1);
        let late = Late::of(&pool);
        assert_eq!(goes(&pool), BELOW_NORMAL);
        for _ in 0..2 {
            let frame = late.frame();
            assert!(till(&pool, ABOVE_NORMAL), "the frame is late: they go first");
            drop(frame);
            assert!(till(&pool, BELOW_NORMAL), "it is over: after all else again");
        }
        let frame = late.frame();
        assert!(till(&pool, ABOVE_NORMAL));
        drop(frame);
        drop(late);
        assert_eq!(goes(&pool), BELOW_NORMAL, "nothing left as it was raised");
    }
}
