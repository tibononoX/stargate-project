//! Crash reports: what a run knew when it failed, written to a file on the player's own computer. Nothing is sent anywhere.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use web_time::{Instant, SystemTime, UNIX_EPOCH};

use base::report::{Black, Was, hidden, said};
use draw::scene::Marks;

use crate::card::Card;
use crate::flown::Flown;
use crate::told::Told;

/// So many reports are kept, the oldest going; so many lines of log in each.
const KEPT: usize = 10;
const LINES: usize = 256;
/// So many faults of one run wait for its log.
const FAULTS: usize = 20;
/// The file a run holds while it lasts, with what it knows, written again so often: one found at a start is a run that did not end.
const RUNNING: &str = "running.txt";
/// There from the start of a visit (`--visit`) to that of the next game played: its end says nothing of the save's place.
const VISIT: &str = "visit.txt";
const AGAIN: Duration = Duration::from_secs(5);
/// The fact that says how long it was played, s; so long, the place it is in does not stop it.
const PLAYED: &str = "played";
const LASTED: f64 = 60.0;
/// So long after another card is had, jobs that work with the lost one may still end, and fail: a second of them at the most in what was seen (ticket 239).
const LATE: Duration = Duration::from_secs(20);

pub struct Reports {
    pub black: Arc<Black>,
    folder: PathBuf,
    /// What is nobody's business: the player's name, the computer's, the folders that hold them.
    hide: Vec<String>,
    /// What failed since it was last asked: a report's whole text, a job's word after that one.
    faults: Mutex<Vec<String>>,
    ended: AtomicBool,
    /// Its running file is being written, or taken away.
    file: Mutex<()>,
    /// Whether it has had a card: what fails before is a wrong word on the command line, and no report.
    began: AtomicBool,
    /// Whether the card it draws with is lost; when one was last had in the place of a lost one.
    lost: Mutex<(Option<Arc<AtomicBool>>, Option<Instant>)>,
}

impl Reports {
    /// In a folder of logs, made if it is not there. A run before this one that did not end well is said, with where its report is. From now on a panic
    /// on any thread writes one.
    pub fn start(folder: &Path, t: &Told) -> Arc<Reports> {
        let names = ["USERPROFILE", "HOME", "USERNAME", "USER", "COMPUTERNAME", "HOSTNAME"];
        // (Where a player put the game and its files first: a folder within another of these is told whole.)
        let own = crate::away::AWAY.then(|| [crate::files::root().ok(), std::env::current_exe().ok().and_then(|e| Some(e.parent()?.into()))]);
        let own = own.into_iter().flatten().flatten().map(|p| p.to_string_lossy().into_owned());
        let r = Reports::hiding(folder, own.chain(names.iter().filter_map(|n| std::env::var(n).ok())).collect());
        r.before();
        r.visits(t.visit);
        r.fewer();
        r.black.fact("build", format!("{} {}, {}", crate::built::version(), if cfg!(debug_assertions) { "debug" } else { "release" }, std::env::consts::OS));
        r.told(t);
        r.keep();
        let (hooked, was) = (r.clone(), std::panic::take_hook());
        std::panic::set_hook(Box::new(move |p| {
            let what = p.payload().downcast_ref::<&str>().map(|s| (*s).to_string()).or_else(|| p.payload().downcast_ref::<String>().cloned());
            let at = p.location().map_or_else(String::new, |l| format!(" at {}:{}:{}", l.file(), l.line(), l.column()));
            let thread = std::thread::current().name().unwrap_or("a thread").to_string();
            if hooked.of_a_lost_card(&thread, p.location().map_or("", |l| l.file())) {
                hooked.black.say(format_args!("what was at work with the lost card is let go: {}{at}, on {thread}", what.as_deref().unwrap_or("a panic").lines().next().unwrap_or_default()));
                return;
            }
            was(p);
            let trace: Vec<String> = std::backtrace::Backtrace::force_capture().to_string().lines().take(48).map(|l| l.trim().to_string()).collect();
            if let Some(to) = hooked.traced(&format!("{}{at}, on {thread}", what.unwrap_or_else(|| "a panic".into())), &trace) {
                eprintln!("a report of it is in {}", to.display());
            }
        }));
        let kept = r.clone();
        // (No job of the pool's: it lasts as long as the run, and must write though the pool is stuck.)
        let _ = std::thread::Builder::new().name("reports".into()).spawn(move || {
            while !kept.ended.load(Relaxed) {
                std::thread::sleep(AGAIN);
                kept.keep();
            }
        });
        r
    }
    /// Its folder made, nothing told yet: these are in none of its files.
    pub(crate) fn hiding(folder: &Path, hide: Vec<String>) -> Arc<Reports> {
        let _ = std::fs::create_dir_all(folder);
        Arc::new(Reports { black: Arc::new(Black::new(LINES)), folder: folder.into(), hide, faults: Mutex::default(), ended: AtomicBool::new(false), file: Mutex::default(), began: AtomicBool::new(false), lost: Mutex::default() })
    }
    pub fn hide(&self) -> &[String] {
        &self.hide
    }
    /// What failed since it was last asked, for the run's own log.
    pub fn faults(&self) -> Vec<String> {
        self.faults.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default()
    }
    fn faulty(&self, text: String) {
        if let Ok(mut all) = self.faults.lock()
            && all.len() < FAULTS
        {
            all.push(text);
        }
    }
    /// Whether the last run that kept its reports in `folder` ended well (or there was none), or as good as well for the player's save, which is then gone on with: asked before
    /// `start`, which takes its word away. However a visit ended, that save is where it was: well.
    pub fn ended_well(folder: &Path) -> bool {
        let Ok(last) = std::fs::read(folder.join(RUNNING)) else { return true };
        let last = String::from_utf8_lossy(&last).into_owned();
        let last = match last.strip_prefix("report: ") {
            Some(name) => std::fs::read_to_string(folder.join(name.trim())).unwrap_or_default(),
            None => last,
        };
        // (It played on for long: the power, or Windows shut with it open, no fault of the place it was in.)
        let played = said(&last, PLAYED).and_then(|s| s.parse::<f64>().ok());
        folder.join(VISIT).exists() || played.is_some_and(|s| s >= LASTED)
    }
    /// It is being played, its world in, since so many seconds.
    pub fn plays(&self, s: f64) {
        self.black.fact(PLAYED, format!("{s:.0}"));
    }
    fn visits(&self, it: bool) {
        let file = self.folder.join(VISIT);
        let _ = if it { std::fs::write(file, "") } else { std::fs::remove_file(file) };
    }
    /// Where its files are written.
    pub fn folder(&self) -> &Path {
        &self.folder
    }
    /// A run before this one that did not end: where the report it wrote is; if it wrote none, what it last knew becomes one.
    fn before(&self) {
        let running = self.folder.join(RUNNING);
        let Ok(last) = std::fs::read_to_string(&running) else { return };
        let its = match last.strip_prefix("report: ") {
            Some(name) => Some(self.folder.join(name.trim())),
            None => {
                let to = self.folder.join(format!("fault-{}-not-ended.txt", stamp()));
                std::fs::rename(&running, &to).ok().map(|()| to)
            }
        };
        let _ = std::fs::remove_file(&running);
        if let Some(to) = its.filter(|to| to.exists()) {
            println!("the run before this one did not end well: what it knew is in {}\n  to start where it was: --from-report={}", to.display(), to.display());
        }
    }
    /// What the program was told, as far as a fault may hang on it.
    fn told(&self, t: &Told) {
        let b = &self.black;
        if let Some(w) = &t.world_named {
            // (A first one being drawn may be another once it is made: told then, `window.rs`.)
            b.fact("world", if t.from.first.is_some() { "a first one, being drawn".into() } else { w.clone() });
        }
        if let crate::start::From { gate: world::worlds::Stand::At(up, facing), .. } = t.from {
            b.fact("gate", [up[0], up[1], up[2], facing].map(|v| v.to_string()).join(","));
        }
        let size = t.size.map_or("the window's".into(), |s| format!("{}x{}", s[0], s[1]));
        b.fact("settings", format!("size {size}, full screen {}, frames unbound {}, {}", t.full, t.free, if t.by.vulkan { "Vulkan" } else { "Direct3D 12" }));
        b.fact("doing", if t.world.is_some() { "flying over a world" } else { "a view of today's" });
    }
    /// The card it draws with, said again when another is had.
    pub fn card(&self, card: &Card) {
        self.began.store(true, Relaxed);
        self.black.fact("card", card.name.clone());
        self.black.fact("driver", card.driver.clone());
        self.has(card.lost_flag());
    }
    fn has(&self, lost: Arc<AtomicBool>) {
        if let Ok(mut l) = self.lost.lock() {
            if l.0.as_ref().is_some_and(|was| was.load(Relaxed)) {
                l.1 = Some(Instant::now());
            }
            l.0 = Some(lost);
        }
    }
    /// Whether what failed on this thread, in this file, was at work with a card since lost: nobody's fault, and nobody waits for it, all being made again on the
    /// next. Any thread's while the card is lost, a frame's too (`window/lost.rs` makes it again); a job of the pool's alone for a while after another is had.
    fn of_a_lost_card(&self, thread: &str, file: &str) -> bool {
        let Ok(l) = self.lost.lock() else { return false };
        let (lost, late) = (l.0.as_ref().is_some_and(|c| c.load(Relaxed)), l.1.is_some_and(|t| t.elapsed() < LATE));
        file.contains("wgpu") && (lost || late && thread.starts_with(base::jobs::NAMED))
    }
    /// A fault told: its report written, where it is. None: one was written already by this run, or the file could not be.
    pub fn write(&self, fault: &str) -> Option<PathBuf> {
        self.traced(fault, &[])
    }
    /// The same, with the way the program had gone to it.
    fn traced(&self, fault: &str, trace: &[String]) -> Option<PathBuf> {
        if self.black.told_once() {
            self.faulty(hidden(fault, &self.hide));
            return None;
        }
        let to = self.folder.join(format!("fault-{}.txt", stamp()));
        let mut text = self.black.report(&hidden(fault, &self.hide), &self.hide);
        if !trace.is_empty() {
            text += &hidden(&format!("trace:\n  {}\n", trace.join("\n  ")), &self.hide);
        }
        self.faulty(text.clone());
        std::fs::write(&to, text).ok()?;
        // (The run's own file now names it: the next start says where it is, if this one ends here.)
        let _one = self.file.lock();
        self.ended.store(true, Relaxed);
        let _ = std::fs::write(self.folder.join(RUNNING), format!("report: {}\n", to.file_name().and_then(|n| n.to_str()).unwrap_or_default()));
        self.fewer();
        Some(to)
    }
    /// What it knows now, for a run that ends without a word (its card's driver, the power): `before` finds it.
    fn keep(&self) {
        let text = self.black.report("the run did not end", &self.hide);
        let _one = self.file.lock();
        if !self.ended.load(Relaxed) {
            crate::files::keep(&self.folder.join(RUNNING), &text);
        }
    }
    /// The run ends on an error it tells: its report, where it had begun to draw.
    pub fn failed(&self, error: &str) {
        match self.began.load(Relaxed).then(|| self.write(error)).flatten() {
            Some(to) => eprintln!("a report of it is in {}", to.display()),
            None if self.black.told_twice() => {}
            None => self.ended(),
        }
    }
    /// Each frame: where one is over a world.
    pub fn at(&self, f: &Flown) {
        let at = &f.at;
        self.black.was(&Was { eye: [at.up[0], at.up[1], at.up[2], at.y, at.yaw, at.pitch], now: f.now() });
    }
    /// A scene's passes told to it as they are drawn.
    pub fn watch(&self, scene: &mut draw::scene::Scene) {
        self.black.fact("edges", format!("{:?}", scene.smoothing().edges));
        self.black.passes(draw::list::FRAME.iter().map(|p| p.name));
        scene.marks = Marks(Some(self.black.clone()));
    }
    /// The run ends well.
    pub fn ended(&self) {
        let _one = self.file.lock();
        self.ended.store(true, Relaxed);
        let _ = std::fs::remove_file(self.folder.join(RUNNING));
    }
    /// Every report there, the oldest first.
    fn all(&self) -> Vec<PathBuf> {
        let Ok(files) = std::fs::read_dir(&self.folder) else { return Vec::new() };
        let mut all: Vec<PathBuf> =
            files.filter_map(|f| Some(f.ok()?.path())).filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("fault-"))).collect();
        all.sort();
        all
    }
    fn fewer(&self) {
        let all = self.all();
        for old in &all[..all.len().saturating_sub(KEPT)] {
            let _ = std::fs::remove_file(old);
        }
    }
}

/// The moment, ms.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}
/// The same, as a name that sorts by time.
pub fn stamp() -> String {
    format!("{:014}", now())
}

/// What a report tells of where it was: its world as it is named, its gate if one was said, its eye, its world's time, ms.
pub struct Where {
    pub world: String,
    pub gate: Option<[f64; 4]>,
    pub eye: [f64; 6],
    pub now: f64,
}
pub fn read(file: &str) -> Result<Where, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let numbers = |name: &str| -> Option<Vec<f64>> { said(&text, name)?.split(',').map(|v| v.trim().parse().ok()).collect() };
    let world = said(&text, "world").ok_or(format!("{file}: it tells of no world"))?.to_string();
    let eye = numbers("eye").and_then(|v| <[f64; 6]>::try_from(v).ok()).ok_or(format!("{file}: it does not tell where it was"))?;
    let now = numbers("now").and_then(|v| v.first().copied()).ok_or(format!("{file}: it does not tell when it was"))?;
    Ok(Where { world, gate: numbers("gate").and_then(|v| v.try_into().ok()), eye, now })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A job of the pool's that fails in the card's own code while its card is lost, or just after another was had, is no fault; any other is (ticket 239).
    #[test]
    fn a_job_at_work_with_a_lost_card_is_no_fault() {
        let r = Reports::hiding(&std::env::temp_dir().join("sg-lost-card"), Vec::new());
        let (one, two) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let job = |r: &Reports| r.of_a_lost_card("pool 7", "wgpu-31.0.1/src/util/device.rs");
        assert!(!job(&r));
        r.has(one.clone());
        assert!(!job(&r), "its card is there");
        one.store(true, Relaxed);
        assert!(job(&r), "lost, not met yet");
        assert!(r.of_a_lost_card("main", "wgpu-31.0.1/src/util/device.rs") && !r.of_a_lost_card("main", "desk/src/window.rs"), "a frame's");
        r.has(two);
        assert!(job(&r), "another just had");
        assert!(!r.of_a_lost_card("main", "wgpu-31.0.1/src/util/device.rs") && !r.of_a_lost_card("pool 7", "desk/src/afield.rs"));
        r.lost.lock().unwrap().1 = None;
        assert!(!job(&r), "long after");
        let _ = std::fs::remove_dir_all(r.folder());
    }
}
