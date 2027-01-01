//! What takes a world's rules long, kept from one start of the game to the next: what stands in each tile, the coarse squares' heights. The same world by
//! the same rules has the same, and one starts again and again where one was. Who keeps it reads and writes files (`desk::stood`); here, by what name,
//! and when what was kept is believed.
use core::hash::Hasher;
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::hash::DefaultHasher;
use std::sync::Arc;

use base::bytemuck::{self, Pod};

use crate::worlds::{Mapped, Placed};

/// Where what one world has is kept, by its names.
pub trait Keeps: Send + Sync {
    fn read(&self, name: &str) -> Option<Vec<u8>>;
    fn keep(&self, name: &str, bytes: &[u8]);
}
/// Who keeps a world's, told the sum of all it is made from but the rules' own text.
pub type Keeper = Arc<dyn Fn(u64) -> Box<dyn Keeps> + Send + Sync>;

const UNKNOWN: u8 = 0;
const SURE: u8 = 1;
const WRONG: u8 = 2;
/// How many kinds of things one is asked for at the most: each is compared apart.
const KINDS: usize = 3;

/// What is kept of a world, and whether it is still what its rules make: the first ones read of each kind are made again and compared. One that differs,
/// and none is believed from then on: each is made, and kept in its place. (The sum it is kept by tells an old one already; this is for what a sum may
/// leave out, as a file saved while the game was being built.)
pub struct Kept {
    by: Box<dyn Keeps>,
    sure: [AtomicU8; KINDS],
}
impl Kept {
    pub fn new(by: Box<dyn Keeps>) -> Kept {
        Kept { by, sure: Default::default() }
    }
}
/// The sum of all a world's squares are worked out from, but the rules themselves: what it is, and its map.
pub fn map_sum(m: &Mapped) -> u64 {
    let (f, mut to) = (&m.facts, DefaultHasher::new());
    to.write(format!("{:?} {} {}", f.which, f.ranges, f.orbits).as_bytes());
    [&m.map.cells, &m.map.climate].into_iter().for_each(|v| to.write(bytemuck::cast_slice(v)));
    to.finish()
}
/// The same for what stands on it: its map's, where its gate is, its numbers, what the Ascended Editor saved over the code's.
pub fn sum(p: &Placed) -> u64 {
    let (g, mut to) = (&p.globe, DefaultHasher::new());
    to.write_u64(map_sum(&p.mapped));
    to.write(format!("{:?}", p.mapped.facts.saved).as_bytes());
    g.turn.iter().chain(&g.land).chain([&g.radius]).for_each(|v| to.write_u64(v.to_bits()));
    to.write(bytemuck::bytes_of(&p.numbers));
    to.finish()
}
/// What is known of a thing kept without making it: there, and believed; there, to be made again and compared first (`kept`); not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Had {
    Whole,
    Doubted,
    Nothing,
}
/// The same as it was kept, into `out`, where it may be believed.
pub fn had<T: Pod>(by: Option<&Kept>, (kind, name): (usize, &str), out: &mut Vec<T>) -> Had {
    let Some(k) = by else { return Had::Nothing };
    let sure = k.sure[kind].load(Relaxed);
    let Some(old) = k.by.read(name).filter(|b| sure != WRONG && b.len() % size_of::<T>() == 0) else { return Had::Nothing };
    if sure != SURE {
        return Had::Doubted;
    }
    out.clear();
    out.extend(old.chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned::<T>));
    Had::Whole
}
/// What `make` makes, into `out`: as it was kept, else made (false: it cannot be yet) and kept from then on. `slow`: too long to be made again only to
/// be compared: another of its kind is.
pub fn kept<T: Pod + PartialEq>(by: Option<&Kept>, (kind, slow, name): (usize, bool, &str), out: &mut Vec<T>, make: impl FnOnce(&mut Vec<T>) -> bool) -> bool {
    let Some(k) = by else { return make(out) };
    let sure = k.sure[kind].load(Relaxed);
    let old = if sure == WRONG { None } else { k.by.read(name).filter(|b| b.len() % size_of::<T>() == 0) };
    let old: Option<Vec<T>> = old.map(|b| b.chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned).collect());
    if let Some(old) = &old
        && (sure == SURE || slow)
    {
        out.clone_from(old);
        return true;
    }
    if !make(out) {
        return false;
    }
    if old.as_ref().is_some_and(|old| old == out) {
        let _ = k.sure[kind].compare_exchange(UNKNOWN, SURE, Relaxed, Relaxed);
        return true;
    }
    if old.is_some() {
        k.sure[kind].store(WRONG, Relaxed);
    }
    k.by.keep(name, bytemuck::cast_slice(out));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct Room(Arc<Mutex<BTreeMap<String, Vec<u8>>>>);
    impl Keeps for Room {
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            self.0.lock().expect("ours").get(name).cloned()
        }
        fn keep(&self, name: &str, bytes: &[u8]) {
            self.0.lock().expect("ours").insert(name.into(), bytes.into());
        }
    }

    #[test]
    fn what_is_kept_is_believed_only_while_it_is_what_is_made() {
        let room = Room::default();
        let again = || Kept::new(Box::new(room.clone()));
        // (The things of one kind as rule number `n` makes them: whether each was made, not read.)
        let ask = |k: &Kept, slow: bool, n: u32| {
            [0u32, 1, 2, 3].map(|i| {
                let (mut out, mut made) = (vec![9u32], false);
                assert!(kept(Some(k), (0, slow, &i.to_string()), &mut out, |o| {
                    (made, *o) = (true, vec![i, n]);
                    true
                }));
                assert!(out == [i, n] || slow, "what its own rule makes");
                made
            })
        };
        assert_eq!(ask(&again(), false, 7), [true; 4], "nothing kept yet");
        assert_eq!(ask(&again(), false, 7), [true, false, false, false], "the first made again and compared, the others read");
        assert_eq!(ask(&again(), true, 7), [false; 4], "what takes long is not made again");
        let other = again();
        assert_eq!(ask(&other, false, 8), [true; 4], "another rule's under the same name: one differs, and none is believed");
        assert_eq!(ask(&other, true, 8), [true; 4], "nor what takes long, from then on");
        assert_eq!(ask(&again(), false, 8), [true, false, false, false], "kept in the old ones' place");
        assert!(!kept(None, (0, false, "none"), &mut vec![0u8], |_| false), "not to be made yet");
        // (Asked what is there and no more: believed only once one of its kind was made again, the same.)
        let (k, mut out) = (again(), vec![9u32]);
        assert_eq!((had(Some(&k), (0, "1"), &mut out), out.clone()), (Had::Doubted, vec![9]), "not looked at yet");
        ask(&k, false, 8);
        assert_eq!((had(Some(&k), (0, "1"), &mut out), out.clone()), (Had::Whole, vec![1, 8]));
        assert_eq!(had(Some(&k), (0, "7"), &mut out), Had::Nothing);
        let other = again();
        ask(&other, false, 9);
        assert_eq!(had(Some(&other), (0, "1"), &mut out), Had::Nothing, "one differed: none is believed");
        assert_eq!(had::<u32>(None, (0, "1"), &mut out), Had::Nothing);
    }
}
