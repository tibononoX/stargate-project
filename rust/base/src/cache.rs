use core::hash::Hash;
use std::collections::HashMap;

/// What a cache keeps by: a place, and the larger one that stands for it meanwhile.
pub trait Place: Copy + Eq + Hash {
    fn above(self) -> Option<Self>;
}

pub enum Found<'a, K, V> {
    Own(&'a V),
    Above(K, &'a V),
    Nothing,
}

enum State<V> {
    Wanted,
    Making,
    Ready(V),
}

struct Slot<K, V> {
    key: K,
    state: State<V>,
    worth: f32,
    beat: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub name: &'static str,
    pub room: usize,
    pub ready: usize,
    pub waiting: usize,
    pub let_go: u64,
}

/// All that is made by place and kept: slots told at the start, the least useful let go first, always an answer at once with the best there is.
pub struct Cache<K, V> {
    name: &'static str,
    slots: Vec<Option<Slot<K, V>>>,
    at: HashMap<K, u32>,
    free: Vec<u32>,
    beat: u64,
    let_go: u64,
}

impl<K: Place, V> Cache<K, V> {
    pub fn new(name: &'static str, room: usize) -> Cache<K, V> {
        // (Twice its room: what is taken out leaves marks, and it tidies itself in place.)
        Cache { name, slots: (0..room).map(|_| None).collect(), at: HashMap::with_capacity(2 * room), free: (0..room as u32).rev().collect(), beat: 0, let_go: 0 }
    }

    /// A new beat: what is not wanted again in it may be let go.
    pub fn beat(&mut self) {
        self.beat += 1;
    }

    /// Wanted this beat, so useful. Answers whether there is a place for it: none where all the others are wanted more.
    pub fn want(&mut self, key: K, worth: f32) -> bool {
        if let Some(s) = self.at.get(&key).and_then(|k| self.slots[*k as usize].as_mut()) {
            s.worth = if s.beat == self.beat { s.worth.max(worth) } else { worth };
            s.beat = self.beat;
            return true;
        }
        let Some(k) = self.free.pop().or_else(|| self.least(worth)) else { return false };
        if let Some(old) = self.slots[k as usize].take() {
            self.at.remove(&old.key);
            self.let_go += 1;
        }
        self.at.insert(key, k);
        self.slots[k as usize] = Some(Slot { key, state: State::Wanted, worth, beat: self.beat });
        true
    }

    /// The least useful slot, if it is less so than `worth`; none that is being made.
    fn least(&self, worth: f32) -> Option<u32> {
        let of = |s: &Slot<K, V>| if s.beat == self.beat { (1, s.beat, s.worth) } else { (0, s.beat, s.worth) };
        let all = self.slots.iter().enumerate().filter_map(|(k, s)| Some((k as u32, s.as_ref()?)));
        let (k, s) = all.filter(|(_, s)| !matches!(s.state, State::Making)).min_by(|(_, a), (_, b)| of(a).partial_cmp(&of(b)).unwrap_or(core::cmp::Ordering::Equal))?;
        (s.beat < self.beat || s.worth < worth).then_some(k)
    }

    /// The most useful thing not yet begun: given once, then being made.
    pub fn to_make(&mut self) -> Option<K> {
        let beat = self.beat;
        let wanted = self.slots.iter_mut().flatten().filter(|s| matches!(s.state, State::Wanted) && s.beat == beat);
        let s = wanted.max_by(|a, b| a.worth.total_cmp(&b.worth))?;
        s.state = State::Making;
        Some(s.key)
    }

    pub fn made(&mut self, key: K, value: V) {
        if let Some(s) = self.at.get(&key).and_then(|k| self.slots[*k as usize].as_mut()) {
            s.state = State::Ready(value);
        }
    }
    /// It could not be made: to be asked for again.
    pub fn failed(&mut self, key: K) {
        if let Some(s) = self.at.get(&key).and_then(|k| self.slots[*k as usize].as_mut()) {
            s.state = State::Wanted;
        }
    }

    fn ready(&self, key: K) -> Option<&V> {
        match &self.slots[*self.at.get(&key)? as usize].as_ref()?.state {
            State::Ready(v) => Some(v),
            _ => None,
        }
    }
    pub fn get(&self, key: K) -> Found<'_, K, V> {
        if let Some(v) = self.ready(key) {
            return Found::Own(v);
        }
        let mut at = key;
        while let Some(up) = at.above() {
            if let Some(v) = self.ready(up) {
                return Found::Above(up, v);
            }
            at = up;
        }
        Found::Nothing
    }

    pub fn told(&self) -> Told {
        let ready = self.slots.iter().flatten().filter(|s| matches!(s.state, State::Ready(_))).count();
        Told { name: self.name, room: self.slots.len(), ready, waiting: self.slots.iter().flatten().count() - ready, let_go: self.let_go }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    struct Square(u32, u32);
    impl Place for Square {
        fn above(self) -> Option<Square> {
            (self.0 > 0).then(|| Square(self.0 - 1, self.1 / 2))
        }
    }

    #[test]
    fn the_best_there_is_at_once() {
        let mut c = Cache::new("squares", 4);
        assert!(c.want(Square(0, 0), 1.0) && c.want(Square(2, 3), 9.0));
        assert_eq!(c.to_make(), Some(Square(2, 3)));
        assert_eq!(c.to_make(), Some(Square(0, 0)));
        assert_eq!(c.to_make(), None);
        assert!(matches!(c.get(Square(2, 3)), Found::Nothing));
        c.made(Square(0, 0), "all");
        assert!(matches!(c.get(Square(2, 3)), Found::Above(Square(0, 0), &"all")));
        c.made(Square(2, 3), "own");
        assert!(matches!(c.get(Square(2, 3)), Found::Own(&"own")));
    }

    #[test]
    fn the_least_useful_goes_first() {
        let mut c = Cache::new("squares", 2);
        for (k, worth) in [(0, 1.0), (1, 5.0)] {
            c.want(Square(3, k), worth);
            c.to_make();
            c.made(Square(3, k), k);
        }
        assert!(!c.want(Square(3, 2), 0.5), "less useful than both");
        assert!(c.want(Square(3, 3), 2.0));
        assert!(matches!((c.get(Square(3, 0)), c.get(Square(3, 1))), (Found::Nothing, Found::Own(1))));
        c.beat();
        assert!(c.want(Square(3, 4), 0.1), "nothing else is wanted any more");
        assert_eq!(c.told(), Told { name: "squares", room: 2, ready: 1, waiting: 1, let_go: 2 });
    }
}
