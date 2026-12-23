//! A world's finer squares round whoever looks at it: which are wanted, kept in a room told once, made by a few hands that never ask for memory again.
use std::sync::Arc;

use base::cache::{Cache, Found, Place, Told};
use base::jobs::{At, Hand, Need, Pool};
use base::table::Id;

use super::{Placed, World};
use crate::map::ways::{V3, aside, face_way, long};
use crate::tiles::{LEVELS, Lists, TILE, TileKey, TileNumbers, cell_km, finest, level_size};

impl Place for TileKey {
    fn above(self) -> Option<TileKey> {
        (self.level > 1).then(|| TileKey { level: self.level - 1, i: self.i / 4, j: self.j / 4, ..self })
    }
}

/// How far round an eye a level is wanted, in its own cells: past so much of its reach nothing of it shows.
const REACH: f64 = 40.0 * NONE;
pub const NONE: f64 = 0.85;
/// Higher than so many times its reach over the ground, a level is not seen.
const SEEN: f64 = 6.0;
/// So much of the room is kept for what is wanted besides.
const BESIDES: usize = 24;
/// Room for so many of those the land baked for afar is baked from.
pub const BAKED: usize = 128;

/// Whoever looks at a world: the way to them from its middle, in radii (the map's frame), how high over its ground, m; how far each level reaches, times its own.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: V3,
    pub high: f64,
    pub reach: f64,
}
/// How far round an eye a level reaches, in radii, times its own.
pub fn reach_of(level: u32, radius_km: f64) -> f64 {
    REACH * cell_km(level, radius_km) / radius_km
}
/// How useful a square is: the finest by far first, then the nearest.
pub type Worth = f32;

pub struct Squares {
    cache: Cache<TileKey, TileNumbers>,
    /// Those the land baked for afar is baked from, in a room of their own (`BAKED`), so that neither waits for the other's: a page's are held only
    /// till it is baked.
    baked: Cache<TileKey, TileNumbers>,
    /// What each lacks, the best of it.
    best: [Option<Worth>; 2],
    also: Vec<TileKey>,
    /// Wanted for the land baked for afar (`pieces::afar`), the most first: made after all the rest.
    afar: Vec<TileKey>,
    round: Vec<(f64, TileKey)>,
    /// Held whatever the eye (`pin`): none, as it is played; a view's squares, for the reference drawing (rust-plan/13, step 0).
    pinned: Vec<TileKey>,
    /// How far its levels reach round the last eye, times their own: as far as was asked, or as there was room for.
    pub reach: f64,
}
impl Squares {
    pub fn new(room: usize) -> Squares {
        Squares {
            cache: Cache::new("squares", room),
            baked: Cache::new("squares baked from", BAKED),
            best: [None; 2],
            also: Vec::with_capacity(BESIDES),
            afar: Vec::with_capacity(crate::pieces::afar::ASKS),
            round: Vec::with_capacity(8 * room),
            pinned: Vec::new(),
            reach: 1.0,
        }
    }
    pub fn get(&self, key: TileKey) -> Option<&TileNumbers> {
        if let Found::Own(v) = self.cache.get(key) { Some(v) } else { None }
    }
    /// The same of those the land baked for afar is baked from.
    pub fn baked(&self, key: TileKey) -> Option<&TileNumbers> {
        if let Found::Own(v) = self.baked.get(key) { Some(v) } else { None }
    }
    /// All of those there are, each with its slot.
    pub fn baked_held(&self) -> impl Iterator<Item = (usize, TileKey, &TileNumbers)> {
        self.baked.held()
    }
    /// The best there is for a square: itself, or a coarser one over the same ground.
    pub fn best(&self, key: TileKey) -> Found<'_, TileKey, TileNumbers> {
        self.cache.get(key)
    }
    /// All there are, each with its slot: its own till it is let go.
    pub fn held(&self) -> impl Iterator<Item = (usize, TileKey, &TileNumbers)> {
        self.cache.held()
    }
    /// Whether a square the land baked for afar wants has its room and is being made, or waits for a hand.
    pub fn coming(&self, key: TileKey) -> bool {
        self.baked.slot(key).is_some() && self.baked(key).is_none()
    }
    pub fn told(&self) -> Told {
        self.cache.told()
    }
    pub(super) fn begin_with(&mut self, key: TileKey, tile: TileNumbers) {
        self.cache.want(key, f32::MAX);
        self.cache.settle();
        self.cache.made(key, tile);
    }
    /// A square made: kept, if it is still wanted; what is then of no use, given back for its room.
    pub(super) fn made(&mut self, key: TileKey, tile: Option<TileNumbers>) -> Option<TileNumbers> {
        // (Wanted by both: the land's first, the other's made for it in its turn.)
        let lands = self.cache.has(key) && self.get(key).is_none();
        match tile {
            Some(t) if lands => {
                self.cache.made(key, t);
                if self.baked.has(key) && self.baked(key).is_none() {
                    self.baked.failed(key);
                }
            }
            Some(t) if self.baked.has(key) => self.baked.made(key, t),
            Some(t) => return Some(t),
            None if lands => self.cache.failed(key),
            None => self.baked.failed(key),
        }
        None
    }
    pub(super) fn old(&mut self) -> Option<TileNumbers> {
        self.cache.old().or_else(|| self.baked.old())
    }
    pub(super) fn most_wanted(&self) -> Option<Worth> {
        self.best[0].or(self.best[1])
    }
    /// The land's own first; then what it is baked from.
    pub(super) fn begin(&mut self) -> Option<TileKey> {
        let lands = self.best[0].is_some();
        let cache = if lands { &mut self.cache } else { &mut self.baked };
        let key = cache.to_make();
        self.best[usize::from(!lands)] = cache.worth_waiting();
        key
    }
    /// Wanted besides, the next beat: what pieces of the land wait for, past what is round an eye.
    pub(super) fn also(&mut self, keys: &[TileKey]) {
        let room = self.also.capacity();
        self.also.clear();
        keys.iter().for_each(|k| {
            if self.also.len() < room && !self.also.contains(k) {
                self.also.push(*k);
            }
        });
    }
    /// Held from the next beat on, whatever the eye, before all else; meanwhile its finest level is not wanted round an eye (the coarser are, which
    /// its pieces are made from), nor anything for afar. Empty: as it is played. No more than `pin_room` of them are held.
    pub(super) fn pin(&mut self, keys: &[TileKey]) {
        self.pinned.clear();
        self.pinned.extend_from_slice(keys);
    }
    /// How many squares may be pinned: its room, less what its gate and its pieces keep, and what its coarser levels round an eye take.
    pub fn pin_room(&self, p: &Placed) -> usize {
        self.cache.room().saturating_sub(2 * BESIDES + p.around.len())
    }
    /// Wanted for the land baked for afar, the next beat, the most first.
    pub(super) fn afar(&mut self, keys: &[TileKey]) {
        self.afar.clear();
        self.afar.extend(keys.iter().take(self.afar.capacity()));
    }
    /// What is wanted this beat: round its gate always, so that one may come through; what was asked besides; round each eye, level by level, as far as there is
    /// room for, every level by the same share less: so each still gives way to the coarser.
    pub(super) fn beat<'a>(&mut self, p: &Placed, eyes: impl Iterator<Item = &'a Eye>) {
        self.cache.beat();
        for k in &p.around {
            self.cache.want(*k, worth(LEVELS + 2, 0.0));
        }
        for k in &self.also {
            self.cache.want(*k, worth(LEVELS + 1, 0.0));
        }
        let pinned = self.pinned.len().min(self.pin_room(p));
        for k in &self.pinned[..pinned] {
            self.cache.want(*k, worth(LEVELS + 3, 0.0));
        }
        // (Under the coarsest round an eye at its farthest, whichever world's.)
        self.baked.beat();
        for (n, k) in self.afar.iter().enumerate().filter(|_| pinned == 0) {
            self.baked.want(*k, worth(0, 1.0) - 1.0 - n as Worth / self.afar.capacity() as Worth);
        }
        self.baked.settle();
        let radius_km = p.globe.radius / 1000.0;
        for eye in eyes {
            // (As its map is read: a little aside.)
            let lift = long(eye.at).max(1e-9);
            let at = aside(eye.at.map(|v| v / lift), radius_km).map(|v| v * lift);
            self.round.clear();
            let levels = finest(radius_km);
            for level in 1..=levels {
                let own = reach_of(level, radius_km);
                if eye.high < SEEN * own * p.globe.radius && (pinned == 0 || level < levels) {
                    round(level, at, own * eye.reach, |key, off| self.round.push((off / (own * eye.reach), key)));
                }
            }
            self.round.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let room = self.cache.room().saturating_sub(BESIDES + p.around.len() + pinned);
            let share = self.round.get(room).map_or(1.0, |first| first.0 * (1.0 - 1e-9)).max(1.0 / eye.reach.max(1.0));
            self.reach = eye.reach * share;
            for (off, key) in self.round.iter().take_while(|r| r.0 <= share) {
                self.cache.want(*key, worth(key.level, off / share));
            }
        }
        self.cache.settle();
        self.best = [self.cache.worth_waiting(), self.baked.worth_waiting()];
    }
}
/// `off`: how far it is of its level's reach. A finer level's farthest comes after a coarser one's nearest, so that there is always land to stand in for it.
fn worth(level: u32, off: f64) -> Worth {
    (f64::from(2 * level) - 3.0 * off.min(1.0)) as f32
}

/// A level's squares within `reach` (radii) of a place, each with how far its nearest edge is.
fn round(level: u32, at: V3, reach: f64, mut put: impl FnMut(TileKey, f64)) {
    let lift = long(at).max(1e-9);
    let way = at.map(|v| v / lift);
    let across = f64::from(level_size(level) / TILE);
    let off = |a: V3, b: V3| long(core::array::from_fn::<f64, 3, _>(|k| a[k] - b[k]));
    for face in 0..6 {
        let on = on_face(face, way);
        // (A face turned away: nothing of it within a reach so small.)
        let ([s, t], wide) = match on {
            Some([s, t]) => ([s, t], reach * (1.0 + (2.0 * s - 1.0).powi(2).max((2.0 * t - 1.0).powi(2))) / 2.0 + 1.0 / across),
            None if reach < 0.35 => continue,
            None => ([0.5, 0.5], 1.0),
        };
        let span = |v: f64| (((v - wide) * across).floor().max(0.0) as u32, ((v + wide) * across).floor().min(across - 1.0));
        let ((i0, i1), (j0, j1)) = (span(s), span(t));
        if i1 < 0.0 || j1 < 0.0 {
            continue;
        }
        for (i, j) in (i0..=i1 as u32).flat_map(|i| (j0..=j1 as u32).map(move |j| (i, j))) {
            let corner = |a: f64, b: f64| face_way(face, (f64::from(i) + a) / across, (f64::from(j) + b) / across);
            let middle = corner(0.5, 0.5);
            let half = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().fold(0.0f64, |h, (a, b)| h.max(off(middle, corner(*a, *b))));
            let near = off(middle, at) - half;
            if near < reach {
                put(TileKey { level, face: face as u32, i, j }, near.max(0.0));
            }
        }
    }
}
/// Where a way lies on a face of the cube seen from its middle, beyond its edges too; none where it faces away.
fn on_face(face: usize, [x, y, z]: V3) -> Option<[f64; 2]> {
    let (m, s, t) = [(x, -z, -y), (-x, z, -y), (y, x, z), (-y, x, -z), (z, x, -y), (-z, -x, -y)][face];
    (m >= 0.2).then(|| [(s / m + 1.0) / 2.0, (t / m + 1.0) / 2.0])
}

/// What a hand has before it: of which world, which square; its lists; what it fills.
struct Making {
    of: Option<(Id<World>, TileKey, Arc<Placed>)>,
    lists: Lists,
    tile: TileNumbers,
}
fn work(m: &mut Making, _: &base::jobs::Wanted<'_>) {
    if let Some((_, key, p)) = &m.of {
        p.mapped.tile(*key, &mut m.lists, &mut m.tile);
    }
}
/// How many at a time where the pool has no threads (a page): who waits for them makes them (`Pool::lend`), several in a beat.
const ALONE: usize = 8;
/// So many at a time, by how many threads there are.
fn at_a_time(threads: usize) -> usize {
    if threads == 0 { ALONE } else { threads }
}
/// Those who make squares, for all the worlds.
pub struct Makers {
    hands: Vec<Hand<Making>>,
    /// Which of them are at work, and on what: what a hand that failed was asked.
    busy: Vec<Option<(Id<World>, TileKey)>>,
    /// Rooms given back.
    spare: Vec<TileNumbers>,
}
impl Makers {
    pub fn new(many: usize) -> Makers {
        let many = at_a_time(many);
        let hand = |_| Hand::new(Making { of: None, lists: Lists::default(), tile: TileNumbers::default() }, work);
        Makers { hands: (0..many).map(hand).collect(), busy: vec![None; many], spare: Vec::with_capacity(many) }
    }
    /// Whether another may be asked: as many at a time as the pool has threads at work (`Pool::all_hands`), no more than there are of them.
    pub(super) fn free(&self, pool: &Pool) -> bool {
        self.busy.iter().flatten().count() < at_a_time(pool.at_work()).min(self.busy.len())
    }
    /// What is done, handed to its world; `keep` gives back what it has no use for. A square that failed is handed as none.
    pub(super) fn take(&mut self, mut keep: impl FnMut(Id<World>, TileKey, Option<TileNumbers>) -> Option<TileNumbers>) {
        for (hand, busy) in self.hands.iter().zip(&mut self.busy) {
            let Some((id, key)) = *busy else { continue };
            let tile = match hand.take(|m| {
                m.of = None;
                core::mem::take(&mut m.tile)
            }) {
                At::Working => continue,
                At::Done(tile) => Some(tile),
                At::Free | At::Failed => None,
            };
            *busy = None;
            if let Some(back) = keep(id, key, tile)
                && self.spare.len() < self.spare.capacity()
            {
                self.spare.push(back);
            }
        }
    }
    pub(super) fn ask(&mut self, pool: &Pool, (id, key): (Id<World>, TileKey), p: &Arc<Placed>, old: Option<TileNumbers>) {
        let Some(k) = self.busy.iter().position(Option::is_none) else { return };
        let room = old.or_else(|| self.spare.pop());
        self.busy[k] = Some((id, key));
        self.hands[k].ask(pool, Need::Ahead, |m| {
            m.of = Some((id, key, p.clone()));
            if let Some(room) = room {
                m.tile = room;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_are_asked_for_with_no_threads_too() {
        for threads in [0, 2] {
            let (pool, makers) = (Pool::new(threads), Makers::new(threads));
            assert!(makers.free(&pool), "{threads}");
        }
    }
}
