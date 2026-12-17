use std::sync::Mutex;

use base::jobs::Pool;

/// Who works the map's cells out: the pool's threads with the one who asks, or that one alone.
#[derive(Clone, Copy)]
pub struct Crew<'a>(pub Option<&'a Pool>);

/// So many cells at once.
const SHARE: usize = 256;

impl Crew<'_> {
    /// A list, each of its numbers worked out from its place alone: the same whoever does it, in whatever order.
    pub fn fill<T: Clone + Default + Send>(&self, n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
        let Some(pool) = self.0 else { return (0..n).map(f).collect() };
        let mut out = vec![T::default(); n];
        let shares: Vec<Mutex<&mut [T]>> = out.chunks_mut(SHARE).map(Mutex::new).collect();
        let whole = pool.each(shares.len(), |k| {
            if let Ok(mut share) = shares[k].lock() {
                share.iter_mut().enumerate().for_each(|(i, v)| *v = f(k * SHARE + i));
            }
        });
        assert!(whole, "a share of the map's cells was not worked out");
        drop(shares);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_the_same_whoever_makes_it() {
        let pool = Pool::new(3);
        for n in [0, 1, 255, 1000] {
            assert_eq!(Crew(Some(&pool)).fill(n, |k| k * k), Crew(None).fill(n, |k| k * k));
        }
    }
}
