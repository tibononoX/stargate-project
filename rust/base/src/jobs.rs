#![allow(unsafe_code)]

use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::*};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, Thread};

use crossbeam_queue::ArrayQueue;

/// Who goes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    ThisFrame,
    UnderTheFeet,
    Ahead,
    Idle,
}
const ROOM: usize = 4096;

enum Job {
    Own(Box<dyn FnOnce() + Send>),
    /// A share of a loop that waits for it on its own thread.
    Share(*const Loop<'static>),
}
// SAFETY: a loop outlives its shares: `each` gives none back until all are done.
unsafe impl Send for Job {}

struct Loop<'a> {
    f: &'a (dyn Fn(usize) + Sync),
    next: AtomicUsize,
    n: usize,
    shares: AtomicUsize,
    broken: AtomicBool,
}
impl Loop<'_> {
    fn run(&self) {
        loop {
            let k = self.next.fetch_add(1, Relaxed);
            if k >= self.n {
                return;
            }
            if catch_unwind(AssertUnwindSafe(|| (self.f)(k))).is_err() {
                self.broken.store(true, Relaxed);
            }
        }
    }
}

struct Shared {
    queues: [ArrayQueue<Job>; 4],
    closing: AtomicBool,
}
impl Shared {
    fn pop(&self, from: usize, to: usize) -> Option<Job> {
        self.queues[from..to].iter().find_map(ArrayQueue::pop)
    }
    fn run(job: Job) {
        match job {
            Job::Own(f) => f(),
            Job::Share(l) => {
                // SAFETY: as told at `Job`.
                let l = unsafe { &*l };
                l.run();
                l.shares.fetch_sub(1, Release);
            }
        }
    }
}

const WAITING: u8 = 0;
const DONE: u8 = 1;
const FAILED: u8 = 2;

struct Answer<T> {
    state: AtomicU8,
    wanted: AtomicBool,
    value: Mutex<Option<T>>,
}

/// What a job will answer. Dropped, the job is no longer wanted: not begun if it had not, told so if it had.
pub struct Asked<T> {
    of: Arc<Answer<T>>,
}
pub enum State<T> {
    Waiting,
    Done(T),
    Failed,
}
impl<T> Asked<T> {
    /// Its answer, once.
    pub fn take(&mut self) -> State<T> {
        match self.of.state.load(Acquire) {
            WAITING => State::Waiting,
            DONE => self.of.value.lock().ok().and_then(|mut v| v.take()).map_or(State::Failed, State::Done),
            _ => State::Failed,
        }
    }
}
impl<T> Drop for Asked<T> {
    fn drop(&mut self) {
        self.of.wanted.store(false, Relaxed);
    }
}

/// Asked by a job between its pieces: whether to go on.
pub struct Wanted<'a>(&'a AtomicBool);
impl Wanted<'_> {
    pub fn still(&self) -> bool {
        self.0.load(Relaxed)
    }
}

/// The threads that make things, fewer than the computer has and after all else on it, so that it stays usable.
pub struct Pool {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
    wake: Vec<Thread>,
}

impl Pool {
    pub fn new(threads: usize) -> Pool {
        let shared = Arc::new(Shared { queues: core::array::from_fn(|_| ArrayQueue::new(ROOM)), closing: AtomicBool::new(false) });
        let start = |k: usize| {
            let s = shared.clone();
            std::thread::Builder::new().name(format!("pool {k}")).spawn(move || works(&s)).ok()
        };
        let threads: Vec<_> = (0..threads).filter_map(start).collect();
        let wake = threads.iter().map(|t| t.thread().clone()).collect();
        Pool { shared, threads, wake }
    }

    /// As many threads as there are whole cores, less two: the frame's and the sound's.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn for_this_computer() -> Pool {
        Pool::new(num_cpus::get_physical().saturating_sub(2).max(1))
    }

    pub fn threads(&self) -> usize {
        self.threads.len()
    }

    pub fn ask<T: Send + 'static>(&self, need: Need, f: impl FnOnce(&Wanted<'_>) -> T + Send + 'static) -> Asked<T> {
        let of = Arc::new(Answer { state: AtomicU8::new(WAITING), wanted: AtomicBool::new(true), value: Mutex::new(None) });
        let mine = of.clone();
        let job = Job::Own(Box::new(move || {
            if !mine.wanted.load(Relaxed) {
                return;
            }
            let done = catch_unwind(AssertUnwindSafe(|| f(&Wanted(&mine.wanted))));
            let state = match (done, mine.value.lock()) {
                (Ok(v), Ok(mut into)) => {
                    *into = Some(v);
                    DONE
                }
                _ => FAILED,
            };
            mine.state.store(state, Release);
        }));
        if self.shared.queues[need as usize].push(job).is_err() {
            of.state.store(FAILED, Release);
        }
        self.wake(1);
        Asked { of }
    }

    fn wake(&self, n: usize) {
        // (Each alike: one that is working takes it as told, and looks again before it sleeps.)
        for t in self.wake.iter().take(if n == 1 { usize::MAX } else { n }) {
            t.unpark();
        }
    }

    /// A short loop of the frame itself, shared out, this thread among them. It asks for no memory, and answers whether all went well.
    pub fn each(&self, n: usize, f: impl Fn(usize) + Sync) -> bool {
        let shares = self.threads.len().min(n.saturating_sub(1));
        let l = Loop { f: &f, next: AtomicUsize::new(0), n, shares: AtomicUsize::new(shares), broken: AtomicBool::new(false) };
        // SAFETY: only its time is changed: it lives to the end of this, and no share does (the last lines).
        let at = unsafe { core::mem::transmute::<*const Loop<'_>, *const Loop<'static>>(&raw const l) };
        for _ in 0..shares {
            if self.shared.queues[0].push(Job::Share(at)).is_err() {
                l.shares.fetch_sub(1, Relaxed);
            }
        }
        self.wake(shares.max(2));
        l.run();
        while l.shares.load(Acquire) > 0 {
            match self.shared.pop(0, 1) {
                Some(job) => Shared::run(job),
                None => core::hint::spin_loop(),
            }
        }
        !l.broken.load(Relaxed)
    }

    /// So many jobs done by the one who asks: where there are no threads (a page without them).
    pub fn help(&self, jobs: usize) -> usize {
        (0..jobs).map_while(|_| self.shared.pop(0, 4)).map(Shared::run).count()
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shared.closing.store(true, Relaxed);
        self.wake(1);
        for t in self.threads.drain(..) {
            t.join().ok();
        }
    }
}

fn works(s: &Shared) {
    below_others();
    while !s.closing.load(Relaxed) {
        match s.pop(0, 4) {
            Some(job) => Shared::run(job),
            None => std::thread::park(),
        }
    }
}

#[cfg(windows)]
fn below_others() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }
    const BELOW_NORMAL: i32 = -1;
    // SAFETY: this thread's own handle, and a priority Windows has.
    unsafe { SetThreadPriority(GetCurrentThread(), BELOW_NORMAL) };
}
#[cfg(not(windows))]
fn below_others() {}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicU64;

    fn wait<T>(a: &mut Asked<T>) -> Option<T> {
        loop {
            match a.take() {
                State::Waiting => std::thread::yield_now(),
                State::Done(v) => return Some(v),
                State::Failed => return None,
            }
        }
    }

    #[test]
    fn jobs_answer_or_say_they_failed() {
        let pool = Pool::new(3);
        let mut all: Vec<_> = (0..500u64).map(|k| pool.ask(Need::Ahead, move |_| k * k)).collect();
        assert_eq!(all.iter_mut().filter_map(wait).sum::<u64>(), 41_541_750);
        assert!(wait(&mut pool.ask(Need::Idle, |_| -> u32 { panic!("on purpose") })).is_none());
        assert_eq!(wait(&mut pool.ask(Need::Idle, |_| 1)), Some(1), "the pool goes on");
    }

    #[test]
    fn the_most_needed_first_and_the_unwanted_not_at_all() {
        let pool = Pool::new(0);
        let said = Arc::new(Mutex::new(Vec::new()));
        let say = |what: &'static str| {
            let s = said.clone();
            move |_: &Wanted<'_>| s.lock().expect("ours").push(what)
        };
        let kept = [pool.ask(Need::Idle, say("idle")), pool.ask(Need::ThisFrame, say("frame")), pool.ask(Need::Ahead, say("ahead"))];
        drop(pool.ask(Need::UnderTheFeet, say("unwanted")));
        assert_eq!(pool.help(10), 4);
        assert_eq!(*said.lock().expect("ours"), ["frame", "ahead", "idle"]);
        drop(kept);
    }

    #[test]
    fn a_loop_is_shared_out() {
        let pool = Pool::new(4);
        for n in [0, 1, 2, 1000] {
            let sum = AtomicU64::new(0);
            assert!(pool.each(n, |k| {
                sum.fetch_add(k as u64, Relaxed);
            }));
            assert_eq!(sum.load(Relaxed), (0..n as u64).sum::<u64>());
        }
    }
}
