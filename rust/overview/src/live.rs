//! The computer as it runs: how busy its processor and its graphics card are, what of their memory is taken, its disks, and what takes the most.
//! A thread of its own takes a sample a second while the page that shows it is looked at, one every other second with another page on the screen,
//! so that its last two minutes are there when it is opened, and none at all with the window unseen.
use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use sysinfo::{DiskRefreshKind, DiskUsage, Disks, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::clock::now;
use crate::read::far::{self, Dials};
use crate::read::heat::{Heat, Told};
use crate::read::machine;

/// How long a sample is kept: what the page shows, ms.
pub const SHOWN: i64 = 120_000;
/// How many of those that take the most are told.
const MOST: usize = 9;
const GB: f32 = (1u64 << 30) as f32;
/// A sample over less than this says nothing, ms: Windows counts the processor's time by steps of a sixty-fourth of a second.
const LEAST: i64 = 400;

/// How closely it is looked at: its last minutes kept for when they are shown, or shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watch {
    Kept,
    /// Its dials alone, without the programs: they cost the most to look at.
    Dials,
    Shown,
}
/// One sample: each a part of the whole, from 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Point {
    pub at: i64,
    pub processor: f32,
    /// Each of its threads, in Windows' order; none, where Windows does not count them apart.
    pub threads: Vec<f32>,
    pub memory: f32,
    pub card: f32,
    pub card_memory: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub name: String,
    /// GB, taken and in all; its heat, its watts.
    pub memory: [f32; 2],
    pub heat: u32,
    pub watts: u32,
}
/// A program, all its processes together: its part of the processor, its memory in GB.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taker {
    pub name: String,
    pub many: usize,
    pub processor: f32,
    pub memory: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    pub points: Vec<Point>,
    pub memory: [f32; 2],
    pub card: Option<Card>,
    /// None where Core Temp does not run.
    pub heat: Option<Heat>,
    /// MB a second, read and written, by the disks' own count: what the programs ask for is mostly in memory already, or no file at all.
    pub disks: [f32; 2],
    pub takers: Vec<Taker>,
    /// The laptop's own, as it sent them last.
    pub far: Option<Dials>,
}

/// A program's name in plain words, by its file's.
fn plain(file: &str) -> String {
    const KNOWN: [(&str, &str); 14] = [
        ("rustc", "The Rust compiler"),
        ("cargo", "The Rust compiler"),
        ("rust-lld", "The Rust compiler"),
        ("link", "The Rust compiler"),
        ("sccache", "The Rust compiler"),
        ("desk", "The game"),
        ("ascended", "The Ascended Editor"),
        ("stargate galaxy overview", "This overview"),
        ("overview", "This overview"),
        ("claude", "Claude"),
        ("node", "Node"),
        ("dwm", "Windows' screen"),
        ("msedge", "Edge"),
        ("ffmpeg", "ffmpeg"),
    ];
    let low = file.to_lowercase();
    let bare = low.strip_suffix(".exe").unwrap_or(&low);
    let same = |n: &str| bare == n || bare.strip_prefix(n).is_some_and(|rest| rest.starts_with('-') && n != "rust-lld");
    KNOWN.iter().find(|(n, _)| same(n)).map_or_else(|| file.strip_suffix(".exe").unwrap_or(file).to_string(), |(_, words)| (*words).to_string())
}

/// The programs that take the most, from every process: its file's name, how much of one core it takes (100 a whole one), its memory in bytes.
pub fn takers<'a>(all: impl Iterator<Item = (&'a str, f32, u64)>, cores: usize) -> Vec<Taker> {
    let mut by: HashMap<String, Taker> = HashMap::new();
    for (file, processor, memory) in all {
        let name = plain(file);
        let t = by.entry(name.clone()).or_insert_with(|| Taker { name, ..Taker::default() });
        t.many += 1;
        t.processor += processor / 100.0 / cores.max(1) as f32;
        t.memory += memory as f32 / GB;
    }
    let mut out: Vec<Taker> = by.into_values().collect();
    // (By the processor as it is said, by the part in a hundred, then by memory.)
    let busy = |t: &Taker| (t.processor * 100.0).round() as i32;
    out.sort_by(|a, b| busy(b).cmp(&busy(a)).then(b.memory.total_cmp(&a.memory)).then_with(|| a.name.cmp(&b.name)));
    out.truncate(MOST);
    out
}

/// The part of the processor taken between two looks, each the time its `threads` were idle and in all; none, they are too near.
pub fn busy(before: [u64; 2], now: [u64; 2], threads: usize) -> Option<f32> {
    let [idle, all] = [now[0].saturating_sub(before[0]), now[1].saturating_sub(before[1])];
    // (In tenths of a microsecond. The two are not counted at one instant: the idle time may be ahead by a step.)
    (all >= LEAST as u64 * 9_000 * threads.max(1) as u64).then(|| (1.0 - idle as f32 / all as f32).clamp(0.0, 1.0))
}

/// What each program did of the processor since the last look, 100 a whole thread, by its number and its time spent in all, ms; `spent`, those of the last
/// look, becomes this one's. (sysinfo's own begins with its mean since the computer started: a compiler that lives two seconds was told at nothing.)
pub fn shares(spent: &mut HashMap<u32, u64>, all: &[(u32, u64)], took: i64) -> Vec<f32> {
    // (A number given again counts anew.)
    let since = |(id, ms): &(u32, u64)| spent.get(id).filter(|was| *was <= ms).map_or(*ms, |was| ms - was);
    let out = all.iter().map(|p| 100.0 * since(p) as f32 / took.max(1) as f32).collect();
    *spent = all.iter().copied().collect();
    out
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

struct Looked {
    /// None till the programs are asked for, or where Windows won't tell.
    system: Option<System>,
    /// The processor's threads one by one, by Windows' own counters.
    threads: Option<System>,
    /// None with no NVIDIA card, or its driver away: nothing is told of the card then.
    card: Option<Nvml>,
    heat: Told,
    /// What the processor had done at the last look: its time idle, and in all.
    done: [u64; 2],
    /// When it was looked at last, and the programs with the disks, 0 for not yet.
    last: i64,
    then: i64,
    disks: Option<Disks>,
    /// What each program had used of the processor then, by its number, ms.
    spent: HashMap<u32, u64>,
}
impl Looked {
    fn new() -> Looked {
        // (The first look at the threads tells nothing: what the next ones count from.)
        let mut threads = System::new().ok();
        threads.iter_mut().for_each(System::refresh_cpu_usage);
        let card = Nvml::init().ok();
        Looked { system: None, threads, card, heat: Told::default(), done: machine::processor().unwrap_or_default(), last: now(), then: 0, disks: None, spent: HashMap::new() }
    }

    fn sample(&mut self, live: &mut Live, programs: bool) {
        let at = now();
        // (Asked for again at once, a page opened or the window seen again: over so short a while the processor is at nothing or at its full.)
        if at - self.last >= LEAST {
            self.last = at;
            self.dials(live, at);
        } else if self.then > 0 {
            return;
        }
        if programs {
            self.programs(live, at);
        } else {
            (self.system, self.disks, self.then) = (None, None, 0);
        }
    }

    fn dials(&mut self, live: &mut Live, at: i64) {
        let Some(done) = machine::processor() else { return };
        let Some(processor) = busy(self.done, done, threads()) else { return };
        self.done = done;
        let memory = machine::memory().map(|b| b as f32 / GB);
        let each = self.threads.as_mut().map(|s| {
            s.refresh_cpu_usage();
            s.cpus().iter().map(|c| (c.usage() / 100.0).clamp(0.0, 1.0)).collect()
        });
        let mut p = Point { at, processor, threads: each.unwrap_or_default(), memory: memory[0] / memory[1].max(1.0), ..Point::default() };
        live.memory = memory;
        live.heat = self.heat.look(at);
        let card = self.card.as_ref().and_then(|c| c.device_by_index(0).ok());
        let card = card.and_then(|d| {
            let (load, memory) = (d.utilization_rates().ok()?.gpu, d.memory_info().ok()?);
            (p.card, p.card_memory) = (load as f32 / 100.0, memory.used as f32 / memory.total.max(1) as f32);
            Some(Card {
                name: d.name().unwrap_or_default(),
                memory: [memory.used as f32 / GB, memory.total as f32 / GB],
                heat: d.temperature(TemperatureSensor::Gpu).unwrap_or(0),
                watts: d.power_usage().unwrap_or(0) / 1000,
            })
        });
        // (One look its driver did not answer: as it was, or its dials go and come back, and what is under them moves.)
        if card.is_some() {
            live.card = card;
        } else if let (Some(_), Some(was)) = (&live.card, live.points.last()) {
            (p.card, p.card_memory) = (was.card, was.card_memory);
        }
        live.points.retain(|p| at - p.at <= SHOWN + 2000);
        live.points.push(p);
    }

    fn programs(&mut self, live: &mut Live, at: i64) {
        if self.system.is_none() {
            self.system = System::new().ok();
        }
        let Some(system) = &mut self.system else { return };
        let what = ProcessRefreshKind::nothing().with_cpu().with_memory();
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, what);
        let traffic = DiskRefreshKind::nothing().with_io_usage();
        match &mut self.disks {
            Some(disks) => disks.iter_mut().for_each(|d| _ = d.refresh_specifics(traffic)),
            None => self.disks = Disks::new_with_refreshed_list_specifics(traffic).ok(),
        }
        // (Its first look has nothing to count from.)
        let first = self.then == 0;
        let took = at - self.then;
        self.then = at;
        let programs: Vec<_> = system.processes().iter().filter(|(id, _)| id.as_u32() != 0).collect();
        let time: Vec<_> = programs.iter().map(|(id, p)| (id.as_u32(), p.accumulated_cpu_time())).collect();
        let busy = shares(&mut self.spent, &time, took);
        if first {
            return;
        }
        // (Of its memory, what is its own alone, at most what it asked for: what the processes of one program share would be told once for each.)
        let own = |p: &sysinfo::Process| p.memory().min(p.virtual_memory());
        let all: Vec<_> = programs.iter().zip(busy).map(|((_, p), busy)| (p.name().to_string_lossy(), busy, own(p))).collect();
        live.takers = takers(all.iter().map(|(name, processor, memory)| (&**name, *processor, *memory)), threads());
        let sum = |of: fn(&DiskUsage) -> u64| self.disks.iter().flat_map(|d| d.iter()).map(|d| of(&d.usage())).sum::<u64>() as f32 / 1e3 / took.max(100) as f32;
        live.disks = [sum(|d| d.read_bytes), sum(|d| d.written_bytes)];
    }
}

/// Samples until nobody asks any more; each sent only while it is shown. With the window unseen, none is taken: but on the laptop, `small`, whose desktop is told its dials whatever
/// stands over its window. `dir`, the folder of the turns.
pub fn run(asked: &Receiver<Watch>, dir: &Path, small: bool, mut send: impl FnMut(Live)) {
    let (mut watch, mut seen) = (Watch::Kept, true);
    let mut looked: Option<Looked> = None;
    let mut live = Live::default();
    loop {
        let wait = match watch {
            _ if !seen && !small => 4000,
            _ if !seen => 2000,
            Watch::Kept => 2000,
            Watch::Dials | Watch::Shown => 1000,
        };
        match asked.recv_timeout(Duration::from_millis(wait)) {
            Ok(w) => watch = w,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        seen = machine::seen();
        if !seen && small {
            looked.get_or_insert_with(Looked::new).sample(&mut live, false);
            far::tell(dir, &live);
            continue;
        }
        if !seen {
            // (What is held of the card's driver and of every program is let go.)
            looked = None;
            continue;
        }
        looked.get_or_insert_with(Looked::new).sample(&mut live, watch == Watch::Shown);
        if small {
            far::tell(dir, &live);
        }
        if watch != Watch::Kept {
            live.far = far::look(dir, now());
            send(live.clone());
        }
    }
}

/// So many samples, a second apart: for a picture.
pub fn a_while(samples: usize) -> Live {
    let (mut looked, mut live) = (Looked::new(), Live::default());
    for _ in 0..samples {
        std::thread::sleep(Duration::from_secs(1));
        looked.sample(&mut live, true);
    }
    live
}
