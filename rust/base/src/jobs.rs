#![allow(unsafe_code)]

use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering::*};
use core::time::Duration;
use std::panic::{AssertUnwindSafe, Location, catch_unwind};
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
/// More places than jobs are asked at: their times take no memory in a frame.
const PLACES: usize = 128;

enum Job {
    Own(Box<dyn FnOnce() + Send>),
    /// A share of a loop that waits for it on its own thread.
    Share(*const Loop<'static>),
    /// A hand's, whose room is its own.
    Hand(Arc<dyn Task>),
}
trait Task: Send + Sync {
    fn run(&self);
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

/// Where in our own text a job was asked.
type Place = &'static Location<'static>;
/// The jobs asked at one place: how many were done, and how long they took in all.
#[derive(Clone, Copy, Debug)]
pub struct Worked {
    pub place: Place,
    pub jobs: usize,
    pub took: Duration,
}

struct Shared {
    queues: [ArrayQueue<(Job, Place)>; 4],
    closing: AtomicBool,
    /// Whether its other threads work too (`Pool::all_hands`).
    all: AtomicBool,
    /// How long its threads have worked in all, ns; and by where their jobs were asked.
    worked: AtomicU64,
    by: Mutex<Vec<Worked>>,
}
impl Shared {
    fn pop(&self, from: usize, to: usize) -> Option<(Job, Place)> {
        self.queues[from..to].iter().find_map(ArrayQueue::pop)
    }
    /// A job done by one of its threads, its time told.
    fn timed(&self, (job, place): (Job, Place)) {
        let from = web_time::Instant::now();
        Shared::run(job);
        let took = from.elapsed();
        self.worked.fetch_add(took.as_nanos() as u64, Relaxed);
        let Ok(mut by) = self.by.lock() else { return };
        match by.iter_mut().find(|w| w.place == place) {
            Some(w) => (w.jobs, w.took) = (w.jobs + 1, w.took + took),
            None => by.push(Worked { place, jobs: 1, took }),
        }
    }
    fn run(job: Job) {
        match job {
            Job::Own(f) => f(),
            Job::Hand(h) => h.run(),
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

/// One who does the same work again and again, in a room of its own: asking it takes no memory, so that a frame may.
pub struct Hand<R> {
    of: Arc<HandOf<R>>,
}
struct HandOf<R> {
    state: AtomicU8,
    wanted: AtomicBool,
    room: Mutex<R>,
    work: fn(&mut R, &Wanted<'_>),
}
/// Where a hand is with what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At<T> {
    /// Nothing asked, or its answer was taken.
    Free,
    Working,
    Done(T),
    Failed,
}
const FREE: u8 = 3;
impl<R: Send + 'static> Hand<R> {
    pub fn new(room: R, work: fn(&mut R, &Wanted<'_>)) -> Hand<R> {
        Hand { of: Arc::new(HandOf { state: AtomicU8::new(FREE), wanted: AtomicBool::new(false), room: Mutex::new(room), work }) }
    }
    /// Its work told in its room, then asked. False: it is at work, or the pool has no room left.
    #[track_caller]
    pub fn ask(&self, pool: &Pool, need: Need, tell: impl FnOnce(&mut R)) -> bool {
        if self.of.state.load(Acquire) == WAITING {
            return false;
        }
        let Ok(mut room) = self.of.room.lock().or_else(|broken| {
            self.of.room.clear_poison();
            Ok::<_, ()>(broken.into_inner())
        }) else {
            return false;
        };
        tell(&mut room);
        drop(room);
        self.of.wanted.store(true, Relaxed);
        self.of.state.store(WAITING, Release);
        if pool.shared.queues[need as usize].push((Job::Hand(self.of.clone()), Location::caller())).is_err() {
            self.of.state.store(FREE, Release);
            return false;
        }
        pool.wake(1);
        true
    }
    /// What it has done, taken from its room: once, and it is free again.
    pub fn take<T>(&self, take: impl FnOnce(&mut R) -> T) -> At<T> {
        let out = match self.of.state.load(Acquire) {
            FREE => return At::Free,
            WAITING => return At::Working,
            DONE => self.of.room.lock().map_or(At::Failed, |mut r| At::Done(take(&mut r))),
            _ => At::Failed,
        };
        self.of.state.store(FREE, Release);
        out
    }
    /// No longer wanted: not begun if it had not, told so if it had; it then ends as if done.
    pub fn stop(&self) {
        self.of.wanted.store(false, Relaxed);
    }
}
impl<R: Send> Task for HandOf<R> {
    fn run(&self) {
        let done = catch_unwind(AssertUnwindSafe(|| {
            if let (true, Ok(mut room)) = (self.wanted.load(Relaxed), self.room.lock()) {
                (self.work)(&mut room, &Wanted(&self.wanted));
            }
        }));
        self.state.store(if done.is_ok() { DONE } else { FAILED }, Release);
    }
}

/// The threads that make things, fewer than the computer has and after all else on it, so that it stays usable.
pub struct Pool {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
    wake: Vec<Thread>,
    /// How many of them, the first, always work.
    always: usize,
}

impl Pool {
    pub fn new(threads: usize) -> Pool {
        Pool::with_more(threads, 0)
    }
    /// The same, and `more` that work only while all hands are asked for (`all_hands`).
    pub fn with_more(always: usize, more: usize) -> Pool {
        let shared = Arc::new(Shared {
            queues: core::array::from_fn(|_| ArrayQueue::new(ROOM)),
            closing: AtomicBool::new(false),
            all: AtomicBool::new(false),
            worked: AtomicU64::new(0),
            by: Mutex::new(Vec::with_capacity(PLACES)),
        });
        let start = |k: usize| {
            let s = shared.clone();
            std::thread::Builder::new().name(format!("pool {k}")).spawn(move || works(&s, k >= always)).ok()
        };
        let threads: Vec<_> = (0..always + more).filter_map(start).collect();
        let wake = threads.iter().map(|t| t.thread().clone()).collect();
        Pool { shared, threads, wake, always }
    }

    /// As many threads as there are whole cores, less two: the frame's and the sound's. All hands, as many as run at once on them, less the same two.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn for_this_computer() -> Pool {
        let always = num_cpus::get_physical().saturating_sub(2).max(1);
        Pool::with_more(always, num_cpus::get().saturating_sub(2 + always))
    }
    /// None in a page, till it has threads: its jobs are done by who asks (`help`).
    #[cfg(target_arch = "wasm32")]
    pub fn for_this_computer() -> Pool {
        Pool::new(0)
    }

    /// How many of its threads always work.
    pub fn threads(&self) -> usize {
        self.always.min(self.threads.len())
    }
    /// All its threads at work, or those alone that always are: while a world is waited for behind a loading screen, whose frames cost nothing, the
    /// computer's other half is of use too.
    pub fn all_hands(&self, on: bool) {
        if self.shared.all.swap(on, Relaxed) != on && on {
            self.wake(1);
        }
    }
    /// How many there are, all hands asked for.
    pub fn hands(&self) -> usize {
        self.threads.len()
    }
    /// How many work now.
    pub fn at_work(&self) -> usize {
        if self.shared.all.load(Relaxed) { self.threads.len() } else { self.threads() }
    }
    /// How long its threads have worked in all: beside how long has gone by, how much of them a load leaves idle.
    pub fn worked(&self) -> Duration {
        Duration::from_nanos(self.shared.worked.load(Relaxed))
    }
    /// The same by where their jobs were asked, those that took the longest first.
    pub fn worked_by(&self) -> Vec<Worked> {
        let mut by = self.shared.by.lock().map(|b| b.clone()).unwrap_or_default();
        by.sort_by_key(|w| core::cmp::Reverse(w.took));
        by
    }

    #[track_caller]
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
        if self.shared.queues[need as usize].push((job, Location::caller())).is_err() {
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
    #[track_caller]
    pub fn each(&self, n: usize, f: impl Fn(usize) + Sync) -> bool {
        let shares = self.at_work().min(n.saturating_sub(1));
        let l = Loop { f: &f, next: AtomicUsize::new(0), n, shares: AtomicUsize::new(shares), broken: AtomicBool::new(false) };
        // SAFETY: only its time is changed: it lives to the end of this, and no share does (the last lines).
        let at = unsafe { core::mem::transmute::<*const Loop<'_>, *const Loop<'static>>(&raw const l) };
        for _ in 0..shares {
            if self.shared.queues[0].push((Job::Share(at), Location::caller())).is_err() {
                l.shares.fetch_sub(1, Relaxed);
            }
        }
        self.wake(shares.max(2));
        l.run();
        while l.shares.load(Acquire) > 0 {
            match self.shared.pop(0, 1) {
                Some((job, _)) => Shared::run(job),
                None => core::hint::spin_loop(),
            }
        }
        !l.broken.load(Relaxed)
    }

    /// So many jobs done by the one who asks: where there are no threads (a page without them).
    pub fn help(&self, jobs: usize) -> usize {
        (0..jobs).map_while(|_| self.shared.pop(0, 4)).map(|(job, _)| Shared::run(job)).count()
    }
    /// The same, for so many ms, or till none is left; nothing where it has threads.
    pub fn lend(&self, ms: u64) {
        let from = web_time::Instant::now();
        while self.threads() == 0 && from.elapsed() < Duration::from_millis(ms) && self.help(1) > 0 {}
    }
    /// A moment given to what is made beside: slept, where threads make it; in a page, which has none, spent making it.
    pub fn rest(&self, ms: u64) {
        if cfg!(target_arch = "wasm32") {
            self.lend(ms);
        } else {
            std::thread::sleep(Duration::from_millis(ms));
        }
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

/// A thread's life: `more`, one of those that work only while all hands are asked for (and then beside all else on the computer, not after it).
fn works(s: &Shared, more: bool) {
    if !more {
        below_others();
    }
    while !s.closing.load(Relaxed) {
        match if more && !s.all.load(Relaxed) { None } else { s.pop(0, 4) } {
            Some(job) => s.timed(job),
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
    fn a_hand_works_again_and_again() {
        let pool = Pool::new(2);
        let hands: Vec<_> = (0..3u64).map(|k| Hand::new((k, 0u64), |r, _| r.1 = if r.0 == 7 { panic!("on purpose") } else { r.0 * r.0 })).collect();
        let wait = |h: &Hand<(u64, u64)>| loop {
            match h.take(|r| r.1) {
                At::Working => std::thread::yield_now(),
                at => return at,
            }
        };
        assert_eq!(hands[0].take(|r| r.1), At::Free);
        for k in [1, 5, 7, 9] {
            for h in &hands {
                assert!(h.ask(&pool, Need::Ahead, |r| r.0 = k));
            }
            for h in &hands {
                assert_eq!(wait(h), if k == 7 { At::Failed } else { At::Done(k * k) });
                assert_eq!(h.take(|r| r.1), At::Free);
            }
        }
    }

    #[test]
    fn its_jobs_times_are_told_by_where_they_were_asked() {
        let pool = Pool::new(2);
        let long = || std::thread::sleep(Duration::from_millis(3));
        let mut first: Vec<_> = (0..4).map(|_| pool.ask(Need::Ahead, move |_| long())).collect();
        let hand = Hand::new((), |(), _| {});
        assert!(hand.ask(&pool, Need::Idle, |()| {}));
        first.iter_mut().for_each(|a| assert!(wait(a).is_some()));
        while hand.take(|()| {}) == At::Working {
            std::thread::yield_now();
        }
        // (An answer comes just before its time is told: its thread is done with it once the next is.)
        while pool.worked_by().iter().map(|w| w.jobs).sum::<usize>() < 5 {
            std::thread::yield_now();
        }
        let by = pool.worked_by();
        assert_eq!(by.iter().map(|w| w.jobs).collect::<Vec<_>>(), [4, 1], "two places, the longest first");
        assert!(by[0].took >= Duration::from_millis(12) && by[0].place.file().ends_with("jobs.rs"));
        assert_eq!(by.iter().map(|w| w.took).sum::<Duration>(), pool.worked());
    }

    #[test]
    fn all_hands_work_only_while_they_are_asked_for() {
        let pool = Pool::with_more(1, 3);
        // (Four jobs that each wait for the others: one thread alone never ends them.)
        let met = Arc::new(std::sync::Barrier::new(4));
        let ask = |pool: &Pool| (0..4).map(|_| (met.clone(), ())).map(|(m, ())| pool.ask(Need::Ahead, move |_| m.wait().is_leader())).collect::<Vec<_>>();
        assert_eq!((pool.threads(), pool.at_work()), (1, 1));
        let mut all = ask(&pool);
        std::thread::sleep(Duration::from_millis(5));
        assert!(all.iter_mut().all(|a| matches!(a.take(), State::Waiting)));
        pool.all_hands(true);
        assert_eq!(all.iter_mut().filter_map(wait).filter(|leads| *leads).count(), 1);
        assert_eq!((pool.threads(), pool.at_work()), (1, 4));
        pool.all_hands(false);
        assert_eq!(wait(&mut pool.ask(Need::Idle, |_| 1)), Some(1), "the one goes on");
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
