//! A run's telemetry (docs/systems/profiler.md; the owner, 2026-12-23: "fed directly by the game logs if possible, showing performances details"): what
//! its frames took, on the card and on the processor, what it held in memory, its late frames and what ran in them: a line every two seconds in a
//! file on the player's own computer, `logs/runs/`. With them, what the run was as it went: the computer (`computer.rs`), what is set (`options.rs`), what was
//! loaded, what the player did (`did.rs`), what went wrong, how it ended. A smaller one goes with it, `logs/sent/` (`sent.rs`), the one a player's launcher may send. The game
//! sends nothing anywhere.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;
use web_time::Instant;

use base::profile::{Lane, Profiler, Span};
use serde_json::{Value, json};

use crate::reports::Reports;

pub mod did;
pub mod land;
pub mod options;
mod sent;

/// The folders of a run's two files, in the reports': the whole one, and the one that may be sent. (Apart: whoever reads the runs would take each for two.)
const RUNS: &str = "runs";
const SENT: &str = "sent";
/// So many runs are kept, the oldest going.
const KEPT: usize = 20;
/// How often a line is written.
const EACH: Duration = Duration::from_secs(2);
/// How often a player's run tells where one is.
const PLACED: Duration = Duration::from_secs(10);
/// How many of a late frame's stretches are told, the longest.
const MOST: usize = 12;

/// How many frames took each time: a tenth of a millisecond apart up to 100 ms, a millisecond up to 2 s, all longer ones together. Room of its own, so
/// that a frame counted asks for no memory.
struct Times(Box<[u32]>);
const FINE: usize = 1000;
const COARSE: usize = 1900;
impl Default for Times {
    fn default() -> Times {
        Times(vec![0; FINE + COARSE + 1].into())
    }
}
impl Times {
    fn count(&mut self, ms: f64) {
        let k = if ms < 100.0 { (ms * 10.0).round() as usize } else { FINE + (ms - 100.0).round() as usize };
        self.0[k.min(FINE + COARSE)] += 1;
    }
    /// `[[ms, frames], …]`, the shortest first, and all counted anew.
    fn told(&mut self) -> Value {
        let all = self.0.iter_mut().enumerate().filter(|(_, n)| **n > 0);
        all.map(|(k, n)| json!([if k < FINE { k as f64 / 10.0 } else { (k - FINE) as f64 + 100.0 }, std::mem::take(n)])).collect()
    }
}

/// How a stretch of a frame counts in the processor's work: `drawn` holds `shown`, which only waits for the screen.
pub fn works(name: &str) -> i64 {
    match name {
        "drawn" | "what is heard" | "files and programs" => 1,
        "shown" => -1,
        _ => 0,
    }
}
/// Whether it is the processor waiting for the screen.
pub fn waits(name: &str) -> bool {
    matches!(name, "the screen's picture" | "shown")
}

/// Where one is, as each line says it: the world, how high, whether on foot on its land (not sat in a jumper, nor aboard one in the air).
#[derive(Default)]
pub struct Place {
    pub world: String,
    pub high: f64,
    pub foot: bool,
    /// What was made of its land since the last line (`land::Made::told`).
    pub land: Value,
}

/// Sums by name, and of their squares, in the order they came.
type Sums = Vec<(&'static str, f64, f64)>;
fn add(to: &mut Sums, name: &'static str, ms: f64) {
    match to.iter_mut().find(|s| s.0 == name) {
        Some(s) => (s.1, s.2) = (s.1 + ms, s.2 + ms * ms),
        None => to.push((name, ms, ms * ms)),
    }
}
fn means(of: &Sums, by: f64) -> Value {
    of.iter().map(|(name, ms, _)| json!([name, thousandth(ms / by.max(1.0))])).collect()
}
/// The same, and how far from its mean a frame's is, as a rule (its standard deviation): what is dear on some frames alone makes them uneven.
fn spreads(of: &Sums, by: f64) -> Value {
    let by = by.max(1.0);
    of.iter().map(|(name, ms, squares)| json!([name, thousandth(ms / by), thousandth((squares / by - (ms / by).powi(2)).max(0.0).sqrt())])).collect()
}
fn thousandth(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub struct Telemetry {
    /// Lines on their way to the file: a thread of its own writes them, so that no frame waits for the disk.
    lines: Option<Sender<Value>>,
    thread: Option<JoinHandle<()>>,
    began: Instant,
    name: String,
    /// Since the last line: when it was, its frames, the longest, ms; the card's frames read and the processor's frames told, each part summed, ms.
    since: Instant,
    frames: u32,
    longest: f64,
    times: Times,
    /// How many frames were seen for one of the screen's refreshes, for two, and so on, the last with all that were for more (`in_step.rs`).
    seen: [u32; 8],
    card: (u32, Sums),
    cpu: (u32, Sums),
    /// Up to when the profiler was read.
    read: u64,
    first: bool,
    /// Where its faults are told, to be in its file too.
    reports: Arc<Reports>,
    did: did::Did,
    options: options::Options,
    /// A world being opened, since when; whether the first one is, and how many rides through the gate were told.
    opening: Option<Instant>,
    opened: bool,
    rides: u32,
    /// The window's size and what the world is drawn at, as last told.
    size: [[u32; 2]; 2],
    /// When it was last told where one is.
    placed: Option<Instant>,
    /// The card's memory left to the game when it was last asked, bytes, on its own thread; none asked yet: all of it.
    left: Arc<AtomicU64>,
    /// How it ends, once that is known.
    ends: Option<&'static str>,
}
/// How a run that stopped by itself ends.
const FAULT: &str = "a fault";

impl Telemetry {
    /// A run's file in the reports' folder, its first line what the run is; `card`, the graphics card's name; `size`, the picture's.
    pub fn open(reports: &Arc<Reports>, who: Option<&str>, card: &str, size: [u32; 2]) -> Telemetry {
                let facts: serde_json::Map<String, Value> = reports.black.facts().into_iter().map(|(n, v)| (n.to_string(), v.into())).collect();
        let head = json!({ "at": crate::reports::now(), "t": seconds(reports.black.ran()), "who": who, "size": size, "facts": facts });
        let (lines, taken) = channel();
        let card = card.to_string();
        let name = crate::reports::stamp();
        let to = [RUNS, SENT].map(|f| reports.folder().join(f).join(format!("{name}.jsonl")));
        let hide = reports.hide().to_vec();
        let left = Arc::new(AtomicU64::new(u64::MAX));
        let kept = left.clone();
        let thread = std::thread::Builder::new().name("telemetry".into()).spawn(move || written(&to, head, (&card, &hide), &taken, &kept)).ok();
        let now = Instant::now();
        let began = now.checked_sub(reports.black.ran()).unwrap_or(now);
        Telemetry {
            lines: Some(lines),
            thread,
            began,
            name: name.trim_start_matches('0').to_string(),
            since: now,
            frames: 0,
            longest: 0.0,
            times: Times::default(),
            seen: [0; 8],
            card: Default::default(),
            cpu: Default::default(),
            read: 0,
            first: true,
            reports: reports.clone(),
            did: Default::default(),
            options: Default::default(),
            opening: None,
            opened: false,
            rides: 0,
            size: [size; 2],
            placed: None,
            left,
            ends: None,
        }
    }
    /// The card's memory left to the game, bytes, as it was some two seconds ago at most.
    pub fn left(&self) -> u64 {
        self.left.load(Relaxed)
    }
    fn tell(&self, mut line: Value) {
        line["t"] = seconds(self.began.elapsed()).into();
        if let Some(to) = &self.lines {
            let _ = to.send(line);
        }
    }
    /// A frame drawn, since the one before it. (It asks for no memory, but for the first.)
    pub fn frame(&mut self, took: Duration, seen: crate::in_step::Seen) {
        if std::mem::take(&mut self.first) {
            self.tell(json!({ "first": true }));
            self.since = Instant::now();
            return;
        }
        self.frames += 1;
        let took = took.as_secs_f64() * 1000.0;
        self.longest = self.longest.max(took);
        self.times.count(took);
        if let Some((many, refreshes)) = seen {
            self.seen[(refreshes.max(1) as usize).min(self.seen.len()) - 1] += many;
        }
    }
    /// A frame that took too long, and what ran in it.
    pub fn late(&self, took: u64, spans: &[Span]) {
        let mut of: Vec<&Span> = spans.iter().collect();
        of.sort_by_key(|s| std::cmp::Reverse(s.took));
        let of: Value = of.iter().take(MOST).map(|s| json!([s.name, thousandth(ms(s.took))])).collect();
        self.tell(json!({ "late": thousandth(ms(took)), "of": of }));
    }
    /// Where one is, as `--resume` keeps it, for `--from-run` to start there. A mark of the player's (F12), and the
    /// spot it was left at.
    pub fn here(&mut self, resume: &str, mark: Option<(u32, String)>) {
        self.placed = Some(Instant::now());
        match mark {
            Some((n, spot)) => self.tell(json!({ "here": resume, "mark": n, "spot": spot })),
            None => self.tell(json!({ "here": resume })),
        }
    }
    /// Whether that was told so long ago that a player's run tells it again.
    pub fn placed_long_ago(&self) -> bool {
        self.placed.is_none_or(|p| p.elapsed() >= PLACED)
    }
    /// Its name, as its file's, and when it began.
    pub fn run(&self) -> (String, Instant) {
        (self.name.clone(), self.began)
    }
    /// How large the window is, and what the world is drawn at: told where either is not what it was.
    pub fn sized(&mut self, window: [u32; 2], drawn: [u32; 2]) {
        if self.size != [window, drawn] {
            self.size = [window, drawn];
            self.tell(json!({ "size": window, "drawn at": drawn }));
        }
    }
    /// Something that happened (a lost card met).
    pub fn said(&self, what: &str) {
        self.tell(json!({ "said": what }));
    }
    /// What the computer is, and whether it is the first start of this version there: its shaders are then all to be made.
    pub fn computer(&self, is: &Value) {
        let (file, now) = (self.reports.folder().join("version.txt"), crate::built::version());
        let fresh = std::fs::read_to_string(&file).ok().as_deref() != Some(&now);
        if fresh {
            let _ = std::fs::write(&file, &now);
        }
        self.tell(json!({ "computer": is, "version": now, "fresh": fresh }));
    }
    /// What is set, as it is now: told where it is not what was.
    pub fn set(&mut self, now: &ui::settings::Settings, pads: (usize, impl FnOnce() -> Vec<String>)) {
        if let Some(line) = self.options.told(now, pads) {
            self.tell(line);
        }
    }
    /// How things stand in the world: what was done since, told; what was loaded, once it is. `loading`: a world is being opened, nothing of it seen yet.
    pub fn watched(&mut self, f: &crate::flown::Flown, loading: bool, now: impl FnOnce() -> did::Seen) {
        if loading {
            self.opening.get_or_insert_with(Instant::now);
            return;
        }
        let world = crate::resume::named(f.over.place().mapped.facts.which);
        let since = self.opening.take();
        if !std::mem::replace(&mut self.opened, true) {
            let steps: Vec<_> = f.load.parts().into_iter().map(|(name, from, to)| (name, thousandth(from), thousandth(to))).collect();
            let whole = steps.iter().map(|s| s.2).fold(0.0, f64::max);
            self.tell(json!({ "loaded": whole, "world": world, "steps": steps }));
        } else if let Some(since) = since {
            self.tell(json!({ "loaded": seconds(since.elapsed()), "world": world }));
        }
        if let Some([whole, made, all]) = f.trip.rode.filter(|_| f.trip.gone != self.rides) {
            let steps = [("its world made", 0.0, thousandth(made)), ("all it shows", thousandth(made), thousandth(made + all))];
            self.tell(json!({ "loaded": thousandth(whole), "world": world, "by": "the gate", "steps": steps }));
        }
        self.rides = f.trip.gone;
        let t = self.began.elapsed().as_secs_f64();
        for did in self.did.looked(now(), t) {
            self.tell(json!({ "did": did }));
        }
    }
    /// What the reports were told of since: a fault's whole text, a job that failed.
    pub fn faults(&self) {
        for fault in self.reports.faults() {
            self.tell(json!({ "fault": fault }));
        }
    }
    /// How it ends, the first said.
    pub fn ends(&mut self, how: &'static str) {
        self.ends.get_or_insert(how);
    }
    /// It stops on an error.
    pub fn stopped(&mut self, why: &str) {
        self.ends = Some(FAULT);
        self.said(&format!("it had to stop: {why}"));
    }
    /// Every so often, outside of what a frame is timed by: the card's last frame read, the processor's stretches since it was last told; a line once it
    /// is time.
    pub fn told(&mut self, card: Option<&[(&'static str, f64)]>, profiler: &Profiler, place: impl FnOnce() -> Place) {
        if let Some(passes) = card.filter(|p| !p.is_empty()) {
            self.card.0 += 1;
            for (name, ms) in passes {
                add(&mut self.card.1, name, *ms);
            }
        }
        let (now, spans) = (profiler.now(), profiler.since(self.read));
        for s in spans.iter().filter(|s| s.lane == Lane::Frame) {
            // (Its frames counted by what each has once: where more ran than the profiler keeps, the means are of those it kept.)
            self.cpu.0 += u32::from(s.name == "drawn");
            add(&mut self.cpu.1, s.name, ms(s.took));
        }
        self.read = now;
        let since = self.since.elapsed();
        if since < EACH || self.frames == 0 {
            return;
        }
        let frames = f64::from(self.cpu.0.max(1));
        let of = |by: &dyn Fn(&str) -> f64| thousandth(self.cpu.1.iter().map(|(n, ms, _)| by(n) * ms).sum::<f64>().max(0.0) / frames);
        let Place { world, high, foot, land } = place();
        let (times, seen) = (self.times.told(), std::mem::take(&mut self.seen));
        self.tell(json!({
            "for": seconds(since), "frames": self.frames, "longest": thousandth(self.longest), "times": times, "seen": seen,
            "world": world, "high": thousandth(high), "foot": foot, "land": land,
            "card": means(&self.card.1, f64::from(self.card.0)),
            "work": of(&|n| works(n) as f64), "wait": of(&|n| f64::from(u8::from(waits(n)))),
            "cpu": spreads(&self.cpu.1, frames),
        }));
        (self.since, self.frames, self.longest) = (Instant::now(), 0, 0.0);
        self.card.0 = 0;
        self.card.1.clear();
        self.cpu.0 = 0;
        self.cpu.1.clear();
    }
}
/// It ends: how, said (`end` false: on a fault), and the file waited for.
impl Telemetry {
    pub fn closes(&mut self) {
        self.faults();
        let how = if std::thread::panicking() { Some(FAULT) } else { self.ends };
        self.tell(json!({ "end": how != Some(FAULT), "how": how }));
        self.lines = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
impl Drop for Telemetry {
    fn drop(&mut self) {
        if self.lines.is_some() {
            self.closes();
        }
    }
}

fn ms(ns: u64) -> f64 {
    ns as f64 / 1e6
}
fn seconds(d: Duration) -> f64 {
    thousandth(d.as_secs_f64())
}

/// The names of ours a line is full of: nothing in them is to be hidden, and a player's name may be one of their words.
const OURS: [&str; 4] = ["card", "cpu", "of", "steps"];
/// What is nobody's business taken out of a line.
fn hidden(line: &mut Value, hide: &[String]) {
    match line {
        Value::String(s) => *s = base::report::hidden(s, hide),
        Value::Array(list) => list.iter_mut().for_each(|v| hidden(v, hide)),
        Value::Object(all) => all.iter_mut().filter(|(key, v)| !(OURS.contains(&key.as_str()) && v.is_array())).for_each(|(_, v)| hidden(v, hide)),
        _ => {}
    }
}

/// The lines as they come, nobody's name in them, each with the memory held as it is written, in both files; no file, none.
fn written(to: &[PathBuf; 2], mut head: Value, (card, hide): (&str, &[String]), lines: &Receiver<Value>, left: &AtomicU64) {
    let made = |to: &PathBuf| {
        let folder = to.parent()?;
        let _ = std::fs::create_dir_all(folder);
        fewer(folder);
        std::fs::File::create(to).ok()
    };
    let [Some(mut file), Some(mut less)] = [made(&to[0]), made(&to[1])] else { return };
    hidden(&mut head, hide);
    let _ = writeln!(file, "{head}").and_then(|()| writeln!(less, "{head}"));
    let mut sent = sent::Sent::default();
    let mut memory = crate::memory::Memory::default();
    for mut line in lines {
        if line.get("frames").is_some() {
            let held = memory.held(card);
            line["ram"] = json!(held.ram);
            line["vram"] = json!(held.vram);
            if let (Some([of, _]), Some(budget)) = (held.vram, held.budget) {
                left.store(budget.saturating_sub(of), Relaxed);
            }
        }
        hidden(&mut line, hide);
        let _ = file.write_all(format!("{line}\n").as_bytes());
        for line in sent.line(&line) {
            let _ = less.write_all(format!("{line}\n").as_bytes());
        }
    }
}
/// The oldest go, but for the last ones and the one to come.
fn fewer(folder: &Path) {
    let mut all: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jsonl")).collect();
    all.sort();
    for old in &all[..all.len().saturating_sub(KEPT - 1)] {
        let _ = std::fs::remove_file(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::told::Told;

    #[test]
    fn nobody_s_name_is_in_a_run_s_files() -> Result<(), Box<dyn std::error::Error>> {
        let folder = std::env::temp_dir().join(format!("desk-unnamed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        // (Her name, her computer's, two letters of a second user's, the folder she put the game in.)
        let names = ["C:\\Users\\Mirabelle", "Mirabelle", "ATTIC-PC", "Jo", "D:\\Mine\\Games"].map(String::from);
        let reports = Reports::hiding(&folder, names.to_vec());
        reports.black.fact("world", "3000");
        reports.black.fact("settings", "read from c:\\users\\mirabelle\\x");
        let mut t = Telemetry::open(&reports, None, "a card", [320, 180]);
        t.frame(Duration::ZERO, None);
        t.said("D:\\Mine\\Games\\sounds is not there, said jo on Attic-PC");
        // What she has set, and a stick bound that Windows calls after her: which keys are changed, never to what.
        let mut settings = ui::settings::Settings::default();
        settings.controls.foot[6] = "KeyQ".into();
        settings.controls.buttons[0] = vec!["pad 3 Mirabelle's stick".into()];
        t.set(&settings, (1, || vec!["VPC Throttle".into()]));
        // What she did: a place marked, whose name is nowhere.
        t.did.looked(did::Seen::default(), 0.0);
        let marked = did::Seen { marks: Some(1), ..Default::default() };
        for did in [t.did.looked(did::Seen { marks: Some(0), ..Default::default() }, 1.0), t.did.looked(marked, 2.0)].concat() {
            t.tell(json!({ "did": did }));
        }
        reports.write("a fault of Mirabelle's in C:\\Users\\Mirabelle\\game");
        drop(t);
        let all = [runs(&folder, RUNS), runs(&folder, SENT)].concat();
        assert_eq!(all.len(), 2);
        for file in all {
            let text = std::fs::read_to_string(&file)?;
            let low = text.to_lowercase();
            for name in ["mirabelle", "attic", "keyq", "games", "\"jo", " jo "] {
                assert!(!low.contains(name), "{name} in {}: {text}", file.display());
            }
            for told in ["\"fault\":\"Stargate Galaxy", "a place marked", "VPC Throttle", "Jump", "\"end\":true"] {
                assert!(text.contains(told), "{told} not in {}: {text}", file.display());
            }
        }
        std::fs::remove_dir_all(&folder)?;
        Ok(())
    }

    fn runs(folder: &Path, which: &str) -> Vec<PathBuf> {
        let mut all: Vec<PathBuf> = std::fs::read_dir(folder.join(which)).into_iter().flatten().flatten().map(|e| e.path()).collect();
        all.sort();
        all
    }

    #[test]
    fn a_run_leaves_what_its_frames_took() -> Result<(), Box<dyn std::error::Error>> {
        let folder = std::env::temp_dir().join(format!("desk-telemetry-{}", std::process::id()));
        for which in [RUNS, SENT] {
            std::fs::create_dir_all(folder.join(which))?;
            for k in 0..30 {
                std::fs::write(folder.join(which).join(format!("{k:014}.jsonl")), "old")?;
            }
        }
        let reports = Reports::start(&folder, &Told::default());
        reports.black.fact("world", "3000");
        let profiler = Profiler::new(64);
        let mut t = Telemetry::open(&reports, Some("a trial"), "a card", [320, 180]);
        t.frame(Duration::ZERO, None);
        let read = profiler.now();
        for took in [16, 40, 40, 140, 9000] {
            let from = profiler.now();
            profiler.note(&"drawn", Lane::Frame, from, 4_000_000);
            profiler.note(&"shown", Lane::Frame, from, 1_000_000);
            t.frame(Duration::from_millis(took), Some((1, if took > 100 { 90 } else { 2 })));
        }
        t.sized([320, 180], [320, 180]);
        t.late(120_000_000, &profiler.since(0));
        t.since = Instant::now().checked_sub(EACH).ok_or("too soon after the computer's start")?;
        t.read = read;
        t.told(Some(&[("sky", 0.5), ("the land", 2.0)]), &profiler, || Place { world: "3000".into(), high: 1.7, foot: true, land: json!([["pieces", 2.0, 16.0]]) });
        t.sized([640, 360], [320, 180]);
        drop(t);
        let all = [RUNS, SENT].map(|which| runs(&folder, which));
        assert_eq!(all.each_ref().map(Vec::len), [KEPT, KEPT]);
        let [text, less] = all.map(|all| all.last().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default());
        std::fs::remove_dir_all(&folder)?;
        let lines: Vec<Value> = text.lines().map(serde_json::from_str).collect::<Result<_, _>>()?;
        assert_eq!((&lines[0]["facts"]["world"], &lines[0]["who"], &lines[0]["size"]), (&json!("3000"), &json!("a trial"), &json!([320, 180])));
        assert_eq!((&lines[1]["first"], &lines[2]["late"], &lines[2]["of"][0]), (&json!(true), &json!(120.0), &json!(["drawn", 4.0])));
        let l = &lines[3];
        assert_eq!(l["land"], json!([["pieces", 2.0, 16.0]]));
        assert_eq!((&l["frames"], &l["longest"], &l["foot"], &l["card"]), (&json!(5), &json!(9000.0), &json!(true), &json!([["sky", 0.5], ["the land", 2.0]])));
        assert_eq!(l["times"], json!([[16.0, 1], [40.0, 2], [140.0, 1], [2000.0, 1]]), "how many frames took how long");
        assert_eq!(l["seen"], json!([0, 3, 0, 0, 0, 0, 0, 2]), "for how many refreshes each was seen");
        assert_eq!((&l["work"], &l["wait"], &l["cpu"][0]), (&json!(3.0), &json!(1.0), &json!(["drawn", 4.0, 0.0])));
        assert_eq!((&lines[4]["size"], &lines[4]["drawn at"]), (&json!([640, 360]), &json!([320, 180])), "told as it changes alone");
        assert_eq!(lines[5]["end"], json!(true));
        let less: Vec<Value> = less.lines().map(serde_json::from_str).collect::<Result<_, _>>()?;
        let l = &less[3];
        assert_eq!((&less[0], l["frames"].as_u64(), &l["card"], &less[5]["end"]), (&lines[0], Some(5), &json!([["sky", 0.5], ["the land", 2.0]]), &json!(true)));
        Ok(())
    }
}
