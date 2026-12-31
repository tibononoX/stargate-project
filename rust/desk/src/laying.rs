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
/// What may be laid by `beside`: what may go from thread to thread; in a page with threads anything, as it stays where it is made.
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
pub trait Laid: Send + 'static {}
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
impl<T: Send + 'static> Laid for T {}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub trait Laid: 'static {}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
impl<T: 'static> Laid for T {}
impl<A: Send + 'static, B: Laid> Laying<A, B> {
    /// Whether it was made, and is on its way to the card or there.
    pub fn is_laid(&self) -> bool {
        matches!(self, Laying::Laid(_))
    }
    /// It, once it is on the card: `lay` puts it there, on the pool's threads where there is a frame to keep (`played`); else here, at once.
    pub fn take(&mut self, (device, queue): (&wgpu::Device, &draw::writes::Queue), played: Option<&Pool>, lay: fn(&wgpu::Device, &draw::writes::Queue, A) -> B) -> State<B> {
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
/// The card, as a job of one's own holds it (`base::jobs::Hand`), to put there itself what it makes. In a page with threads it has none: what it made (`A`) is
/// put there (`B`) by the frame that takes it.
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
mod held {
    pub struct Held(wgpu::Device);
    pub struct Put<A, B>(B, std::marker::PhantomData<fn(A)>);
    impl Held {
        pub fn of(device: &wgpu::Device) -> Held {
            Held(device.clone())
        }
        pub fn put<A, B>(&self, made: A, lay: fn(&wgpu::Device, &A) -> B) -> Put<A, B> {
            Put(lay(&self.0, &made), std::marker::PhantomData)
        }
    }
    impl<A, B> Put<A, B> {
        pub fn taken(self, _: &wgpu::Device, _: fn(&wgpu::Device, &A) -> B) -> B {
            self.0
        }
    }
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
mod held {
    pub struct Held;
    pub struct Put<A, B>(A, std::marker::PhantomData<fn() -> B>);
    impl Held {
        pub fn of(_: &wgpu::Device) -> Held {
            Held
        }
        pub fn put<A, B>(&self, made: A, _: fn(&wgpu::Device, &A) -> B) -> Put<A, B> {
            Put(made, std::marker::PhantomData)
        }
    }
    impl<A, B> Put<A, B> {
        pub fn taken(self, device: &wgpu::Device, lay: fn(&wgpu::Device, &A) -> B) -> B {
            lay(device, &self.0)
        }
    }
}
pub use held::{Held, Put};
/// What the card may still draw from in the frames sent already, let go of on a job's thread once none of them does: let go of at once, its last holder
/// was the card's list of those frames, and the frame that next looked there gave back a world's gigabyte itself (456 ms, 2026-12-25).
/// Each when its own time comes, one a frame.
pub struct Leaving<T>(std::collections::VecDeque<(T, u32)>);
/// So many frames after its last: more than are ever on their way to the window.
const GONE: u32 = 12;
impl<T> Default for Leaving<T> {
    fn default() -> Self {
        Leaving(Default::default())
    }
}
impl<T> Leaving<T> {
    pub fn let_go(&mut self, what: T) {
        self.0.push_back((what, 0));
    }
    /// A frame more: the first of them, if its time has come.
    fn gone(&mut self) -> Option<T> {
        self.0.iter_mut().for_each(|w| w.1 += 1);
        self.0.pop_front_if(|w| w.1 > GONE).map(|w| w.0)
    }
}
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
impl<T: Send + 'static> Leaving<T> {
    /// A frame more: what may go let go of on a job's thread.
    pub fn beat(&mut self, pool: &Pool) {
        if let Some(gone) = self.gone() {
            drop(beside(pool, Need::Ahead, move || drop(gone)));
        }
    }
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
impl<T> Leaving<T> {
    pub fn beat(&mut self, _: &Pool) {
        self.gone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All let go of at once goes some frames on, one a frame, none forgotten nor before its time.
    #[test]
    fn what_is_left_goes_one_a_frame_once_no_frame_draws_from_it() {
        let mut l = Leaving::default();
        (0..3).for_each(|k| l.let_go(k));
        let gone: Vec<Option<i32>> = (0..GONE + 5).map(|_| l.gone()).collect();
        assert!(gone[..GONE as usize].iter().all(Option::is_none));
        assert_eq!(gone[GONE as usize..], [Some(0), Some(1), Some(2), None, None]);
    }
}
