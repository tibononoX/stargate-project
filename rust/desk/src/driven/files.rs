//! The orders' folder: whose it is (`ready`), its files of orders (`<name>.orders`, written whole under another name first by whoever sends them, then
//! renamed), taken one by one by their names, each answered in `<name>.answer`.
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The folder is looked at so often at the most, s.
const LOOKS: f64 = 0.04;

pub struct Files {
    pub folder: PathBuf,
    looked: f64,
    /// Held open for as long as the program runs: no other can be driven from the same folder.
    _ready: File,
}
impl Files {
    pub fn open(folder: &Path, who: Option<&str>) -> Result<Files, String> {
        let wrong = |e: std::io::Error| format!("--drive={}: {e}", folder.display());
        std::fs::create_dir_all(folder).map_err(wrong)?;
        let folder = std::path::absolute(folder).map_err(wrong)?;
        let mut asked = File::options();
        asked.write(true).create(true).truncate(true);
        #[cfg(windows)]
        {
            // (Read by whoever sends orders, written by no other program meanwhile.)
            use std::os::windows::fs::OpenOptionsExt;
            asked.share_mode(1);
        }
        let mut ready = asked.open(folder.join("ready")).map_err(|e| format!("--drive={}: another program is driven from there ({e})", folder.display()))?;
        let program = std::env::current_exe().ok().and_then(|p| Some(p.file_stem()?.to_string_lossy().into_owned())).unwrap_or_default();
        write!(ready, "pid: {}\nprogram: {program}\nwho: {}\n", std::process::id(), who.unwrap_or("")).and_then(|()| ready.flush()).map_err(wrong)?;
        println!("driven from {}", folder.display());
        Ok(Files { folder, looked: f64::NEG_INFINITY, _ready: ready })
    }
    /// The next file of orders there: its name, what it says. It is renamed (`<name>.taken`), so it is done once.
    pub fn next(&mut self, now: f64) -> Option<(String, String)> {
        if now - self.looked < LOOKS {
            return None;
        }
        self.looked = now;
        let all = std::fs::read_dir(&self.folder).ok()?.flatten().map(|f| f.path());
        let first = all.filter(|p| p.extension().is_some_and(|e| e == "orders")).min()?;
        let taken = first.with_extension("taken");
        std::fs::rename(&first, &taken).ok()?;
        let name = first.file_stem()?.to_string_lossy().into_owned();
        match std::fs::read_to_string(&taken) {
            Ok(text) => Some((name, text)),
            Err(e) => {
                self.answer(&name, &format!("nothing done: {e}\n"), None);
                None
            }
        }
    }
    /// While orders are in hand: a later file that says `close` and no more, taken; its name. (Behind a list that stood still, it was heard once that was over.)
    pub fn closing(&mut self, now: f64) -> Option<String> {
        if now - self.looked < 6.0 * LOOKS {
            return None;
        }
        self.looked = now;
        let all = std::fs::read_dir(&self.folder).ok()?.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "orders"));
        let one = all.filter(|p| std::fs::read_to_string(p).is_ok_and(|t| t.trim() == "close")).min()?;
        std::fs::rename(&one, one.with_extension("taken")).ok()?;
        Some(one.file_stem()?.to_string_lossy().into_owned())
    }
    /// Its answer, there whole or not at all; `all`: what every order of it said, in `answer.txt`, there before it.
    pub fn answer(&self, name: &str, text: &str, all: Option<&str>) {
        if let Some(Err(e)) = all.map(|all| std::fs::write(self.folder.join("answer.txt"), all)) {
            println!("answer.txt could not be written: {e}");
        }
        let (to, beside) = (self.folder.join(format!("{name}.answer")), self.folder.join(format!("{name}.answer.new")));
        if let Err(e) = std::fs::write(&beside, text).and_then(|()| std::fs::rename(&beside, &to)) {
            println!("an answer could not be written: {}: {e}", to.display());
        }
    }
}
