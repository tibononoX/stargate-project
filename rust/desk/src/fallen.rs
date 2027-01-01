//! What is left out because its job falls: each thing asked for once more, no oftener, and a ride that is given up waiting for what never comes
//! (docs/systems/a-worlds-load.md). One whose job fell was asked for again at every frame: a fault that comes back each time would have kept a wormhole up for ever.
use std::time::{Duration, Instant};

/// The things whose job fell once.
pub(crate) struct Fallen<K>(Vec<K>);
impl<K> Default for Fallen<K> {
    fn default() -> Fallen<K> {
        Fallen(Vec::new())
    }
}
impl<K: PartialEq + core::fmt::Debug> Fallen<K> {
    /// The job of this one fell: whether it is asked for again. Not the second time.
    pub fn again(&mut self, k: K) -> bool {
        if self.0.contains(&k) {
            println!("left out, its job having fallen twice: {k:?}");
            return false;
        }
        self.0.push(k);
        true
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// So many jobs fallen while one waits, and so long gone by since: what is still waited for then never comes.
const MANY: usize = 3;
const AFTER: Duration = Duration::from_secs(30);
/// Whether a wait is hung on jobs that fall, whatever they make: those few things with no word of their own for it (`Fallen`).
pub(crate) struct Hung {
    before: usize,
    since: Option<Instant>,
}
impl From<usize> for Hung {
    /// It begins as so many had fallen (`Pool::fell`).
    fn from(before: usize) -> Hung {
        Hung { before, since: None }
    }
}
impl Hung {
    pub fn is(&mut self, fell: usize, now: Instant) -> bool {
        if fell < self.before + MANY {
            return false;
        }
        now.saturating_duration_since(*self.since.get_or_insert(now)) > AFTER
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_whose_job_falls_is_asked_for_once_more() {
        let mut f = Fallen::default();
        assert!(f.again(1) && f.again(2) && !f.again(1) && !f.again(1));
        f.clear();
        assert!(f.again(1), "another world's");
    }
    #[test]
    fn a_wait_is_given_up_once_jobs_keep_falling_and_not_for_one_or_two() {
        let (mut h, t) = (Hung::from(5), Instant::now());
        let s = |s: u64| t + Duration::from_secs(s);
        assert!(!h.is(7, t) && !h.is(7, s(500)), "two fell: asked for again, and come");
        assert!(!h.is(8, s(500)) && !h.is(20, s(529)) && h.is(20, s(531)));
    }
}
