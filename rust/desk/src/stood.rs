//! What takes a world's rules long kept on disk, a file each, from one start of the game to the next (`world::kept`): what stands on its tiles (the rules
//! take 30 ms a tile and a thread, and some 1,700 are round the eye: two thirds of all a load works out), its coarse squares' heights (some 0.3 s each).
//! A file is read in a fraction of one.
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use world::kept::{Keeper, Keeps};

use crate::kept::{read_now, tidied};

/// The text of every rule that says what stands where, summed as the game is built (`build.rs`).
const RULES: &str = env!("RULES_SUM");
/// The most the folder keeps, bytes: some six places, each with all that stands as far as trees are drawn (some 60 MB).
const MOST: u64 = 400_000_000;

struct Stood {
    folder: PathBuf,
    /// The same folder of the repository's other checkouts, only read: a new one starts with what they have.
    others: Arc<[PathBuf]>,
    world: u64,
}

/// Who keeps it all in the cache's folder: none where there can be no such folder.
pub fn keeper(cache: &Path) -> Option<Keeper> {
    let folder = cache.join("worlds");
    std::fs::create_dir_all(&folder).ok()?;
    let (others, own) = (Arc::from(crate::files::elsewhere(&folder)), folder.clone());
    // (Beside all else, as the shaders' is.)
    std::thread::spawn(move || tidied(&own, MOST));
    Some(Arc::new(move |world| Box::new(Stood { folder: folder.clone(), others: Arc::clone(&others), world: world_sum(world) })))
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
