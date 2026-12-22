//! The shots: ffmpeg's scene score of every frame (how much it changed from the one before, `select='gte(scene,0)'`), read as ffmpeg goes,
//! with how far it is. Each frame's score kept, so the threshold is moved without a new scan (`spacing::cuts_of`). Small pictures, for speed.
//! Dropped, its ffmpeg is ended and waited for in a thread of its own: nothing waits on it.
use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};

use crate::probe::{Tools, Video};
use crate::spacing::Score;
use crate::{Msg, Sent};

/// The scores sent back this many at a time (and at the end).
const BATCH: usize = 200;

pub struct Scan {
    child: Option<Child>,
}

impl Scan {
    pub fn start(tools: &Tools, video: &Video, sent: &Sent, id: u32) -> Result<Scan, String> {
        let mut child = tools
            .command("ffmpeg")
            .args(["-hide_banner", "-nostdin", "-i"])
            .arg(&video.path)
            .args([
                "-map",
                "0:v:0",
                "-an",
                "-sn",
                "-dn",
                "-vf",
                "scale=160:-2,select='gte(scene,0)',metadata=print:key=lavfi.scene_score",
                "-f",
                "null",
                "-",
                "-progress",
                "pipe:1",
                "-nostats",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("ffmpeg didn't start: {e}"))?;
        let (Some(out), Some(err)) = (child.stdout.take(), child.stderr.take()) else { return Err("ffmpeg gave no output".into()) };
        let duration = video.duration.max(0.001);
        let told = sent.clone();
        // (Two threads: ffmpeg writes its progress and its scores to two pipes, each to be read as it goes. Only the scores' says it is done:
        // its progress reaches the end before the last scores are read.)
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(us) = line.strip_prefix("out_time_us=").and_then(|v| v.trim().parse::<f64>().ok()) {
                    told(Msg::Scanned(id, (us / 1e6 / duration).clamp(0.0, 0.99) as f32));
                }
            }
        });
        let told = sent.clone();
        std::thread::spawn(move || {
            let mut frame = None;
            let mut batch = Vec::with_capacity(BATCH);
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                match read_line(&line) {
                    Some(Line::Frame(n)) => frame = Some(n),
                    Some(Line::Score(s)) => {
                        if let Some(f) = frame.take() {
                            batch.push(Score { frame: f, score: s });
                        }
                        if batch.len() >= BATCH {
                            told(Msg::Scores(id, std::mem::take(&mut batch)));
                        }
                    }
                    None => {}
                }
            }
            told(Msg::Scores(id, batch));
            told(Msg::Scanned(id, 1.0));
        });
        Ok(Scan { child: Some(child) })
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            child.kill().ok();
            std::thread::spawn(move || drop(child.wait()));
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Frame(u64),
    Score(f32),
}

/// A line of ffmpeg's `metadata=print`: "[Parsed_metadata_2 @ 0x1] frame:72   pts:3003    pts_time:3.003", then "... lavfi.scene_score=0.635".
pub fn read_line(line: &str) -> Option<Line> {
    if let Some(at) = line.find("lavfi.scene_score=") {
        return line[at + 18..].trim().parse().ok().map(Line::Score);
    }
    let at = line.find("] frame:")?;
    line[at + 8..].split_whitespace().next()?.parse().ok().map(Line::Frame)
}
