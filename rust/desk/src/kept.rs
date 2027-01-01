use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use base::jobs::Pool;
use draw::dxil::Dxil;
use draw::programs::Trust;

use crate::card::Card;

/// The most a folder keeps, bytes: some thirty of all the programs, as they were at one time or another. A file read is new again, told once a day.
const MOST: u64 = 400_000_000;
const DAY: Duration = Duration::from_secs(86_400);
const TOOK: &str = "took.txt";
/// The folder a release brings them in (`scripts/release.mjs`).
const BROUGHT: &str = "shaders";
/// How often the compiler is asked for one text, where it could not be run.
const TRIES: u32 = 4;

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
    /// What a release brings ready-made, beside the program (`--shaders`): only read, and no file of it touched, as the launcher holds each to its sum.
    brought: Option<PathBuf>,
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
        let brought = crate::away::beside(BROUGHT);
        compiler.exists().then_some(Kept { folder, others, brought, compiler, took: Mutex::new(took.unwrap_or_default()) })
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

impl Dxil for Kept {
    fn kept(&self, key: u64) -> Option<Vec<u8>> {
        let own = self.file(key, "dxil");
        if let Ok(code) = std::fs::read(&own) {
            read_now(&own);
            return Some(code);
        }
        if let Some(code) = self.brought.as_ref().and_then(|b| std::fs::read(b.join(own.file_name()?)).ok()) {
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

    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Option<Vec<u8>>, String> {
        let (from, part, words) = (self.own(key, "hlsl"), self.own(key, "part"), self.own(key, "words"));
        // (What it says goes in a file, not through a pipe: in Wine the reading of one most likely ended, once, with "OS error 731", a wait's answer taken for a fault, and one
        // such among hundreds of texts stopped the game: the owner's friend in Proton, 2026-12-31, ticket 292.)
        let asked = || -> std::io::Result<(std::process::ExitStatus, String)> {
            let mut c = unseen(&self.compiler);
            c.args(["-nologo", "-HV", "2018", "-no-warnings", "-Ges", "-E", entry, "-T", stage, "-Fo"]).arg(&part).arg(&from);
            let ended = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(std::fs::File::create(&words)?).status()?;
            Ok((ended, String::from_utf8_lossy(&std::fs::read(&words)?).into_owned()))
        };
        let mut code = std::fs::write(&from, hlsl).map_err(|e| e.to_string()).map(|()| None);
        let tries = if code.is_ok() { TRIES } else { 0 };
        for again in 0..tries {
            std::thread::sleep(Duration::from_millis(50) * again);
            code = match asked() {
                Ok((ended, _)) if ended.success() => std::fs::read(&part).map(Some).map_err(|e| e.to_string()),
                // (Ended with no word of why, it was cut short from outside, seen once: what is wrong in a text it says.)
                Ok((ended, said)) if said.trim().is_empty() => Err(format!("it ended with {ended}")),
                Ok((ended, said)) => {
                    let _ = std::fs::rename(&from, self.file(key, "hlsl"));
                    for f in [&part, &words] {
                        let _ = std::fs::remove_file(f);
                    }
                    return Err(format!("{said} (the compiler ended with {ended})"));
                }
                Err(e) => Err(e.to_string()),
            };
            if code.is_ok() {
                break;
            }
        }
        let _ = std::fs::rename(&from, self.file(key, "hlsl"));
        let _ = std::fs::remove_file(&words);
        match code {
            Ok(code) => {
                self.named(key, &part);
                Ok(code)
            }
            Err(e) => {
                eprintln!("the compiler can't be run here, wgpu's is used: {e}");
                let _ = std::fs::remove_file(&part);
                Ok(None)
            }
        }
    }
}

/// The same, each code laid in a folder besides, for a release to bring.
struct Laid {
    of: Arc<dyn Dxil>,
    to: PathBuf,
}
impl Laid {
    fn lay(&self, key: u64, code: &[u8]) -> Result<(), String> {
        let to = self.to.join(format!("{key:016x}.dxil"));
        std::fs::write(&to, code).map_err(|e| format!("{}: {e}", to.display()))
    }
}
impl Dxil for Laid {
    fn kept(&self, key: u64) -> Option<Vec<u8>> {
        // (One that can't be laid is made again, and what is wrong said there.)
        self.of.kept(key).filter(|code| self.lay(key, code).is_ok())
    }
    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Option<Vec<u8>>, String> {
        let code = self.of.made(key, hlsl, stage, entry)?.ok_or("its compiler can't be run here")?;
        self.lay(key, &code)?;
        Ok(Some(code))
    }
    fn took(&self, name: &str) -> Option<f64> {
        self.of.took(name)
    }
    fn told_took(&self, name: &str, s: f64) {
        self.of.told_took(name, s);
    }
}
/// `--shaders`: the code of every shader a player may meet, on any world, laid in the folder `to`.
pub fn laid(card: &Card, pool: &Pool, trust: &Trust, to: &Path) -> Result<(), String> {
    let from = web_time::Instant::now();
    let of = trust.dxil.clone().ok_or("only DirectX 12's code is kept")?;
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let trust = Trust { dxil: Some(Arc::new(Laid { of, to: to.into() })), ..trust.clone() };
    pool.all_hands(true);
    let n = draw::all_made::all_made((&card.device, &trust), (&crate::kinds::KINDS, wgpu::TextureFormat::Bgra8Unorm), pool)?;
    let sizes: Vec<u64> = std::fs::read_dir(to).map_err(|e| e.to_string())?.flatten().filter_map(|f| Some(f.metadata().ok()?.len())).collect();
    println!("{n} shaders in {} files, {:.1} MB, in {:.0} s", sizes.len(), sizes.iter().sum::<u64>() as f64 / 1e6, from.elapsed().as_secs_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let k = Kept { folder: mine.clone(), others: vec![theirs.clone()], brought: None, compiler: PathBuf::new(), took: Mutex::default() };
        assert_eq!((k.kept(0xab), k.kept(0xac)), (Some(b"code".to_vec()), None));
        std::fs::remove_dir_all(&theirs).expect("gone");
        assert_eq!(k.kept(0xab), Some(b"code".to_vec()), "its own from then on");
        assert_eq!(std::fs::read_dir(&mine).expect("there").count(), 1, "nothing half made left");
        std::fs::remove_dir_all(&mine).expect("gone");
    }

    /// What a release brings is read where it lies: neither copied into the player's own nor changed, its date least of all; each code laid is one it finds.
    #[test]
    fn what_a_release_brings_is_read_and_left_as_it_is() {
        let (mine, brought) = (folder("player"), folder("brought"));
        let with = |brought| Kept { folder: mine.clone(), others: Vec::new(), brought, compiler: PathBuf::new(), took: Mutex::default() };
        std::fs::write(mine.join("00000000000000ab.dxil"), b"code").expect("written");
        assert_eq!(Laid { of: Arc::new(with(None)), to: brought.clone() }.kept(0xab), Some(b"code".to_vec()));
        std::fs::remove_file(mine.join("00000000000000ab.dxil")).expect("gone");
        let (file, old) = (brought.join("00000000000000ab.dxil"), SystemTime::now() - DAY * 9);
        std::fs::File::options().write(true).open(&file).and_then(|f| f.set_modified(old)).expect("told");
        let dated = || std::fs::metadata(&file).and_then(|m| m.modified()).expect("its date");
        let (was, k) = (dated(), with(Some(brought.clone())));
        assert_eq!((k.kept(0xab), k.kept(0xac)), (Some(b"code".to_vec()), None));
        assert_eq!((dated(), std::fs::read_dir(&mine).expect("there").count()), (was, 0));
        for f in [&mine, &brought] {
            std::fs::remove_dir_all(f).expect("gone");
        }
    }

    /// Its code; its words where the text is wrong; none where it can't be run, for wgpu to do it. Nothing half made is left.
    #[test]
    fn a_text_wrong_is_told_and_a_compiler_that_cannot_run_is_done_without() {
        let f = folder("made");
        let with = |compiler: PathBuf| Kept { folder: f.clone(), others: Vec::new(), brought: None, compiler, took: Mutex::default() };
        let good = "float4 p() : SV_Target { return 1; }";
        assert_eq!(with(f.join("none.exe")).made(1, good, "ps_6_0", "p"), Ok(None));
        if let Some(dxc) = crate::files::dxc() {
            let k = with(PathBuf::from(dxc).with_file_name("dxc.exe"));
            assert!(k.made(2, "float4 p() : SV_Target { return nothing; }", "ps_6_0", "p").is_err_and(|e| e.contains("nothing")));
            let code = k.made(3, good, "ps_6_0", "p").expect("right").expect("run");
            assert!(code.starts_with(b"DXBC") && k.kept(3) == Some(code));
        }
        let left = std::fs::read_dir(&f).expect("there").flatten().map(|e| e.file_name().into_string().expect("ours"));
        assert!(left.into_iter().all(|n| n.len() == 16 + 5 && (n.ends_with(".hlsl") || n.ends_with(".dxil"))), "something half made is left");
        std::fs::remove_dir_all(&f).expect("gone");
    }

    #[test]
    fn how_long_each_took_is_known_the_next_time() {
        let all = folder("took");
        let k = Kept { folder: all.join("dxil"), others: Vec::new(), brought: None, compiler: PathBuf::new(), took: Mutex::default() };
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
