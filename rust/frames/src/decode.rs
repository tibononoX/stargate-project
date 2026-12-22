//! The pictures of frames, by ffmpeg: a few of its processes at once (the owner, 2026-12-22: "drastically improve how fast frames are
//! displayed and keep them generating the background (not just the ones in view)"). What is asked comes first: the tiles in view, spread
//! over the processes (`spacing::spread`), those near them, the large view's; each run of frames near each other seeking to its first and
//! reading on, each picture sent back as it comes, at the size asked. The tiles are kept on disk (`store`), read back from there when asked
//! again. While nothing is asked, every other tile of the video (`plan`), the nearest after those in view first, then before; a process
//! making those stops at its next frame for what is asked when none is free. Tiles are decoded without H.264's deblocking
//! (`-skip_loop_filter all`: some 30 % faster, not seen at a tile's size); the large view's frames with it, as are those saved. ffmpeg
//! decodes what the browser can't (HEVC, MPEG-2, AVI): every file it reads. While frames are kept or saved, the background is held
//! (`hold`): they go first (the owner, 2026-12-22: "that workload should take priority to finish the tagging and saving as soon as
//! possible"). Dropped, it waits for nothing: its threads end on their own, each at its next frame, and its tiles on disk are removed in a
//! thread.
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use crate::probe::{Tools, Video};
use crate::store::{self, Store};
use crate::{Msg, Sent};

/// How many of ffmpeg's processes decode at once.
pub const WORKERS: usize = 4;
/// Two frames this close come from one process (less than a key frame's usual distance: reading on is cheaper than seeking back).
pub const NEAR: u64 = 96;
/// The most frames one process is given for what is asked.
pub const MOST: usize = 24;
/// The most tiles one process makes in the background in one pass, and the most frames it reads for them: long enough that a seek is
/// a small part of it, short enough that the processes share the tiles.
pub const BACK: usize = 240;
pub const BACK_SPAN: u64 = 480;
/// The most frames of a run not evenly spaced (each shot's): ffmpeg's expressions take no more than some hundred terms.
pub const TERMS: usize = 64;
/// The background's progress is told every so many tiles.
const TOLD: usize = 16;

/// A frame's picture, RGBA.
pub struct Picture {
    pub frame: u64,
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
    /// For the large view (another size than the tiles').
    pub view: bool,
}

/// Frames to decode together, in order, at one size.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub frames: Vec<u64>,
    pub size: [u32; 2],
    pub view: bool,
}

/// Every tile of the video, made in the background.
struct Plan {
    frames: Arc<Vec<u64>>,
    size: [u32; 2],
    /// The frame of the first tile in view: those after it first.
    focus: u64,
}

#[derive(Default)]
struct Queue {
    runs: Vec<Run>,
    /// What is wanted now, of the tiles and of the view: a process stops once none of what it has left is.
    wanted: HashSet<(u64, bool)>,
    busy: HashSet<(u64, bool)>,
    plan: Option<Plan>,
    /// Tiles ffmpeg didn't give (past the video's end): not asked of it again in the background.
    failed: HashSet<u64>,
    /// Processes waiting for work.
    idle: usize,
    /// Processes making tiles in the background to stop for what is asked: as many as runs asked wait beyond those idle.
    stops: usize,
    /// No tile made in the background: frames are kept or saved meanwhile.
    held: bool,
    closed: bool,
}

type Shared = Arc<(Mutex<Queue>, Condvar)>;

fn queue(shared: &Shared) -> MutexGuard<'_, Queue> {
    shared.0.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Decoder {
    shared: Shared,
    store: Store,
}

impl Decoder {
    /// Its tiles kept in the system's temporary folder (`store::folder`).
    pub fn new(tools: &Tools, video: &Video, sent: &Sent, id: u32) -> Decoder {
        Decoder::kept_in(tools, video, sent, id, &store::folder())
    }

    /// Its tiles kept under `under`.
    pub fn kept_in(tools: &Tools, video: &Video, sent: &Sent, id: u32, under: &Path) -> Decoder {
        let shared: Shared = Arc::new((Mutex::new(Queue::default()), Condvar::new()));
        let store = Store::new(under, id);
        // (Threads of their own, not the jobs' pool: each waits on a process the whole time.)
        for _ in 0..WORKERS {
            let (shared, tools, video, sent, store) = (shared.clone(), tools.clone(), video.clone(), sent.clone(), store.clone());
            std::thread::spawn(move || work(&shared, &tools, &video, &sent, id, &store));
        }
        Decoder { shared, store }
    }

    /// What to decode, the most wanted first: in place of what was asked before and not yet begun.
    pub fn want(&self, runs: Vec<Run>) {
        let mut q = queue(&self.shared);
        q.wanted = runs.iter().flat_map(|r| r.frames.iter().map(move |f| (*f, r.view))).collect();
        // (Background processes stop for the runs waiting that no process has yet, beyond those idle.)
        let waiting = runs.iter().filter(|r| r.frames.iter().any(|f| !q.busy.contains(&(*f, r.view)))).count();
        q.runs = runs;
        q.stops = waiting.saturating_sub(q.idle);
        drop(q);
        self.shared.1.notify_all();
    }

    /// Every tile of the video, at their size: made in the background, the nearest after those in view first.
    pub fn plan(&self, frames: Arc<Vec<u64>>, size: [u32; 2]) {
        let mut q = queue(&self.shared);
        let focus = q.plan.as_ref().map_or(0, |p| p.focus);
        q.plan = Some(Plan { frames, size, focus });
        drop(q);
        self.shared.1.notify_all();
    }

    /// The background held, those making it stopping at their next frame (frames kept or saved go first), or let go on.
    pub fn hold(&self, on: bool) {
        let mut q = queue(&self.shared);
        if q.held != on {
            q.held = on;
            drop(q);
            self.shared.1.notify_all();
        }
    }

    /// The frame of the first tile in view.
    pub fn focus(&self, frame: u64) {
        self.store.focus(frame);
        if let Some(p) = &mut queue(&self.shared).plan {
            p.focus = frame;
        }
    }

    /// Its tiles kept on disk.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Shut: nothing more decoded, its tiles on disk removed now (waited for).
    pub fn close(&self) {
        self.shut();
        self.store.close();
    }

    fn shut(&self) {
        let mut q = queue(&self.shared);
        // (Nothing wanted: a process running stops at its next frame, and its thread ends; none is waited for.)
        (q.closed, q.runs, q.wanted, q.plan) = (true, Vec::new(), HashSet::new(), None);
        drop(q);
        self.shared.1.notify_all();
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        self.shut();
        self.store.close_later();
    }
}

/// The first run asked whose frames no other process has.
fn asked(q: &mut Queue) -> Option<Run> {
    while !q.runs.is_empty() {
        let mut run = q.runs.remove(0);
        let busy = &q.busy;
        run.frames.retain(|f| !busy.contains(&(*f, run.view)));
        if !run.frames.is_empty() {
            for f in &run.frames {
                q.busy.insert((*f, run.view));
            }
            return Some(run);
        }
    }
    None
}

/// The next tiles to make in the background: the first not made after the focus, and those after it near enough; else the last before it,
/// and those before it. None once all are made, or the disk holds no more.
fn background(q: &mut Queue, store: &Store) -> Option<Run> {
    let p = q.plan.as_ref()?;
    if q.held || store.full() {
        return None;
    }
    // (Never one asked: what is asked goes first, to processes of its own.)
    let free = |f: u64| !q.busy.contains(&(f, false)) && !q.wanted.contains(&(f, false)) && !q.failed.contains(&f) && !store.has(f, p.size);
    let reach = |frames: &Vec<u64>, f: u64| {
        frames.last().is_none_or(|l| l.abs_diff(f) <= NEAR)
            && frames.first().is_none_or(|s| s.abs_diff(f) <= BACK_SPAN)
            && (frames.len() < TERMS || step_of(frames).is_some_and(|d| frames.last().is_some_and(|l| l.abs_diff(f) == d)))
    };
    let at = p.frames.partition_point(|f| *f < p.focus);
    let mut frames: Vec<u64> = Vec::new();
    if let Some(i) = (at..p.frames.len()).find(|&i| free(p.frames[i])) {
        for &f in &p.frames[i..] {
            if frames.len() >= BACK || !reach(&frames, f) {
                break;
            }
            if free(f) {
                frames.push(f);
            }
        }
    } else if let Some(i) = (0..at).rev().find(|&i| free(p.frames[i])) {
        for &f in p.frames[..=i].iter().rev() {
            if frames.len() >= BACK || !reach(&frames, f) {
                break;
            }
            if free(f) {
                frames.push(f);
            }
        }
        frames.reverse();
    }
    if frames.is_empty() {
        return None;
    }
    let size = p.size;
    for f in &frames {
        q.busy.insert((*f, false));
    }
    Some(Run { frames, size, view: false })
}

fn work(shared: &Shared, tools: &Tools, video: &Video, sent: &Sent, id: u32, store: &Store) {
    loop {
        let (run, back) = {
            let mut q = queue(shared);
            loop {
                if q.closed {
                    return;
                }
                if let Some(run) = asked(&mut q) {
                    break (run, false);
                }
                if let Some(run) = background(&mut q, store) {
                    break (run, true);
                }
                q.idle += 1;
                q = shared.1.wait(q).unwrap_or_else(PoisonError::into_inner);
                q.idle -= 1;
            }
        };
        // (Tiles asked that are on disk are read from there, not decoded.)
        let mut todo = Vec::new();
        for &f in &run.frames {
            match (!run.view && !back).then(|| store.get(f, run.size)).flatten() {
                Some(rgba) => sent(Msg::Picture(id, Picture { frame: f, size: run.size, rgba, view: false })),
                None => todo.push(f),
            }
        }
        let made = std::cell::Cell::new(0usize);
        let picture = |p: Picture| {
            let kept = (!p.view).then(|| (p.frame, p.size, store::rgb_of(&p.rgba)));
            // (Shown first, then kept; one the background made that is asked meanwhile is sent too.)
            if !back || queue(shared).wanted.contains(&(p.frame, p.view)) {
                sent(Msg::Picture(id, p));
            }
            if let Some((frame, size, rgb)) = kept {
                store.keep(frame, size, &rgb);
            }
            made.set(made.get() + 1);
            if back && made.get().is_multiple_of(TOLD) {
                sent(Msg::Made(id));
            }
        };
        let go_on = |left: &[u64]| {
            let mut q = queue(shared);
            if q.closed {
                false
            } else if back {
                // (A process stops for what is asked when none is free: one for each run waiting; all of them while frames are kept.)
                let stop = q.held || q.stops > 0;
                q.stops = q.stops.saturating_sub(usize::from(!q.held));
                !stop
            } else {
                left.iter().any(|f| q.wanted.contains(&(*f, run.view)))
            }
        };
        let missed = if todo.is_empty() { Vec::new() } else { decode(tools, video, &Run { frames: todo, ..run.clone() }, &picture, &go_on) };
        let mut q = queue(shared);
        for f in &run.frames {
            q.busy.remove(&(*f, run.view));
        }
        if !run.view {
            q.failed.extend(missed.iter().copied());
        }
        drop(q);
        if back {
            sent(Msg::Made(id));
        } else if !missed.is_empty() {
            sent(Msg::Missing(id, missed, run.view));
        }
    }
}

/// The distance between the frames of a run, if they are evenly spaced (or one).
pub fn step_of(frames: &[u64]) -> Option<u64> {
    let d = match frames {
        [a, b, ..] => b.abs_diff(*a),
        _ => return Some(1),
    };
    frames.windows(2).all(|w| w[1].abs_diff(w[0]) == d).then_some(d)
}

/// ffmpeg's arguments for a run: seek to just before its first frame, keep those of the run (counted from it: each one if they follow
/// each other, every d-th if evenly spaced, else each by its number), bring them to the size; a tile's without the deblocking.
pub fn arguments(video: &Video, run: &Run) -> Vec<String> {
    let first = run.frames.first().copied().unwrap_or(0);
    let at = video.offset + video.rate.seek_to(first);
    let [w, h] = run.size;
    let scale = format!("scale={w}:{h}:flags=bilinear");
    let filter = match step_of(&run.frames) {
        Some(1) => scale,
        Some(d) => format!("select='not(mod(n,{d}))',{scale}"),
        None => format!("select='{}',{scale}", run.frames.iter().map(|f| format!("eq(n,{})", f - first)).collect::<Vec<_>>().join("+")),
    };
    let mut a: Vec<String> = ["-v", "error", "-nostdin"].map(String::from).to_vec();
    if !run.view {
        a.extend(["-skip_loop_filter", "all"].map(String::from));
    }
    a.push("-ss".into());
    a.push(format!("{at:.6}"));
    a.extend(["-i".to_string(), video.path.to_string_lossy().into_owned()]);
    a.extend(["-map", "0:v:0", "-an", "-sn", "-dn", "-threads", "4", "-vf"].map(String::from));
    a.push(filter);
    a.extend(["-fps_mode", "passthrough", "-frames:v"].map(String::from));
    a.push(run.frames.len().to_string());
    a.extend(["-f", "rawvideo", "-pix_fmt", "rgba", "-"].map(String::from));
    a
}

/// Decodes a run, sends each picture while `go_on` says so of the frames left; gives the frames that never came (the video ended, or
/// ffmpeg failed), not those it stopped before.
fn decode(tools: &Tools, video: &Video, run: &Run, sent: &dyn Fn(Picture), go_on: &dyn Fn(&[u64]) -> bool) -> Vec<u64> {
    let Ok(mut child) = tools.command("ffmpeg").args(arguments(video, run)).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else {
        return run.frames.clone();
    };
    let Some(mut out) = child.stdout.take() else { return run.frames.clone() };
    let [w, h] = run.size;
    let mut missed = Vec::new();
    for (i, &frame) in run.frames.iter().enumerate() {
        if !go_on(&run.frames[i..]) {
            break;
        }
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        if out.read_exact(&mut rgba).is_err() {
            missed = run.frames[i..].to_vec();
            break;
        }
        sent(Picture { frame, size: run.size, rgba, view: run.view });
    }
    child.kill().ok();
    child.wait().ok();
    missed
}
