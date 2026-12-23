use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// The most a folder keeps, bytes: some thirty of all the programs, as they were at one time or another. A file read is new again, told once a day.
const MOST: u64 = 400_000_000;
const DAY: Duration = Duration::from_secs(86_400);

/// Direct3D's code in a folder, a file for each text it was made from.
pub struct Kept {
    folder: PathBuf,
    /// The same folder of the repository's other checkouts: what one of them compiled is not compiled again (the owner, 2026-12-23, of a first load
    /// "SUPER long": each checkout began with none of it, each merge brought texts another had already). Only read.
    others: Vec<PathBuf>,
    compiler: PathBuf,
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
        compiler.exists().then_some(Kept { folder, others, compiler })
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

    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Vec<u8>, String> {
        let (from, part) = (self.own(key, "hlsl"), self.own(key, "part"));
        std::fs::write(&from, hlsl).map_err(|e| e.to_string())?;
        // (HLSL 2018: what naga writes. As wgpu asks for it.)
        let told = Command::new(&self.compiler)
            .args(["-nologo", "-HV", "2018", "-no-warnings", "-Ges", "-E", entry, "-T", stage, "-Fo"])
            .arg(&part)
            .arg(&from)
            .output()
            .map_err(|e| e.to_string());
        let _ = std::fs::rename(&from, self.file(key, "hlsl"));
        let told = told?;
        if !told.status.success() {
            return Err(String::from_utf8_lossy(&told.stderr).into_owned());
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
        let k = Kept { folder: mine.clone(), others: vec![theirs.clone()], compiler: PathBuf::new() };
        assert_eq!((k.kept(0xab), k.kept(0xac)), (Some(b"code".to_vec()), None));
        std::fs::remove_dir_all(&theirs).expect("gone");
        assert_eq!(k.kept(0xab), Some(b"code".to_vec()), "its own from then on");
        assert_eq!(std::fs::read_dir(&mine).expect("there").count(), 1, "nothing half made left");
        std::fs::remove_dir_all(&mine).expect("gone");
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
