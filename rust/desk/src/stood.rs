//! What takes a world's rules long kept on disk, a file each, from one start of the game to the next (`world::kept`): what stands on its tiles (the rules
//! take 30 ms a tile and a thread, and some 1,700 are round the eye: two thirds of all a load works out), its coarse squares' heights (some 0.3 s each).
//! A file is read in a fraction of one.
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base::jobs::{Need, Pool};
use forms::nooks::Nooks;
use sim::craft::{ALL, Craft};
use world::kept::{Keeper, Keeps, Kept};

use crate::kept::{read_now, tidied};
use crate::shipped::Shipped;

/// The text of every rule that says what stands where, summed as the game is built (`build.rs`).
const RULES: &str = env!("RULES_SUM");
/// The most the folder keeps, bytes: some six places, each with all that stands as far as trees are drawn (some 60 MB).
const MOST: u64 = 480_000_000;

struct Stood {
    folder: PathBuf,
    /// The same folder of the repository's other checkouts, only read: a new one starts with what they have.
    others: Arc<[PathBuf]>,
    world: u64,
}

/// The cache's folder of it, and the other checkouts': none where there can be no such folder.
fn folders(cache: &Path) -> Option<(PathBuf, Arc<[PathBuf]>)> {
    let folder = cache.join("worlds");
    std::fs::create_dir_all(&folder).ok()?;
    let others = Arc::from(crate::files::elsewhere(&folder));
    Some((folder, others))
}
/// Who keeps it all in the cache's folder.
pub fn keeper(cache: &Path) -> Option<Keeper> {
    let (folder, others) = folders(cache)?;
    let own = folder.clone();
    // (Beside all else, as the shaders' is.)
    std::thread::spawn(move || tidied(&own, MOST));
    Some(Arc::new(move |world| Box::new(Stood { folder: folder.clone(), others: Arc::clone(&others), world: world_sum(world) })))
}

/// The ships that stand by a gate, none drawn yet: how open the places by each are asked for, kept in the cache from one start to the next.
pub(crate) fn ships(cache: Option<&Path>, pool: &Pool) -> Vec<Shipped> {
    let shade = |craft: Craft| {
        let (made, cache) = (craft.spec().nooks?, cache.map(Path::to_path_buf));
        Some(pool.ask(Need::UnderTheFeet, move |_| nooks(cache.as_deref(), &format!("{craft:?}"), made)))
    };
    ALL.into_iter().map(|craft| Shipped::ahead(craft, shade(craft))).collect()
}
/// How open the places by a ship are (`forms::nooks`), of its craft's name: the same on every world, so of none, and kept beside what stands on them. Worked out, it is 4 s of a
/// thread, the same each time; read, some 50 ms. Its size first, then its bytes.
fn nooks(cache: Option<&Path>, name: &str, made: fn() -> Nooks) -> Nooks {
    const HEAD: usize = 3;
    let by = cache.and_then(folders).map(|(folder, others)| Kept::new(Box::new(Stood { folder, others, world: world_sum(0) })));
    let (mut words, mut size) = (Vec::<[u8; 4]>::new(), [0; HEAD]);
    world::kept::kept(by.as_ref(), (0, true, &format!("nooks-{name}")), &mut words, |out| {
        let n = made();
        *out = n.size.iter().map(|s| s.to_le_bytes()).chain(n.bytes.as_chunks::<4>().0.iter().copied()).collect();
        true
    });
    size.iter_mut().zip(&words).for_each(|(s, w)| *s = u32::from_le_bytes(*w));
    // (One that says another size than it has is none.)
    if words.len() != HEAD + size.iter().map(|s| *s as usize).product::<usize>() {
        return made();
    }
    Nooks { size, bytes: words.split_off(HEAD).into_flattened() }
}

/// The sum of all a world's work goes by: what it is made from, and the rules.
pub(crate) fn world_sum(world: u64) -> u64 {
    let mut sum = DefaultHasher::new();
    sum.write(RULES.as_bytes());
    sum.write_u64(world);
    sum.finish()
}
pub(crate) fn summed(bytes: &[u8]) -> u64 {
    let mut sum = DefaultHasher::new();
    sum.write(bytes);
    sum.finish()
}
impl Keeps for Stood {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        let name = format!("{:016x}-{name}", self.world);
        // (Its sum, then itself: a file cut short, or spoilt, is none.)
        let whole = |file: &Path| {
            let data = std::fs::read(file).ok()?;
            let (sum, bytes) = data.split_first_chunk::<8>()?;
            (summed(bytes) == u64::from_le_bytes(*sum)).then(|| bytes.to_vec())
        };
        let own = self.folder.join(&name);
        whole(&own).inspect(|_| read_now(&own)).or_else(|| self.others.iter().find_map(|o| whole(&o.join(&name))))
    }
    fn keep(&self, name: &str, bytes: &[u8]) {
        let own = self.folder.join(format!("{:016x}-{name}", self.world));
        // (Whole in a file of its thread's own first, then named: none is read half written.)
        let part = own.with_extension(format!("{}-{:?}.part", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
        let whole = std::fs::write(&part, [&summed(bytes).to_le_bytes()[..], bytes].concat()).and_then(|()| std::fs::rename(&part, &own));
        if whole.is_err() {
            let _ = std::fs::remove_file(&part);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ship's shade is worked out once, then read, the same: its size and its bytes.
    #[test]
    fn a_ship_s_shade_is_worked_out_once() {
        static TIMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        fn made() -> Nooks {
            TIMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Nooks { size: [2, 3, 1], bytes: (0..24).collect() }
        }
        let cache = std::env::temp_dir().join(format!("stargate-nooks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        for _ in 0..3 {
            let n = nooks(Some(&cache), "Raft", made);
            assert_eq!((n.size, n.bytes), ([2, 3, 1], (0..24).collect::<Vec<u8>>()));
        }
        assert_eq!(TIMES.load(std::sync::atomic::Ordering::Relaxed), 1, "once, then read");
        let n = nooks(None, "Raft", made);
        assert_eq!((n.size, TIMES.load(std::sync::atomic::Ordering::Relaxed)), ([2, 3, 1], 2), "with no folder, made each time");
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn what_is_kept_is_read_back_and_a_spoilt_file_is_not() {
        let all = std::env::temp_dir().join(format!("stargate-stood-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&all);
        let of = |name: &str, world| {
            let folder = all.join(name);
            std::fs::create_dir_all(&folder).expect("a folder");
            Stood { folder, others: Arc::from([all.join("other")]), world }
        };
        let (mine, other) = (of("mine", 1), of("other", 1));
        assert_eq!(mine.read("trees"), None, "none yet");
        other.keep("trees", b"twelve bytes");
        assert_eq!(mine.read("trees").as_deref(), Some(&b"twelve bytes"[..]), "another checkout's");
        assert_eq!(of("mine", 2).read("trees"), None, "another world's, or other rules'");
        mine.keep("trees", b"");
        assert_eq!(mine.read("trees").as_deref(), Some(&b""[..]), "a tile nothing stands in is kept too");
        mine.keep("trees", b"twelve bytes");
        let file = all.join("mine").join(format!("{:016x}-trees", mine.world));
        let mut data = std::fs::read(&file).expect("there");
        data[12] ^= 1;
        std::fs::write(&file, &data).expect("written");
        assert_eq!(mine.read("trees"), other.read("trees"), "spoilt: another's");
        std::fs::remove_dir_all(all.join("other")).expect("gone");
        assert_eq!(mine.read("trees"), None, "spoilt, and no other");
        std::fs::remove_dir_all(&all).expect("gone");
    }
}
