//! The pictures of frames, by ffmpeg: a few of its processes at once, each given a run of frames near each other (`spacing::runs`), seeking
//! to the first and reading on to the last, each picture sent back as it comes, brought to the size asked. What is no longer wanted when a
//! process reaches it ends that process. ffmpeg decodes what the browser can't (HEVC, MPEG-2, AVI): every file it reads.
use std::collections::HashSet;
use std::io::Read;
use std::process::Stdio;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;

use crate::probe::{Tools, Video};
use crate::{Msg, Sent};

/// How many of ffmpeg's processes decode at once.
pub const WORKERS: usize = 4;
/// Two frames this close come from one process (less than a key frame's usual distance: reading on is cheaper than seeking back).
pub const NEAR: u64 = 96;
/// The most frames one process is given.
pub const MOST: usize = 24;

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

#[derive(Default)]
struct Queue {
    runs: Vec<Run>,
    /// What is wanted now, of the tiles and of the view: a process stops once none of what it has left is.
    wanted: HashSet<(u64, bool)>,
    busy: HashSet<(u64, bool)>,
    closed: bool,
}

type Shared = Arc<(Mutex<Queue>, Condvar)>;

pub struct Decoder {
    shared: Shared,
    threads: Vec<JoinHandle<()>>,
}

impl Decoder {
    pub fn new(tools: &Tools, video: &Video, sent: &Sent, id: u32) -> Decoder {
        let shared: Shared = Arc::new((Mutex::new(Queue::default()), Condvar::new()));
        // (Threads of their own, not the jobs' pool: each waits on a process the whole time.)
        let threads = (0..WORKERS)
            .map(|_| {
                let (shared, tools, video, sent) = (shared.clone(), tools.clone(), video.clone(), sent.clone());
                std::thread::spawn(move || work(&shared, &tools, &video, &sent, id))
            })
            .collect();
        Decoder { shared, threads }
    }

    /// What to decode, the most wanted first: in place of what was asked before and not yet begun.
    pub fn want(&self, runs: Vec<Run>) {
        let (lock, ready) = &*self.shared;
        let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
        q.wanted = runs.iter().flat_map(|r| r.frames.iter().map(move |f| (*f, r.view))).collect();
        q.runs = runs;
        ready.notify_all();
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        let (lock, ready) = &*self.shared;
        let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
        // (Nothing wanted: a process running stops at its next frame.)
        (q.closed, q.runs, q.wanted) = (true, Vec::new(), HashSet::new());
        drop(q);
        ready.notify_all();
        for t in self.threads.drain(..) {
            t.join().ok();
        }
    }
}

fn work(shared: &Shared, tools: &Tools, video: &Video, sent: &Sent, id: u32) {
    let (lock, ready) = &**shared;
    loop {
        let run = {
            let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if q.closed {
                    return;
                }
                if !q.runs.is_empty() {
                    let mut run = q.runs.remove(0);
                    let busy = &q.busy;
                    run.frames.retain(|f| !busy.contains(&(*f, run.view)));
                    if run.frames.is_empty() {
                        continue;
                    }
                    for f in &run.frames {
                        q.busy.insert((*f, run.view));
                    }
                    break run;
                }
                q = ready.wait(q).unwrap_or_else(PoisonError::into_inner);
            }
        };
        let missed = decode(tools, video, &run, &|p| sent(Msg::Picture(id, p)), &|f| lock.lock().unwrap_or_else(PoisonError::into_inner).wanted.contains(&(f, run.view)));
        let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
        for f in &run.frames {
            q.busy.remove(&(*f, run.view));
        }
        drop(q);
        if !missed.is_empty() {
            sent(Msg::Missing(id, missed, run.view));
        }
    }
}

/// ffmpeg's arguments for a run: seek to just before its first frame, keep those of the run (counted from it), bring them to the size.
pub fn arguments(video: &Video, run: &Run) -> Vec<String> {
    let first = run.frames.first().copied().unwrap_or(0);
    let at = video.offset + video.rate.seek_to(first);
    let kept = run.frames.iter().map(|f| format!("eq(n,{})", f - first)).collect::<Vec<_>>().join("+");
    let [w, h] = run.size;
    let filter = if run.frames.len() == 1 { format!("scale={w}:{h}:flags=bilinear") } else { format!("select='{kept}',scale={w}:{h}:flags=bilinear") };
    let mut a: Vec<String> = ["-v", "error", "-nostdin", "-ss"].map(String::from).to_vec();
    a.push(format!("{at:.6}"));
    a.extend(["-i".to_string(), video.path.to_string_lossy().into_owned()]);
    a.extend(["-map", "0:v:0", "-an", "-sn", "-dn", "-threads", "4", "-vf"].map(String::from));
    a.push(filter);
    a.extend(["-fps_mode", "passthrough", "-frames:v"].map(String::from));
    a.push(run.frames.len().to_string());
    a.extend(["-f", "rawvideo", "-pix_fmt", "rgba", "-"].map(String::from));
    a
}

/// Decodes a run, sends each picture; gives the frames that never came (the video ended, or ffmpeg failed), not those no longer wanted.
fn decode(tools: &Tools, video: &Video, run: &Run, sent: &dyn Fn(Picture), wanted: &dyn Fn(u64) -> bool) -> Vec<u64> {
    let Ok(mut child) = tools.command("ffmpeg").args(arguments(video, run)).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else {
        return run.frames.clone();
    };
    let Some(mut out) = child.stdout.take() else { return run.frames.clone() };
    let [w, h] = run.size;
    let mut missed = Vec::new();
    for (i, &frame) in run.frames.iter().enumerate() {
        if !run.frames[i..].iter().any(|f| wanted(*f)) {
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
