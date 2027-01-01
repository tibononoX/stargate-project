#![allow(unsafe_code)]

use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering::*};
use core::time::Duration;
use std::panic::{AssertUnwindSafe, Location, catch_unwind};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{JoinHandle, Thread};

use crossbeam_queue::ArrayQueue;

use crate::held::{held, may_wait};

/// Who goes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    ThisFrame,
    UnderTheFeet,
    Ahead,
    Idle,
}
/// How its threads' names begin.
pub const NAMED: &str = "pool ";
const ROOM: usize = 4096;
/// More places than jobs are asked at: their times take no memory in a frame.
const PLACES: usize = 128;

enum Job {
    Own(Box<dyn FnOnce() -> bool + Send>),
    /// A share of a loop that waits for it on its own thread.
    Share(*const Loop<'static>),
    /// The same of a job's own loop, which does not wait for those that never came to it.
    Beside(Arc<Door>),
    /// A hand's, whose room is its own.
    Hand(Arc<dyn Task>),
}
trait Task: Send + Sync {
    /// Whether it went well.
    fn run(&self) -> bool;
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

/// The way into a job's own loop: a share may be come to long after the loop has ended, behind what is needed more, and then finds it shut.
struct Door {
    of: *const Loop<'static>,
    /// How many are within; and `SHUT`.
    within: AtomicUsize,
}
const SHUT: usize = 1 << (usize::BITS - 1);
// SAFETY: its loop is shared by nature (`Loop`'s closure is `Sync`), and read through `enter` alone, between its asker's first line and `shut`'s last.
unsafe impl Send for Door {}
// SAFETY: the same.
unsafe impl Sync for Door {}
impl Door {
    fn enter(&self) {
        if self.within.fetch_add(1, Acquire) & SHUT == 0 {
            // SAFETY: not shut as this one came in: who asked waits in `shut` till it is out again, and the loop lives till then.
            unsafe { &*self.of }.run();
        }
        self.within.fetch_sub(1, Release);
    }
    /// Nobody comes in any more, and those within are waited for.
    fn shut(&self) {
        self.within.fetch_or(SHUT, AcqRel);
        while self.within.load(Acquire) & !SHUT > 0 {
            std::thread::yield_now();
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
    /// How many of them fell.
    pub fell: usize,
}

struct Shared {
    queues: [ArrayQueue<(Job, Place)>; 4],
    closing: AtomicBool,
    /// How many of its other threads work too (`Pool::hands_but`).
    more: AtomicUsize,
    /// How many shares of jobs' own loops (`Job::Beside`) nobody has come to yet.
    late: AtomicUsize,
    /// How long its threads have worked in all, ns; and by where their jobs were asked.
    worked: AtomicU64,
    by: Mutex<Vec<Worked>>,
}
impl Shared {
    fn pop(&self, from: usize, to: usize) -> Option<(Job, Place)> {
        let job = self.queues[from..to].iter().find_map(ArrayQueue::pop);
        if let Some((Job::Beside(_), _)) = job {
            self.late.fetch_sub(1, Relaxed);
        }
        job
    }
    /// A job done by one of its threads, its time told.
    fn timed(&self, (job, place): (Job, Place)) {
        let from = web_time::Instant::now();
        let fell = usize::from(!Shared::run(job));
        let took = from.elapsed();
        self.worked.fetch_add(took.as_nanos() as u64, Relaxed);
        let Ok(mut by) = held(&self.by) else { return };
        let all = match by.iter_mut().find(|w| w.place == place) {
            Some(w) => {
                (w.jobs, w.took, w.fell) = (w.jobs + 1, w.took + took, w.fell + fell);
                w.fell
            }
            None => {
                by.push(Worked { place, jobs: 1, took, fell });
                fell
            }
        };
        drop(by);
        // (Each time there are twice as many: one asked for again and again would fill the log.)
        if fell > 0 && all.is_power_of_two() {
            println!("a job fell, asked for at {place}: {all} there so far");
        }
    }
    /// Whether it went well, as far as it is its own to say.
    fn run(job: Job) -> bool {
        match job {
            Job::Own(f) => f(),
            Job::Hand(h) => h.run(),
            Job::Beside(d) => {
                d.enter();
                true
            }
            Job::Share(l) => {
                // SAFETY: as told at `Job`.
                let l = unsafe { &*l };
                l.run();
                l.shares.fetch_sub(1, Release);
                true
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
    /// An answer that is there already: what may not be made on another thread, made by who asks.
    pub fn there(value: T) -> Asked<T> {
        Asked { of: Arc::new(Answer { state: AtomicU8::new(DONE), wanted: AtomicBool::new(true), value: Mutex::new(Some(value)) }) }
    }
    /// Whether it waits no more: it is there, or it failed.
    pub fn is_there(&self) -> bool {
        self.of.state.load(Acquire) != WAITING
    }
    /// Its answer, once.
    pub fn take(&mut self) -> State<T> {
        match self.of.state.load(Acquire) {
            WAITING => State::Waiting,
            DONE => held(&self.of.value).ok().and_then(|mut v| v.take()).map_or(State::Failed, State::Done),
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
        let Ok(mut room) = held(&self.of.room).or_else(|broken| {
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
            DONE => held(&self.of.room).map_or(At::Failed, |mut r| At::Done(take(&mut r))),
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
    fn run(&self) -> bool {
        let done = catch_unwind(AssertUnwindSafe(|| {
            if let (true, Ok(mut room)) = (self.wanted.load(Relaxed), held(&self.room)) {
                (self.work)(&mut room, &Wanted(&self.wanted));
            }
        }));
        self.state.store(if done.is_ok() { DONE } else { FAILED }, Release);
        done.is_ok()
    }
}

/// The threads that make things, fewer than the computer has and after all else on it, so that it stays usable.
pub struct Pool {
    shared: Arc<Shared>,
    /// Those it started itself, waited for as it is let go of.
    threads: Vec<JoinHandle<()>>,
    /// How each is woken: told by who starts it, or by itself as it begins.
    wake: Vec<Arc<OnceLock<Thread>>>,
    /// Those that could not be started.
    lost: usize,
    /// How many of them, the first, always work.
    always: usize,
    /// Whether they end with it (`asker`'s do not).
    ends: bool,
    /// How much a loop shared out by it is needed: the frame's own, or a job's (`asker_for`).
    need: Need,
}

/// What a thread of a pool does from its start to the pool's end: lived on whatever thread there is for it (`Pool::lives`).
pub type Life = Box<dyn FnOnce() + Send>;
/// A life left in memory for a thread that shares it and nothing else: where, a number a page's message can hold (`site/page/hand.js`).
pub fn left(life: Life) -> usize {
    Box::into_raw(Box::new(life)).expose_provenance()
}
/// The life left there, by whoever was told the number: once.
pub fn found(at: usize) -> Life {
    // SAFETY: `at` is `left`'s, told to one thread alone, which asks once: the box is whole and no other has it.
    unsafe { *Box::from_raw(std::ptr::with_exposed_provenance_mut::<Life>(at)) }
}

impl Pool {
    pub fn new(threads: usize) -> Pool {
        Pool::with_more(threads, 0)
    }
    /// The same, and `more` that work only while all hands are asked for (`all_hands`).
    pub fn with_more(always: usize, more: usize) -> Pool {
        let (mut pool, lives) = Pool::lives(always, more);
        for (k, life) in lives.into_iter().enumerate() {
            match std::thread::Builder::new().name(format!("{NAMED}{k}")).spawn(life) {
                Ok(t) => {
                    let _ = pool.wake[k].set(t.thread().clone());
                    pool.threads.push(t);
                }
                Err(_) => pool.lost += 1,
            }
        }
        pool
    }
    /// The same, its threads started by another: a life for each, those that always work first. In a page, by its Workers (docs/systems/the-page.md); each
    /// is to be begun, or what it is counted on for waits for the others.
    pub fn lives(always: usize, more: usize) -> (Pool, Vec<Life>) {
        let shared = Arc::new(Shared {
            queues: core::array::from_fn(|_| ArrayQueue::new(ROOM)),
            closing: AtomicBool::new(false),
            more: AtomicUsize::new(0),
            late: AtomicUsize::new(0),
            worked: AtomicU64::new(0),
            by: Mutex::new(Vec::with_capacity(PLACES)),
        });
        let wake: Vec<Arc<OnceLock<Thread>>> = (0..always + more).map(|_| Arc::default()).collect();
        let life = |(k, me): (usize, &Arc<OnceLock<Thread>>)| -> Life {
            let (s, me) = (shared.clone(), me.clone());
            Box::new(move || {
                let _ = me.set(std::thread::current());
                works(&s, k.checked_sub(always));
            })
        };
        let lives = wake.iter().enumerate().map(life).collect();
        (Pool { shared, threads: Vec::new(), wake, lost: 0, always, ends: true, need: Need::ThisFrame }, lives)
    }
    /// How many always work and how many more there are, for a computer of so many whole cores and so many threads run at once on them: two left, the
    /// frame's and the sound's.
    pub fn shared_out(cores: usize, at_once: usize) -> [usize; 2] {
        let always = cores.saturating_sub(2).max(1);
        [always, at_once.saturating_sub(2 + always)]
    }

    /// As many threads as there are whole cores, less two: the frame's and the sound's. All hands, as many as run at once on them, less the same two.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn for_this_computer() -> Pool {
        let [always, more] = Pool::shared_out(num_cpus::get_physical(), num_cpus::get());
        Pool::with_more(always, more)
    }
    /// None in a page built without them (`lives`, for one that has): its jobs are done by who asks (`help`).
    #[cfg(target_arch = "wasm32")]
    pub fn for_this_computer() -> Pool {
        Pool::new(0)
    }

    /// The same in a page, told how many threads the computer runs at once: a browser's cannot give way to all else on it as a computer's do (`works`), so
    /// a twentieth are left free, one at least, and one for the page (the owner, 2026-12-23: "don't take ALL the power, like leave 5% or something").
    /// The more give their room to the shaders being compiled, one to each (`hands_but`; `draw/src/apart.js`, by the same count).
    pub fn in_a_page(at_once: usize) -> [usize; 2] {
        let room = at_once.saturating_sub(at_once.div_ceil(20) + 1).max(1);
        let always = Pool::shared_out(at_once / 2, at_once)[0].min(room);
        [always, room - always]
    }

    /// The same threads, to be asked by a job of their own: none is ended as it is let go of.
    pub fn asker(&self) -> Pool {
        self.asker_for(self.need)
    }
    /// The same for a job as needed as so: its loops (`each`) are shared out with whichever threads have nothing more needed to do, behind the frame's own.
    pub fn asker_for(&self, need: Need) -> Pool {
        Pool { shared: self.shared.clone(), threads: Vec::new(), wake: self.wake.clone(), lost: self.lost, always: self.always, ends: false, need }
    }
    /// How many of its threads always work.
    pub fn threads(&self) -> usize {
        self.always.min(self.hands())
    }
    /// Those of its own threads that go after all else on the computer (`late.rs`).
    #[cfg(windows)]
    pub(crate) fn after_others(&self) -> Vec<std::os::windows::io::OwnedHandle> {
        use std::os::windows::io::AsHandle;
        self.threads.iter().take(self.always).filter_map(|t| t.as_handle().try_clone_to_owned().ok()).collect()
    }
    /// All its threads at work, or those alone that always are: while a world is waited for behind a loading screen, whose frames cost nothing, the
    /// computer's other half is of use too.
    pub fn all_hands(&self, on: bool) {
        self.hands_but(if on { 0 } else { usize::MAX });
    }
    /// All its threads but so many, those that always are still at work: the room left to what else the computer does for it (a page's shaders).
    pub fn hands_but(&self, others: usize) {
        let more = self.wake.len().saturating_sub(others).saturating_sub(self.always);
        if self.shared.more.swap(more, Relaxed) < more {
            self.wake(1);
        }
    }
    /// How many there are, all hands asked for.
    pub fn hands(&self) -> usize {
        self.wake.len() - self.lost
    }
    /// How many work now.
    pub fn at_work(&self) -> usize {
        (self.always + self.shared.more.load(Relaxed)).min(self.hands())
    }
    /// How long its threads have worked in all: beside how long has gone by, how much of them a load leaves idle.
    pub fn worked(&self) -> Duration {
        Duration::from_nanos(self.shared.worked.load(Relaxed))
    }
    /// The same by where their jobs were asked, those that took the longest first.
    pub fn worked_by(&self) -> Vec<Worked> {
        let mut by = held(&self.shared.by).map(|b| b.clone()).unwrap_or_default();
        by.sort_by_key(|w| core::cmp::Reverse(w.took));
        by
    }
    /// How many jobs fell on its threads, all told.
    pub fn fell(&self) -> usize {
        held(&self.shared.by).map_or(0, |by| by.iter().map(|w| w.fell).sum())
    }

    #[track_caller]
    pub fn ask<T: Send + 'static>(&self, need: Need, f: impl FnOnce(&Wanted<'_>) -> T + Send + 'static) -> Asked<T> {
        let of = Arc::new(Answer { state: AtomicU8::new(WAITING), wanted: AtomicBool::new(true), value: Mutex::new(None) });
        let mine = of.clone();
        let job = Job::Own(Box::new(move || {
            if !mine.wanted.load(Relaxed) {
                return true;
            }
            let done = catch_unwind(AssertUnwindSafe(|| f(&Wanted(&mine.wanted))));
            let state = match (done, held(&mine.value)) {
                (Ok(v), Ok(mut into)) => {
                    *into = Some(v);
                    DONE
                }
                _ => FAILED,
            };
            mine.state.store(state, Release);
            state == DONE
        }));
        if self.shared.queues[need as usize].push((job, Location::caller())).is_err() {
            of.state.store(FAILED, Release);
        }
        self.wake(1);
        Asked { of }
    }

    fn wake(&self, n: usize) {
        // (Each alike: one that is working takes it as told, and looks again before it sleeps.)
        // (One that has not begun looks before it sleeps too.)
        for t in self.wake.iter().take(if n == 1 { usize::MAX } else { n }).filter_map(|t| t.get()) {
            t.unpark();
        }
    }

    /// A short loop of the frame itself, shared out, this thread among them. It asks for no memory, and answers whether all went well.
    #[track_caller]
    pub fn each(&self, n: usize, f: impl Fn(usize) + Sync) -> bool {
        if self.need != Need::ThisFrame {
            return self.each_beside(n, &f);
        }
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
                Some((job, _)) => _ = Shared::run(job),
                None => core::hint::spin_loop(),
            }
        }
        !l.broken.load(Relaxed)
    }

    /// The same for a job (`asker_for`): half the threads at most while one plays, the rest left to the frame's own loops.
    #[track_caller]
    fn each_beside(&self, n: usize, f: &(dyn Fn(usize) + Sync)) -> bool {
        let hands = if self.shared.more.load(Relaxed) > 0 { self.at_work() } else { self.at_work().div_ceil(2) };
        // (No more than there are hands for: with every thread at work nobody comes to them, and a line full of them takes no job in any more.)
        let shares = hands.min(n.saturating_sub(1)).min(hands.saturating_sub(self.shared.late.load(Relaxed)));
        let l = Loop { f, next: AtomicUsize::new(0), n, shares: AtomicUsize::new(0), broken: AtomicBool::new(false) };
        if shares > 0 {
            // SAFETY: only its time is changed: nobody is within it past `shut`, and none of what is between can fail (`run` catches what its closure does).
            let of = unsafe { core::mem::transmute::<*const Loop<'_>, *const Loop<'static>>(&raw const l) };
            let door = Arc::new(Door { of, within: AtomicUsize::new(0) });
            for _ in 0..shares {
                // (Told before it is there to be taken. No room for it: the others do its part.)
                self.shared.late.fetch_add(1, Relaxed);
                if self.shared.queues[self.need as usize].push((Job::Beside(door.clone()), Location::caller())).is_err() {
                    self.shared.late.fetch_sub(1, Relaxed);
                }
            }
            self.wake(shares.max(2));
            l.run();
            door.shut();
        } else {
            l.run();
        }
        !l.broken.load(Relaxed)
    }

    /// So many jobs done by the one who asks: where there are no threads (a page without them).
    pub fn help(&self, jobs: usize) -> usize {
        (0..jobs).map_while(|_| self.shared.pop(0, 4)).fold(0, |n, (job, _)| {
            Shared::run(job);
            n + 1
        })
    }
    /// The same, for so many ms, or till none is left; nothing where it has threads.
    pub fn lend(&self, ms: u64) {
        let from = web_time::Instant::now();
        while self.threads() == 0 && from.elapsed() < Duration::from_millis(ms) && self.help(1) > 0 {}
    }
    /// A moment given to what is made beside: slept, where threads make it; in a page, whose own thread cannot sleep, spent making it with them, if any.
    pub fn rest(&self, ms: u64) {
        if !cfg!(target_arch = "wasm32") {
            return std::thread::sleep(Duration::from_millis(ms));
        }
        let from = web_time::Instant::now();
        while from.elapsed() < Duration::from_millis(ms) {
            if self.help(1) == 0 {
                if self.threads() == 0 {
                    return;
                }
                core::hint::spin_loop();
            }
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        if !self.ends {
            return;
        }
        self.shared.closing.store(true, Relaxed);
        self.wake(1);
        for t in self.threads.drain(..) {
            t.join().ok();
        }
    }
}

/// A thread's life: `more`, one of those that work only while all hands are asked for (and then beside all else on the computer, not after it).
/// `more`: which of those that do not always work it is, if it is one.
fn works(s: &Shared, more: Option<usize>) {
    may_wait();
    if more.is_none() {
        below_others();
    }
    while !s.closing.load(Relaxed) {
        match if more.is_some_and(|k| k >= s.more.load(Relaxed)) { None } else { s.pop(0, 4) } {
            Some(job) => s.timed(job),
            None => std::thread::park(),
        }
    }
}

#[cfg(windows)]
pub(crate) const BELOW_NORMAL: i32 = -1;
#[cfg(windows)]
pub(crate) const ABOVE_NORMAL: i32 = 1;
/// How a thread goes beside the others on the computer: this one, or the one told.
#[cfg(windows)]
pub(crate) fn goes(thread: Option<std::os::windows::io::RawHandle>, priority: i32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> std::os::windows::io::RawHandle;
        fn SetThreadPriority(thread: std::os::windows::io::RawHandle, priority: i32) -> i32;
    }
    // SAFETY: this thread's own handle, or one its caller keeps open; a priority Windows has.
    unsafe { SetThreadPriority(thread.unwrap_or_else(|| GetCurrentThread()), priority) };
}
#[cfg(windows)]
fn below_others() {
    goes(None, BELOW_NORMAL);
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
        while pool.fell() < 1 {
            std::thread::yield_now();
        }
        assert_eq!(wait(&mut pool.ask(Need::Idle, |_| 1)), Some(1), "the pool goes on");
    }

    #[test]
    fn a_job_may_ask_for_others() {
        let pool = Pool::new(2);
        let asks = pool.asker();
        let mut both = pool.ask(Need::Ahead, move |_| [1, 2].map(|k| asks.ask(Need::Ahead, move |_| 10 * k)));
        assert_eq!(wait(&mut both).map(|[mut a, mut b]| (wait(&mut a), wait(&mut b))), Some((Some(10), Some(20))));
        assert_eq!(wait(&mut pool.ask(Need::Idle, |_| 1)), Some(1), "its threads go on");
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
    fn lives_lived_by_another_s_threads_do_the_same() {
        let (pool, lives) = Pool::lives(2, 1);
        assert_eq!((pool.threads(), pool.hands(), lives.len()), (2, 3, 3));
        // (Asked before any has begun: done all the same.)
        let mut early = pool.ask(Need::Ahead, |_| 7);
        // (Each told where its life is, as a page tells its Workers.)
        let threads: Vec<_> = lives.into_iter().map(left).map(|at| std::thread::spawn(move || found(at)())).collect();
        assert_eq!(wait(&mut early), Some(7));
        for k in 0..200u64 {
            assert_eq!(wait(&mut pool.ask(Need::Ahead, move |_| k + 1)), Some(k + 1));
        }
        assert!(pool.each(1000, |_| {}));
        assert!(matches!(Asked::there(3).take(), State::Done(3)));
        drop(pool);
        assert!(threads.into_iter().all(|t| t.join().is_ok()), "they end with their pool");
    }

    #[test]
    fn two_are_left_for_the_frame_and_the_sound() {
        assert_eq!([[8, 16], [4, 8], [4, 4], [2, 4], [1, 2]].map(|[c, t]| Pool::shared_out(c, t)), [[6, 8], [2, 4], [2, 0], [1, 1], [1, 0]]);
    }

    #[test]
    fn a_page_s_leave_one_thread_in_twenty_free() {
        assert_eq!([32, 16, 8, 4, 2, 1].map(Pool::in_a_page), [[14, 15], [6, 8], [2, 4], [1, 1], [1, 0], [1, 0]]);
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
        // (Room left to others, one thread each; the one that always works is never theirs.)
        assert_eq!([0, 1, 3, 4, 90].map(|n| (pool.hands_but(n), pool.at_work()).1), [4, 3, 1, 1, 1]);
        pool.hands_but(1);
        let met = Arc::new(std::sync::Barrier::new(3));
        let mut all: Vec<_> = (0..3).map(|_| met.clone()).map(|m| pool.ask(Need::Ahead, move |_| m.wait().is_leader())).collect();
        assert_eq!(all.iter_mut().filter_map(wait).filter(|leads| *leads).count(), 1, "three at once");
    }

    #[test]
    fn a_job_s_loop_is_shared_out_and_waits_for_nobody_else() {
        let pool = Pool::new(4);
        // (Eight such jobs on four threads, each with loops of its own: every share is come to late, or never.)
        let mut all: Vec<_> = (0..8u64)
            .map(|j| {
                let asks = pool.asker_for(Need::Idle);
                pool.ask(Need::Ahead, move |_| {
                    (0..200u64).all(|n| {
                        let sum = AtomicU64::new(0);
                        let well = asks.each(n as usize, |k| {
                            sum.fetch_add(k as u64 + j, Relaxed);
                        });
                        well && sum.load(Relaxed) == n * n.saturating_sub(1) / 2 + n * j
                    })
                })
            })
            .collect();
        assert!(all.iter_mut().all(|a| wait(a) == Some(true)));
        // (Its threads are of use to it: two that wait for each other.)
        let met = std::sync::Barrier::new(2);
        assert!(pool.asker_for(Need::Ahead).each(2, |_| {
            met.wait();
        }));
        assert!(!pool.asker_for(Need::Ahead).each(9, |k| assert!(k != 5, "on purpose")), "one that fails is told");
    }

    #[test]
    fn a_job_s_loops_leave_room_for_other_jobs() {
        // (Its one thread is at the job itself: nobody comes to any share of its loops.)
        let pool = Pool::new(1);
        let asks = pool.asker_for(Need::Ahead);
        let mut after = pool.ask(Need::Ahead, move |_| {
            assert!((0..2 * ROOM).all(|_| asks.each(9, |_| {})));
            (0..100u64).map(|k| asks.ask(Need::Ahead, move |_| k)).collect::<Vec<_>>()
        });
        let mut all = wait(&mut after).expect("its loops done");
        assert_eq!(all.iter_mut().map(wait).collect::<Option<Vec<_>>>().map(|v| v.iter().sum::<u64>()), Some(4950), "none was refused");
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
