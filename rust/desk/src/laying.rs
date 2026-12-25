//! What a job makes put on the card by a job too, and no frame waits for it.
use base::jobs::{Asked, Need, Pool, State};

/// What makes or lets go of the card's things, done on a job's thread. In a page with threads those things stay with the thread that made them
/// (docs/systems/the-page.md): done here, at once.
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
#[track_caller]
pub fn beside<T: Send + 'static>(pool: &Pool, need: Need, f: impl FnOnce() -> T + Send + 'static) -> Asked<T> {
    pool.ask(need, move |_| f())
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub fn beside<T>(_: &Pool, _: Need, f: impl FnOnce() -> T) -> Asked<T> {
    Asked::there(f())
}
/// Between two large things a job makes on the card: the card's memory is one thread's at a time, and the frame has its turn at it (400 MB asked for at
/// once held it up for 35 ms: 2026-12-25).
pub fn gives_way() {
    if !cfg!(target_arch = "wasm32") {
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
}
/// What a job makes (`A`), then as it is on the card (`B`: its buffers, its pictures): played on, put there on a job's thread too, and no frame waits
/// for it (the woods' own took 200 ms of the frame another world's frame takes the jumper in, 2026-12-25).
pub enum Laying<A, B> {
    Made(Asked<A>),
    Laid(Asked<B>),
}
impl<A: Send + 'static, B: Send + 'static> Laying<A, B> {
    /// Whether it was made, and is on its way to the card or there.
    pub fn is_laid(&self) -> bool {
        matches!(self, Laying::Laid(_))
    }
    /// It, once it is on the card: `lay` puts it there, on the pool's threads where there is a frame to keep (`played`); else here, at once.
    pub fn take(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), played: Option<&Pool>, lay: fn(&wgpu::Device, &wgpu::Queue, A) -> B) -> State<B> {
        let made = match self {
            Laying::Laid(b) => return b.take(),
            Laying::Made(a) => match a.take() {
                State::Done(made) => made,
                State::Waiting => return State::Waiting,
                State::Failed => return State::Failed,
            },
        };
        let Some(pool) = played else { return State::Done(lay(device, queue, made)) };
        let (device, queue) = (device.clone(), queue.clone());
        *self = Laying::Laid(beside(pool, Need::Ahead, move || lay(&device, &queue, made)));
        State::Waiting
    }
}
/// What the card may still draw from in the frames sent already, let go of on a job's thread once none of them does: let go of at once, its last holder
/// was the card's list of those frames, and the frame that next looked there gave back a world's gigabyte itself (456 ms, 2026-12-25).
pub struct Leaving<T>(Option<(T, u32)>);
/// So many frames after its last: more than are ever on their way to the window.
const GONE: u32 = 12;
impl<T> Default for Leaving<T> {
    fn default() -> Self {
        Leaving(None)
    }
}
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
impl<T: Send + 'static> Leaving<T> {
    pub fn let_go(&mut self, pool: &Pool, what: T) {
        let before = self.0.replace((what, 0));
        if before.is_some() {
            drop(beside(pool, Need::Ahead, move || drop(before)));
        }
    }
    /// A frame more.
    pub fn beat(&mut self, pool: &Pool) {
        if let Some((_, frames)) = &mut self.0 {
            *frames += 1;
        }
        let gone = self.0.take_if(|w| w.1 > GONE);
        if gone.is_some() {
            drop(beside(pool, Need::Ahead, move || drop(gone)));
        }
    }
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
impl<T> Leaving<T> {
    pub fn let_go(&mut self, _: &Pool, what: T) {
        self.0 = Some((what, 0));
    }
    pub fn beat(&mut self, _: &Pool) {
        if let Some((_, frames)) = &mut self.0 {
            *frames += 1;
        }
        self.0.take_if(|w| w.1 > GONE);
    }
}
