//! What takes a world's rules long, kept by a browser (docs/systems/the-page.md, "What it made is kept"): a page has no files to read as it goes, and its
//! jobs may not wait for the browser. So all that one world has is one pack, read whole before the game starts; what is made anew is handed over a few
//! megabytes at a time, to be written at the pack's end. On a computer: `stood.rs`, a file each.
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex};

use base::held::held;
use world::kept::{Keeper, Keeps};

use crate::stood::{summed, world_sum};

/// Before each thing in a pack: its sum, its name's length, its own.
const HEAD: usize = 16;

/// One world's: its bytes as they were written, where each thing's are, by its name, with their sum.
struct Pack {
    bytes: Vec<u8>,
    at: HashMap<String, (Range<usize>, u64)>,
}
impl Pack {
    /// What is whole of it (one written as the browser was closed may be cut short: it ends there), and how long that is.
    fn of(bytes: Vec<u8>) -> (Pack, usize) {
        let (mut at, mut from) = (HashMap::new(), 0);
        while let Some((name, own, sum)) = thing(&bytes, from) {
            from = own.end;
            // (A later one of the same name stands: it was made again since.)
            at.insert(name, (own, sum));
        }
        (Pack { bytes, at }, from)
    }
}
/// The thing that begins there: its name, where its own bytes are, their sum. None: no whole one does.
fn thing(bytes: &[u8], from: usize) -> Option<(String, Range<usize>, u64)> {
    let head = bytes.get(from..from.checked_add(HEAD)?)?;
    let long = |k: usize| u32::from_le_bytes([head[k], head[k + 1], head[k + 2], head[k + 3]]) as usize;
    let named = from + HEAD..(from + HEAD).checked_add(long(8))?;
    let own = named.end..named.end.checked_add(long(12))?;
    bytes.get(own.clone())?;
    let name = std::str::from_utf8(bytes.get(named)?).ok().filter(|n| !n.is_empty())?;
    Some((name.into(), own, u64::from_le_bytes(*head.first_chunk::<8>()?)))
}
/// The same, written at the end of `to`.
fn write(to: &mut Vec<u8>, name: &str, own: &[u8]) {
    to.extend(summed(own).to_le_bytes());
    to.extend((name.len() as u32).to_le_bytes());
    to.extend((own.len() as u32).to_le_bytes());
    to.extend(name.as_bytes());
    to.extend(own);
}

/// All the packs a page read, and what is to be written.
#[derive(Default)]
pub struct Packs {
    all: Mutex<HashMap<u64, Pack>>,
    /// By world, in the order made: each whole, its head with it.
    new: Mutex<Vec<(u64, Vec<u8>)>>,
    /// The worlds asked for, the last one last.
    asked: Mutex<Vec<u64>>,
}
impl Packs {
    /// A world's as it was kept, under the name `taken` gave it. How much of it is whole: what comes next is to be written there.
    pub fn had(&self, name: &str, bytes: Vec<u8>) -> usize {
        let Ok(world) = u64::from_str_radix(name, 16) else { return 0 };
        let (pack, whole) = Pack::of(bytes);
        if let Ok(mut all) = held(&self.all) {
            all.insert(world, pack);
        }
        whole
    }
    /// What is to be written, `most` bytes of it or the first alone: one world's name, what goes at its end.
    pub fn taken(&self, most: usize) -> Option<(String, Vec<u8>)> {
        let mut new = held(&self.new).ok()?;
        let world = new.first()?.0;
        let mut long = 0;
        let many = new
            .iter()
            .take_while(|n| {
                n.0 == world && (long == 0 || long + n.1.len() <= most) && {
                    long += n.1.len();
                    true
                }
            })
            .count();
        let all: Vec<_> = new.drain(..many).collect();
        drop(new);
        Some((named(world), all.into_iter().map(|n| n.1).collect::<Vec<_>>().concat()))
    }
    /// The names of the worlds asked for since the last time, in the order they were.
    pub fn asked(&self) -> Vec<String> {
        held(&self.asked).map(|mut a| std::mem::take(&mut *a)).unwrap_or_default().into_iter().map(named).collect()
    }
    /// Who keeps every world's here.
    pub fn keeper(self: &Arc<Packs>) -> Keeper {
        let packs = Arc::clone(self);
        Arc::new(move |world| {
            let world = world_sum(world);
            if let Ok(mut a) = held(&packs.asked) {
                a.push(world);
            }
            Box::new(Packed { packs: Arc::clone(&packs), world })
        })
    }
}
fn named(world: u64) -> String {
    format!("{world:016x}")
}

struct Packed {
    packs: Arc<Packs>,
    world: u64,
}
impl Keeps for Packed {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        let (own, sum) = {
            let all = held(&self.packs.all).ok()?;
            let pack = all.get(&self.world)?;
            let (at, sum) = pack.at.get(name)?;
            (pack.bytes.get(at.clone())?.to_vec(), *sum)
        };
        // (Spoilt, it is none. Summed out of the lock: the others read meanwhile.)
        (summed(&own) == sum).then_some(own)
    }
    fn keep(&self, name: &str, bytes: &[u8]) {
        if name.is_empty() || u32::try_from(bytes.len()).is_err() {
            return;
        }
        let mut one = Vec::with_capacity(HEAD + name.len() + bytes.len());
        write(&mut one, name, bytes);
        if let Ok(mut new) = held(&self.packs.new) {
            new.push((self.world, one));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a page does with what it is given to write: each world's at the end of its own.
    fn written(p: &Packs, most: usize) -> HashMap<String, Vec<u8>> {
        let mut files: HashMap<String, Vec<u8>> = HashMap::new();
        while let Some((name, bytes)) = p.taken(most) {
            files.entry(name).or_default().extend(bytes);
        }
        files
    }
    fn again(files: &HashMap<String, Vec<u8>>) -> Arc<Packs> {
        let p = Arc::new(Packs::default());
        for (name, bytes) in files {
            assert_eq!(p.had(name, bytes.clone()), bytes.len(), "all of it is whole");
        }
        p
    }

    #[test]
    fn what_was_made_is_there_the_next_time_each_world_its_own() {
        let p = Arc::new(Packs::default());
        let (a, b) = (p.keeper()(7), p.keeper()(8));
        for k in 0..40_u8 {
            a.keep(&format!("tile-{k}"), &vec![k; 100 * usize::from(k)]);
            b.keep(&format!("tile-{k}"), &[k, 1]);
        }
        assert!(a.read("tile-3").is_none(), "made this time, not read again");
        assert_eq!(p.asked().len(), 2);
        assert!(p.asked().is_empty());
        let files = written(&p, 5_000);
        assert_eq!(files.len(), 2);
        let p = again(&files);
        let (a, b) = (p.keeper()(7), p.keeper()(8));
        for k in 0..40_u8 {
            assert_eq!(a.read(&format!("tile-{k}")), Some(vec![k; 100 * usize::from(k)]));
            assert_eq!(b.read(&format!("tile-{k}")), Some(vec![k, 1]));
        }
        assert!(a.read("tile-40").is_none() && p.keeper()(9).read("tile-3").is_none());
        assert!(p.taken(5_000).is_none(), "nothing new to write");
    }

    #[test]
    fn one_cut_short_or_spoilt_is_none_and_the_last_of_a_name_stands() {
        let p = Arc::new(Packs::default());
        let a = p.keeper()(7);
        a.keep("one", &[1; 50]);
        a.keep("two", &[2; 50]);
        a.keep("one", &[3; 60]);
        a.keep("last", &[4; 50]);
        let (name, whole) = written(&p, 1 << 20).into_iter().next().expect("a world's");
        // (Closed as the last was being written: what is before it stands, and the next goes in its place.)
        let long = whole.len() - (HEAD + "last".len() + 50);
        for cut in [1, 40, 50, 60, HEAD + "last".len() + 49] {
            let p = Arc::new(Packs::default());
            assert_eq!(p.had(&name, whole[..whole.len() - cut].to_vec()), long, "{cut} short");
            let a = p.keeper()(7);
            assert_eq!((a.read("one"), a.read("two"), a.read("last")), (Some(vec![3; 60]), Some(vec![2; 50]), None));
        }
        let mut spoilt = whole;
        spoilt[HEAD + "one".len() + 50 + HEAD + "two".len() + 5] ^= 1;
        let p = Arc::new(Packs::default());
        p.had(&name, spoilt);
        let a = p.keeper()(7);
        assert!(a.read("two").is_none() && a.read("one").is_some() && a.read("last").is_some());
        assert_eq!(p.had("no name of ours", vec![1; 90]), 0);
        assert_eq!(p.had(&name, vec![0xff; 90]), 0, "not a pack");
    }
}
