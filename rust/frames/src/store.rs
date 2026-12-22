//! The tiles made, kept on disk while the tool is open (the owner, 2026-12-22: "keep them generating the background (not just the ones in
//! view)", "make sure the ones extracted but not saved/tagged are deleted from the temporary folder on close"): in the system's temporary
//! folder, `Stargate/frame-tiles/<process>-<decoder>-<time>/<w>x<h>/<frame>.rgb`, each the tile's pixels as they are (RGB, 3 bytes a pixel), read
//! back far faster than ffmpeg decodes them again. At most `CAP` bytes: past it, the tiles farthest from those in view are let go. Nothing
//! is made there until a tile is; all of it removed when its decoder goes (in a thread) or the window shuts (`close`, waited for); what a
//! copy that stopped without shutting left is removed by the next one (`sweep`): a folder is in use while its `in-use` file is open.
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The most the tiles kept on disk take, bytes (some 7,900 tiles 400 pixels wide).
pub const CAP: u64 = 2 << 30;

/// The file whose being open says a folder is in use.
const IN_USE: &str = "in-use";

#[derive(Clone)]
pub struct Store {
    inner: Arc<Inner>,
}

struct Inner {
    root: PathBuf,
    /// The most its tiles take, bytes.
    cap: u64,
    state: Mutex<State>,
    /// The frame of the first tile in view: what is let go first is farthest from it.
    focus: AtomicU64,
}

#[derive(Default)]
struct State {
    made: HashMap<[u32; 2], HashSet<u64>>,
    bytes: u64,
    /// Its `in-use` file, open while it is.
    open: Option<File>,
    /// Shut: nothing more written.
    closed: bool,
    /// The folder couldn't be written: tiles are no longer kept.
    broken: bool,
}

/// Where every copy keeps its tiles.
pub fn folder() -> PathBuf {
    std::env::temp_dir().join("Stargate").join("frame-tiles")
}

impl Store {
    /// The tiles of a decoder, kept in `<under>/<process>-<n>-<time>` (another copy of the tool in the process numbers its decoders from 1
    /// too); nothing made there yet.
    pub fn new(under: &Path, n: u32) -> Store {
        Store::capped(under, n, CAP)
    }

    /// Its tiles taking `cap` bytes at most.
    pub fn capped(under: &Path, n: u32, cap: u64) -> Store {
        let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let root = under.join(format!("{}-{n}-{time}", std::process::id()));
        Store { inner: Arc::new(Inner { root, cap, state: Mutex::new(State::default()), focus: AtomicU64::new(0) }) }
    }

    pub fn root(&self) -> &Path {
        &self.inner.root
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.inner.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn file(&self, frame: u64, [w, h]: [u32; 2]) -> PathBuf {
        self.inner.root.join(format!("{w}x{h}")).join(format!("{frame}.rgb"))
    }

    /// The frame of the first tile in view.
    pub fn focus(&self, frame: u64) {
        self.inner.focus.store(frame, Ordering::Relaxed);
    }

    pub fn has(&self, frame: u64, size: [u32; 2]) -> bool {
        self.state().made.get(&size).is_some_and(|m| m.contains(&frame))
    }

    /// The tiles of a size kept.
    pub fn count(&self, size: [u32; 2]) -> usize {
        self.state().made.get(&size).map_or(0, HashSet::len)
    }

    pub fn bytes(&self) -> u64 {
        self.state().bytes
    }

    /// No more is kept but in place of tiles farther from those in view (or none: shut, or the folder can't be written).
    pub fn full(&self) -> bool {
        let s = self.state();
        s.closed || s.broken || s.bytes >= self.inner.cap
    }

    /// A tile's pixels (RGBA) kept: whether it was. Past `CAP`, those farthest from the view let go first, of other sizes before.
    pub fn put(&self, frame: u64, size: [u32; 2], rgba: &[u8]) -> bool {
        self.keep(frame, size, &rgb_of(rgba))
    }

    /// A tile's pixels kept as `rgb_of` gives them.
    pub fn keep(&self, frame: u64, size: [u32; 2], rgb: &[u8]) -> bool {
        let mut s = self.state();
        if s.closed || s.broken || s.made.get(&size).is_some_and(|m| m.contains(&frame)) {
            return false;
        }
        let bytes = u64::from(size[0]) * u64::from(size[1]) * 3;
        if s.open.is_none() {
            match self.opened() {
                Some(f) => s.open = Some(f),
                None => {
                    s.broken = true;
                    return false;
                }
            }
        }
        while s.bytes + bytes > self.inner.cap {
            let focus = self.inner.focus.load(Ordering::Relaxed);
            let far = s.made.iter().flat_map(|(z, m)| m.iter().map(move |f| (*z != size, f.abs_diff(focus), *f, *z))).max();
            let Some((_, _, f, z)) = far else { break };
            std::fs::remove_file(self.file(f, z)).ok();
            if let Some(m) = s.made.get_mut(&z) {
                m.remove(&f);
            }
            s.bytes = s.bytes.saturating_sub(u64::from(z[0]) * u64::from(z[1]) * 3);
        }
        let path = self.file(frame, size);
        let written = rgb.len() as u64 == bytes && path.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&path, rgb).is_ok();
        if written {
            s.made.entry(size).or_default().insert(frame);
            s.bytes += bytes;
        } else {
            s.broken = true;
        }
        written
    }

    /// Its folder made, marked in use; then what copies no longer running left removed, in a thread (it may be much).
    fn opened(&self) -> Option<File> {
        std::fs::create_dir_all(&self.inner.root).ok()?;
        let open = open_in_use(&self.inner.root.join(IN_USE))?;
        if let Some(under) = self.inner.root.parent().map(Path::to_path_buf) {
            std::thread::spawn(move || sweep(&under));
        }
        Some(open)
    }

    /// A tile's pixels kept, RGBA: only one this store made.
    pub fn get(&self, frame: u64, size: [u32; 2]) -> Option<Vec<u8>> {
        if !self.has(frame, size) {
            return None;
        }
        let rgb = std::fs::read(self.file(frame, size)).ok()?;
        (rgb.len() == (size[0] * size[1] * 3) as usize).then(|| rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect())
    }

    /// Shut, and all it kept removed now (waited for).
    pub fn close(&self) {
        let mut s = self.state();
        s.closed = true;
        s.open = None;
        s.made.clear();
        s.bytes = 0;
        std::fs::remove_dir_all(&self.inner.root).ok();
    }

    /// Shut, all it kept removed in a thread (nothing waits).
    pub fn close_later(&self) {
        self.state().closed = true;
        let s = self.clone();
        std::thread::spawn(move || s.close());
    }
}

/// A tile's pixels as kept: RGB, 3 bytes a pixel.
pub fn rgb_of(rgba: &[u8]) -> Vec<u8> {
    rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

/// The `in-use` file made and held open so that no other copy can take it away (on Windows, a file open without sharing its deletion).
fn open_in_use(path: &Path) -> Option<File> {
    let mut o = std::fs::OpenOptions::new();
    o.create(true).truncate(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // (FILE_SHARE_READ | FILE_SHARE_WRITE: not FILE_SHARE_DELETE.)
        o.share_mode(1 | 2);
    }
    o.open(path).ok()
}

/// The folders under `under` no copy uses removed: those whose `in-use` file can be taken away, or that have none and are a minute old
/// (one just made may not have it yet). Off Windows, where a file open can be taken away, only those left a day.
pub fn sweep(under: &Path) {
    let Ok(all) = std::fs::read_dir(under) else { return };
    for e in all.flatten() {
        let dir = e.path();
        if !dir.is_dir() {
            continue;
        }
        let lock = dir.join(IN_USE);
        let old = |s: u64| dir.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() >= s);
        let free = if !cfg!(windows) {
            old(86_400)
        } else {
            match std::fs::remove_file(&lock) {
                Ok(()) => true,
                Err(e) => e.kind() == std::io::ErrorKind::NotFound && old(60),
            }
        };
        if free {
            std::fs::remove_dir_all(&dir).ok();
        }
    }
}

/// Every folder of this process removed now (the window shut: the decoders' threads may not have had the time).
pub fn close_all(under: &Path) {
    let own = format!("{}-", std::process::id());
    let Ok(all) = std::fs::read_dir(under) else { return };
    for e in all.flatten() {
        if e.file_name().to_string_lossy().starts_with(&own) {
            std::fs::remove_dir_all(e.path()).ok();
        }
    }
}
