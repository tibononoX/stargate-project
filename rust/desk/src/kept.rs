use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

/// The most a folder keeps, bytes: some thirty of all the programs, as they were at one time or another. A file read is new again, told once a day.
const MOST: u64 = 400_000_000;
const DAY: Duration = Duration::from_secs(86_400);
const TOOK: &str = "took.txt";

/// A program to start with no window of its own: a game with no console (one driven, the player's) had Windows open a black one for each text compiled,
/// several at once over the screen (the owner, 2026-12-23: "Hide the windows", ticket 103).
fn unseen(program: &Path) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut c, CREATE_NO_WINDOW);
    }
    c
}

/// Direct3D's code in a folder, a file for each text it was made from.
pub struct Kept {
    folder: PathBuf,
    /// The same folder of the repository's other checkouts: what one of them compiled is not compiled again (the owner, 2026-12-23, of a first load
    /// "SUPER long": each checkout began with none of it, each merge brought texts another had already). Only read.
    others: Vec<PathBuf>,
    compiler: PathBuf,
    /// How long each program took the last time it was compiled, s (`took.txt`, beside the folder; another checkout's where there is none here yet).
    took: Mutex<BTreeMap<String, f64>>,
}

impl Kept {
    /// None where DirectX's new compiler is not: wgpu then does it all.
    pub fn new(folder: PathBuf) -> Option<Kept> {
        let compiler = PathBuf::from(crate::files::dxc()?).with_file_name("dxc.exe");
        std::fs::create_dir_all(&folder).ok()?;
        let others = crate::files::elsewhere(&folder);
        let own = folder.clone();
        // (Beside all else: an end that cuts it short leaves what it had not come to.)
        std::thread::spawn(move || tidied(&own, MOST));
        let took = [&folder].into_iter().chain(&others).find_map(|f| times(&f.with_file_name(TOOK)));
        compiler.exists().then_some(Kept { folder, others, compiler, took: Mutex::new(took.unwrap_or_default()) })
    }
    fn file(&self, key: u64, kind: &str) -> PathBuf {
        self.folder.join(format!("{key:016x}.{kind}"))
    }
    /// A file to work in, its own: two threads, or two programs, may be given the same text at once, and each took the other's half-made file.
    fn own(&self, key: u64, kind: &str) -> PathBuf {
        self.file(key, &format!("{}-{:?}.{kind}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""))
    }
    /// A code whole in `part` given its name, at the end alone: a file half written is never taken. Another's there already is the same code.
    fn named(&self, key: u64, part: &Path) {
        if std::fs::rename(part, self.file(key, "dxil")).is_err() {
            let _ = std::fs::remove_file(part);
        }
    }
}

/// The programs' times as they are written: a line each, its name and its seconds.
fn times(file: &Path) -> Option<BTreeMap<String, f64>> {
    let text = std::fs::read_to_string(file).ok()?;
    let of = |l: &str| l.split_once(' ').and_then(|(name, s)| Some((name.to_string(), s.parse().ok().filter(|s: &f64| s.is_finite())?)));
    Some(text.lines().filter_map(of).collect())
}

/// What was read or made the longest ago deleted from a folder, till it holds no more than `most` bytes.
pub(crate) fn tidied(folder: &Path, most: u64) {
    let Ok(all) = std::fs::read_dir(folder) else { return };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = all
        .flatten()
        .filter_map(|e| {
            let of = e.metadata().ok()?;
            of.is_file().then_some((of.modified().ok()?, of.len(), e.path()))
        })
        .collect();
    files.sort_unstable_by_key(|f| std::cmp::Reverse(f.0));
    let mut sum = 0;
    for (_, bytes, path) in files {
        sum += bytes;
        if sum > most {
            let _ = std::fs::remove_file(path);
        }
    }
}
/// A file told read now, if it was not lately.
pub(crate) fn read_now(path: &Path) {
    let old = std::fs::metadata(path).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > DAY));
    if old && let Ok(f) = std::fs::File::options().write(true).open(path) {
        let _ = f.set_modified(SystemTime::now());
    }
}

impl draw::dxil::Dxil for Kept {
    fn kept(&self, key: u64) -> Option<Vec<u8>> {
        let own = self.file(key, "dxil");
        if let Ok(code) = std::fs::read(&own) {
            read_now(&own);
            return Some(code);
        }
        // (Another checkout's: this one's too from now on.)
        let code = self.others.iter().find_map(|o| std::fs::read(o.join(own.file_name()?)).ok())?;
        let part = self.own(key, "part");
        if std::fs::write(&part, &code).is_ok() {
            self.named(key, &part);
        }
        Some(code)
    }

    fn took(&self, name: &str) -> Option<f64> {
        self.took.lock().unwrap_or_else(PoisonError::into_inner).get(name).copied()
    }
    fn told_took(&self, name: &str, s: f64) {
        let mut took = self.took.lock().unwrap_or_else(PoisonError::into_inner);
        // (Far less than the last time: one of its two compilers alone had it to do.)
        if took.get(name).is_some_and(|old| s < 0.5 * old) {
            return;
        }
        took.insert(name.into(), s);
        let text: String = took.iter().map(|(n, s)| format!("{n} {s:.2}\n")).collect();
        let part = self.own(0, "took");
        if std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, self.folder.with_file_name(TOOK))).is_err() {
            let _ = std::fs::remove_file(&part);
        }
    }

    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Vec<u8>, String> {
        let (from, part) = (self.own(key, "hlsl"), self.own(key, "part"));
        std::fs::write(&from, hlsl).map_err(|e| e.to_string())?;
        // (HLSL 2018: what naga writes. As wgpu asks for it.)
        let asked = || unseen(&self.compiler).args(["-nologo", "-HV", "2018", "-no-warnings", "-Ges", "-E", entry, "-T", stage, "-Fo"]).arg(&part).arg(&from).output().map_err(|e| e.to_string());
        let mut told = asked();
        // (Ended with no word of why, it was cut short from outside, seen once: what is wrong in a text it says. Asked once more.)
        if told.as_ref().is_ok_and(|t| !t.status.success() && t.stderr.is_empty()) {
            told = asked();
        }
        let _ = std::fs::rename(&from, self.file(key, "hlsl"));
        let told = told?;
        if !told.status.success() {
            return Err(format!("{} (the compiler ended with {})", String::from_utf8_lossy(&told.stderr), told.status));
        }
        let code = std::fs::read(&part).map_err(|e| e.to_string())?;
        self.named(key, &part);
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draw::dxil::Dxil;

    fn folder(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("stargate-kept-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&f);
        std::fs::create_dir_all(&f).expect("a folder");
        f
    }

    #[test]
    fn what_another_checkout_compiled_is_taken_from_it() {
        let (mine, theirs) = (folder("mine"), folder("theirs"));
        std::fs::write(theirs.join("00000000000000ab.dxil"), b"code").expect("written");
        let k = Kept { folder: mine.clone(), others: vec![theirs.clone()], compiler: PathBuf::new(), took: Mutex::default() };
        assert_eq!((k.kept(0xab), k.kept(0xac)), (Some(b"code".to_vec()), None));
        std::fs::remove_dir_all(&theirs).expect("gone");
        assert_eq!(k.kept(0xab), Some(b"code".to_vec()), "its own from then on");
        assert_eq!(std::fs::read_dir(&mine).expect("there").count(), 1, "nothing half made left");
        std::fs::remove_dir_all(&mine).expect("gone");
    }

    #[test]
    fn how_long_each_took_is_known_the_next_time() {
        let all = folder("took");
        let k = Kept { folder: all.join("dxil"), others: Vec::new(), compiler: PathBuf::new(), took: Mutex::default() };
        std::fs::create_dir_all(&k.folder).expect("a folder");
        assert_eq!(k.took("sky"), None);
        for (name, s) in [("colour.living.7", 22.4), ("sky", 2.8), ("colour.living.7", 0.3), ("sky", 3.1)] {
            k.told_took(name, s);
        }
        let read = times(&all.join(TOOK)).expect("written");
        assert_eq!(read.into_iter().collect::<Vec<_>>(), [("colour.living.7".to_string(), 22.4), ("sky".to_string(), 3.1)], "not the time of one compiler alone");
        assert_eq!(std::fs::read_dir(&k.folder).expect("there").count(), 0, "nothing half made left");
        std::fs::remove_dir_all(&all).expect("gone");
    }

    #[test]
    fn the_oldest_go_once_there_are_too_many() {
        let f = folder("tidy");
        for k in 0..5u64 {
            let path = f.join(format!("{k}.dxil"));
            std::fs::write(&path, [0; 100]).expect("written");
            let file = std::fs::File::options().write(true).open(&path).expect("there");
            file.set_modified(SystemTime::now() - DAY * (10 - k as u32)).expect("told");
        }
        read_now(&f.join("0.dxil"));
        tidied(&f, 300);
        let mut left: Vec<_> = std::fs::read_dir(&f).expect("there").flatten().map(|e| e.file_name().into_string().expect("ours")).collect();
        left.sort();
        assert_eq!(left, ["0.dxil", "3.dxil", "4.dxil"], "the one read last is new again");
        std::fs::remove_dir_all(&f).expect("gone");
    }
}
