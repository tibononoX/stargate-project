use core::hash::Hash;

use crate::quick::QuickMap;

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
    /// The most slots it may grow to (`growing`): as many as it has, else.
    most: usize,
    at: QuickMap<K, u32>,
    free: Vec<u32>,
    beat: u64,
    let_go: u64,
    /// What was let go last, its room to be used again.
    old: Vec<V>,
    /// Wanted this beat and not there; which slots may go, the least useful first.
    asked: Vec<(K, f32)>,
    going: Vec<u32>,
}

impl<K: Place, V> Cache<K, V> {
    pub fn new(name: &'static str, room: usize) -> Cache<K, V> {
        // (Twice its room: what is taken out leaves marks, and it tidies itself in place.)
        Cache {
            name,
            most: room,
            slots: (0..room).map(|_| None).collect(),
            at: QuickMap::with_capacity_and_hasher(2 * room, Default::default()),
            free: (0..room as u32).rev().collect(),
            beat: 0,
            let_go: 0,
            old: Vec::with_capacity(room),
            asked: Vec::with_capacity(2 * room),
            going: Vec::with_capacity(room),
        }
    }

    /// One with room for `room` at first, grown to `most` at once the first time one more is wanted than it has room for: till then, the same
    /// slots taken in the same order as by one that had all its room from the start, none let go of that would not have been.
    pub fn growing(name: &'static str, room: usize, most: usize) -> Cache<K, V> {
        Cache { most: most.max(room), ..Cache::new(name, room) }
    }
    /// All its room, now (`growing`): asks the computer for memory once.
    pub fn grow(&mut self) {
        let (from, to) = (self.slots.len(), self.most);
        if from == to {
            return;
        }
        self.slots.resize_with(to, || None);
        // (Taken from the end: the first new one first, as one with all its room would take them, none having been given back.)
        self.free.splice(0..0, (from as u32..to as u32).rev());
        self.at.reserve((2 * to).saturating_sub(self.at.len()));
        self.old.reserve(to.saturating_sub(self.old.len()));
        self.asked.reserve((2 * to).saturating_sub(self.asked.len()));
        self.going.reserve(to.saturating_sub(self.going.len()));
    }

    /// A new beat: what is not wanted again in it may be let go.
    pub fn beat(&mut self) {
        self.beat += 1;
    }

    /// Wanted this beat, so useful. What has no place yet gets one, or not, as the beat's wants are settled.
    pub fn want(&mut self, key: K, worth: f32) {
        match self.at.get(&key).and_then(|k| self.slots[*k as usize].as_mut()) {
            Some(s) => {
                s.worth = if s.beat == self.beat { s.worth.max(worth) } else { worth };
                s.beat = self.beat;
            }
            None => self.asked.push((key, worth)),
        }
    }

    /// Whether it has its place and is wanted this beat already.
    pub fn wanted(&self, key: K) -> bool {
        self.at.get(&key).and_then(|k| self.slots[*k as usize].as_ref()).is_some_and(|s| s.beat == self.beat)
    }

    /// All this beat wants is told: the most useful of what is new takes the place of what is the least so; none that is being made, none more useful.
    pub fn settle(&mut self) {
        // (Nothing new: nothing takes any place.)
        if self.asked.is_empty() {
            return;
        }
        let (slots, beat) = (&self.slots, self.beat);
        self.asked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
        self.going.clear();
        self.going.extend(slots.iter().enumerate().filter(|(_, s)| s.as_ref().is_some_and(|s| !matches!(s.state, State::Making))).map(|(k, _)| k as u32));
        let of = |k: &u32| slots[*k as usize].as_ref().map_or((0, 0.0), |s| (s.beat, s.worth));
        self.going.sort_unstable_by(|a, b| of(a).0.cmp(&of(b).0).then(of(a).1.total_cmp(&of(b).1)));
        let mut next = 0;
        for n in 0..self.asked.len() {
            let (key, worth) = self.asked[n];
            // (Asked for twice, by two who look: it has its place already.)
            if self.at.contains_key(&key) {
                continue;
            }
            if self.free.is_empty() {
                self.grow();
            }
            let least = |k: &u32| self.slots[*k as usize].as_ref().is_some_and(|s| s.beat < beat || s.worth < worth);
            let Some(k) = self.free.pop().or_else(|| self.going.get(next).copied().filter(least).inspect(|_| next += 1)) else { break };
            if let Some(old) = self.slots[k as usize].take() {
                self.at.remove(&old.key);
                self.let_go += 1;
                if let State::Ready(v) = old.state
                    && self.old.len() < self.slots.len()
                {
                    self.old.push(v);
                }
            }
            self.at.insert(key, k);
            self.slots[k as usize] = Some(Slot { key, state: State::Wanted, worth, beat });
        }
        self.asked.clear();
    }

    /// The most useful thing not yet begun: given once, then being made.
    pub fn to_make(&mut self) -> Option<K> {
        let beat = self.beat;
        let wanted = self.slots.iter_mut().flatten().filter(|s| matches!(s.state, State::Wanted) && s.beat == beat);
        let s = wanted.max_by(|a, b| a.worth.total_cmp(&b.worth))?;
        s.state = State::Making;
        Some(s.key)
    }

    /// All that is there: each thing with its slot.
    pub fn held(&self) -> impl Iterator<Item = (usize, K, &V)> {
        self.slots.iter().enumerate().filter_map(|(k, s)| match s {
            Some(Slot { key, state: State::Ready(v), .. }) => Some((k, *key, v)),
            _ => None,
        })
    }
    pub fn room(&self) -> usize {
        self.slots.len()
    }
    /// The worth of what `to_make` would give.
    pub fn worth_waiting(&self) -> Option<f32> {
        self.slots.iter().flatten().filter(|s| matches!(s.state, State::Wanted) && s.beat == self.beat).map(|s| s.worth).max_by(f32::total_cmp)
    }
    /// Which of its slots a thing has, made or being made: a row on the card as long as the cache is its own till it is let go.
    pub fn slot(&self, key: K) -> Option<usize> {
        self.at.get(&key).map(|k| *k as usize)
    }
    /// One that was let go, to be filled again.
    pub fn old(&mut self) -> Option<V> {
        self.old.pop()
    }
    /// Whether it is still kept for: else what was made of it goes back.
    pub fn has(&self, key: K) -> bool {
        self.at.contains_key(&key)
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

    /// Which of its slots a thing that is made has, itself, and the thing: one look for both.
    pub fn there(&self, key: K) -> Option<(usize, &V)> {
        let k = *self.at.get(&key)? as usize;
        match &self.slots[k].as_ref()?.state {
            State::Ready(v) => Some((k, v)),
            _ => None,
        }
    }
    /// The same, to change it.
    pub fn there_mut(&mut self, key: K) -> Option<(usize, &mut V)> {
        let k = *self.at.get(&key)? as usize;
        match &mut self.slots[k].as_mut()?.state {
            State::Ready(v) => Some((k, v)),
            _ => None,
        }
    }
    /// Whether it is made, itself.
    pub fn has_made(&self, key: K) -> bool {
        self.ready(key).is_some()
    }
    fn ready(&self, key: K) -> Option<&V> {
        self.there(key).map(|t| t.1)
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

    fn held(c: &Cache<Square, u32>, k: u32) -> bool {
        matches!(c.get(Square(3, k)), Found::Own(v) if *v == k)
    }

    #[test]
    fn the_best_there_is_at_once() {
        let mut c = Cache::new("squares", 4);
        c.want(Square(0, 0), 1.0);
        c.want(Square(2, 3), 9.0);
        c.settle();
        assert_eq!(c.to_make(), Some(Square(2, 3)));
        assert_eq!(c.to_make(), Some(Square(0, 0)));
        assert_eq!(c.to_make(), None);
        assert!(matches!(c.get(Square(2, 3)), Found::Nothing));
        c.made(Square(0, 0), "all");
        assert!(matches!(c.get(Square(2, 3)), Found::Above(Square(0, 0), &"all")));
        c.made(Square(2, 3), "own");
        assert!(matches!(c.get(Square(2, 3)), Found::Own(&"own")));
    }

    /// What this beat wants already is told apart from what an earlier one wanted, and from what never had a place.
    #[test]
    fn what_a_beat_wants_already_is_known() {
        let mut c: Cache<Square, u32> = Cache::new("squares", 4);
        c.beat();
        c.want(Square(0, 0), 1.0);
        c.settle();
        assert!(c.wanted(Square(0, 0)) && !c.wanted(Square(0, 1)));
        c.beat();
        assert!(!c.wanted(Square(0, 0)), "kept, not wanted yet");
    }
    #[test]
    fn the_least_useful_goes_first() {
        let mut c = Cache::new("squares", 2);
        let beat = |c: &mut Cache<Square, u32>, wants: &[(u32, f32)]| {
            c.beat();
            wants.iter().for_each(|(k, worth)| c.want(Square(3, *k), *worth));
            c.settle();
            while let Some(Square(_, k)) = c.to_make() {
                c.made(Square(3, k), k);
            }
        };
        beat(&mut c, &[(0, 1.0), (1, 5.0)]);
        beat(&mut c, &[(2, 0.5), (0, 1.0), (1, 5.0)]);
        assert!(held(&c, 0) && held(&c, 1), "the third is less useful than both, though it was told first");
        beat(&mut c, &[(3, 2.0), (3, 1.0), (0, 1.0), (1, 5.0)]);
        assert!(held(&c, 3) && held(&c, 1) && !held(&c, 0));
        beat(&mut c, &[(4, 0.1)]);
        assert!(held(&c, 4) && held(&c, 1), "of what is wanted no more, the least useful went");
        assert!(c.slot(Square(3, 4)).is_some_and(|k| k < 2 && c.slot(Square(3, 1)) != Some(k)) && c.slot(Square(3, 0)).is_none());
        assert_eq!([c.old(), c.old(), c.old()], [Some(3), Some(0), None], "what was let go gives its room back");
        assert_eq!(c.told(), Told { name: "squares", room: 2, ready: 2, waiting: 0, let_go: 2 });
    }

    /// One that grows takes the same slots as one that had all its room from the start, lets none go before it is full, and grows once.
    #[test]
    fn one_that_grows_is_one_that_had_its_room() {
        let (mut all, mut grows) = (Cache::new("squares", 8), Cache::growing("squares", 3, 8));
        let wants: [&[(u32, f32)]; 4] = [&[(0, 1.0), (1, 5.0)], &[(2, 0.5), (3, 1.0)], &[(4, 2.0), (5, 1.0), (6, 3.0)], &[(7, 1.0), (8, 9.0), (9, 0.1)]];
        for w in wants {
            for c in [&mut all, &mut grows] {
                c.beat();
                w.iter().for_each(|(k, worth)| c.want(Square(3, *k), *worth));
                c.settle();
                while let Some(Square(_, k)) = c.to_make() {
                    c.made(Square(3, k), k);
                }
            }
            assert!((0..10).all(|k| all.slot(Square(3, k)) == grows.slot(Square(3, k))), "the same slots");
        }
        assert_eq!(all.told(), grows.told());
        assert_eq!(grows.told().let_go, 2, "let go only once full");
    }
}
