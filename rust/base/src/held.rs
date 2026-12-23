//! A lock that any thread may take, the one that draws the frame among them.
use std::sync::{LockResult, Mutex, MutexGuard};

/// Taken as `Mutex::lock` takes it. In a page with threads (docs/systems/the-page.md) its own thread may not wait, or the browser stops the game there: it
/// tries again until the lock is free, as short as our locks are held. Whatever the frame's thread may take is taken by this.
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
pub fn held<T: ?Sized>(m: &Mutex<T>) -> LockResult<MutexGuard<'_, T>> {
    m.lock()
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub fn held<T: ?Sized>(m: &Mutex<T>) -> LockResult<MutexGuard<'_, T>> {
    use std::sync::TryLockError::{Poisoned, WouldBlock};
    if WAITS.get() {
        return m.lock();
    }
    loop {
        match m.try_lock() {
            Ok(it) => return Ok(it),
            Err(Poisoned(broken)) => return Err(broken),
            Err(WouldBlock) => core::hint::spin_loop(),
        }
    }
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
thread_local! {
    /// Whether this thread may wait: a job's may.
    static WAITS: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}
/// Told by a job's thread as it begins: it may wait.
pub(crate) fn may_wait() {
    #[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
    WAITS.set(true);
}
